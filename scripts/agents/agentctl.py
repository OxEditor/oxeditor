#!/usr/bin/env python3
"""Context-isolated local Author/Reviewer orchestration.

The model is a tool-free text process. The host owns filesystem mutations and
GitHub operations; a separate broker process owns GitHub credentials.
"""

import argparse
import fnmatch
import hashlib
import json
import os
import re
import shutil
import socket
import subprocess
import sys
import tempfile
import time
from pathlib import Path

AGENT_DIR = Path(__file__).resolve().parent
SECRET_RE = re.compile(r"(?:sk-ant-[A-Za-z0-9_-]+|gh[pousr]_[A-Za-z0-9_]+|github_pat_[A-Za-z0-9_]+)")
BRANCH_RE = re.compile(r"agent/[A-Za-z0-9][A-Za-z0-9._-]{0,100}\Z")
ALLOWED_ENV = {
    "PATH", "LANG", "LC_ALL", "TERM", "PWD", "ANTHROPIC_API_KEY", "AGENT_ROLE",
    "AGENT_RUN_ID", "AGENT_GH_SOCKET", "AGENT_WORKTREE_PERMISSION",
}


class Failure(Exception):
    pass


def audit(log_path, event, **fields):
    record = {"timestamp": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
              "event": event, **fields}
    data = (json.dumps(record, sort_keys=True) + "\n").encode("utf-8")
    fd = os.open(log_path, os.O_WRONLY | os.O_CREAT | os.O_APPEND, 0o600)
    try:
        os.write(fd, data)
    finally:
        os.close(fd)


def load_policy(path):
    try:
        policy = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError) as exc:
        raise Failure("policy_unreadable") from exc
    try:
        if policy["schema_version"] != 1:
            raise Failure("policy_version")
        if not isinstance(policy["runner"], str) or not policy["runner"]:
            raise Failure("policy_runner")
        if policy["effort"] not in {"low", "medium", "high", "xhigh", "max"}:
            raise Failure("policy_effort")
        for role in ("author", "reviewer"):
            model = policy["model"][role]
            if not isinstance(model, str) or not model.startswith("claude-"):
                raise Failure("policy_model")
            env = policy["environments"][role]
            if env["credential_source"] != f"AGENT_{role.upper()}_MODEL_KEY":
                raise Failure("policy_credential_source")
            if len(env["allow"]) != len(set(env["allow"])):
                raise Failure("policy_duplicate_environment")
            if not set(env["allow"]).issubset(ALLOWED_ENV):
                raise Failure("policy_environment_allowlist")
            if not {"PATH", "ANTHROPIC_API_KEY", "AGENT_ROLE", "AGENT_RUN_ID",
                    "AGENT_GH_SOCKET"}.issubset(env["allow"]):
                raise Failure("policy_environment_required")
        if policy["environments"]["author"] == policy["environments"]["reviewer"]:
            raise Failure("policy_environments_not_separate")
        for key in ("runner", "github", "broker"):
            if not isinstance(policy["timeouts_seconds"][key], int) or policy["timeouts_seconds"][key] <= 0:
                raise Failure("policy_timeout")
        for key in ("issue_bytes", "diff_bytes", "review_bytes", "transcript_bytes"):
            if not isinstance(policy["limits"][key], int) or policy["limits"][key] <= 0:
                raise Failure("policy_limit")
        if not isinstance(policy["protected_paths"], list) or not all(
                isinstance(item, str) and item for item in policy["protected_paths"]):
            raise Failure("policy_protected_paths")
    except (KeyError, TypeError) as exc:
        raise Failure("policy_incomplete") from exc
    return policy


def run(command, *, cwd=None, env=None, timeout=60, input_data=None, check=True):
    result = subprocess.run(command, cwd=cwd, env=env, input=input_data,
                            capture_output=True, timeout=timeout, check=False)
    if check and result.returncode != 0:
        raise Failure("command_failed")
    return result


def git(checkout, *args, input_data=None, check=True):
    return run(["git", "-C", str(checkout), *args], input_data=input_data, check=check)


def require_prerequisites(policy, mock):
    for command in ("git", "bwrap", "python3"):
        if not shutil.which(command):
            raise Failure(f"missing_prerequisite:{command}")
    if not mock:
        if not shutil.which(policy["runner"]):
            raise Failure("missing_prerequisite:runner")
        if not shutil.which("gh"):
            raise Failure("missing_prerequisite:gh")
        if not (os.environ.get("GH_TOKEN") or os.environ.get("GITHUB_TOKEN")):
            raise Failure("missing_github_credential")
    smoke = run(["bwrap", "--ro-bind", "/", "/", "--unshare-user", "--cap-drop", "ALL",
                 "--", sys.executable, "-I", "-c", "pass"], timeout=15, check=False)
    if smoke.returncode != 0:
        raise Failure("sandbox_unavailable")


def resolve_base(checkout, base):
    if not isinstance(base, str) or not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9._/-]{0,150}", base):
        raise Failure("invalid_base")
    result = git(checkout, "rev-parse", "--verify", "--end-of-options", base + "^{commit}", check=False)
    if result.returncode != 0:
        raise Failure("base_not_found")
    return result.stdout.decode().strip()


def create_worktree(checkout, base, role_dir):
    commit = resolve_base(checkout, base)
    worktree = role_dir / "worktree"
    git(checkout, "worktree", "add", "--detach", str(worktree), commit)
    return worktree


def remove_worktree(checkout, worktree):
    if worktree.exists():
        result = git(checkout, "worktree", "remove", "--force", str(worktree), check=False)
        if result.returncode != 0:
            audit(worktree.parent.parent / "audit.jsonl", "worktree_cleanup_failed",
                  role=worktree.parent.name)


def safe_paths(patch, protected):
    if "GIT binary patch" in patch or "Binary files " in patch:
        raise Failure("binary_patch_denied")
    paths = []
    for line in patch.splitlines():
        if line.startswith("+++ b/"):
            path = line[6:]
        elif line.startswith("+++ "):
            raise Failure("invalid_patch_path")
        else:
            continue
        if path.endswith("\t"):
            path = path.split("\t", 1)[0]
        parts = path.split("/")
        if path.startswith("/") or ".." in parts or ".git" in parts or "\\" in path:
            raise Failure("invalid_patch_path")
        if any(fnmatch.fnmatch(path, pattern) or path.startswith(pattern)
               for pattern in protected):
            raise Failure("protected_path_denied")
        if path != "/dev/null":
            paths.append(path)
    if not paths:
        raise Failure("empty_patch")
    if any(line.startswith("new file mode 120000") for line in patch.splitlines()):
        raise Failure("symlink_patch_denied")
    return paths


def apply_patch(worktree, patch, protected=()):
    safe_paths(patch, protected)
    git(worktree, "apply", "--check", "--whitespace=nowarn", "-", input_data=patch.encode())
    git(worktree, "apply", "--whitespace=nowarn", "-", input_data=patch.encode())


def redact(text, secrets):
    for value in secrets:
        if value:
            text = text.replace(value, "[REDACTED]")
    return SECRET_RE.sub("[REDACTED]", text)


def start_broker(options, policy, role_dir, number, audit_path):
    socket_path = role_dir / "broker.sock"
    command = [sys.executable, "-I", str(AGENT_DIR / "broker.py"),
               "--role", options.role, "--repo", options.github_repo,
               "--number", str(number), "--run-dir", str(role_dir),
               "--audit", str(audit_path), "--timeout", str(policy["timeouts_seconds"]["github"]),
               "--mock"]
    if options.mock:
        command += ["--fixture", str(options.fixture)]
    elif role_dir.name == "author":
        command += ["--base", options.base, "--head", options.head,
                    "--title", f"agent: implement ISSUE-{options.issue}",
                    "--body", str(role_dir / "pr-body.md")]
    elif not options.mock:
        command += ["--review-body", str(role_dir / "review.json")]
    process = subprocess.Popen(command, stdin=subprocess.DEVNULL,
                               stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                               start_new_session=True)
    for _ in range(100):
        if socket_path.exists():
            return process
        if process.poll() is not None:
            raise Failure("broker_start_failed")
        time.sleep(0.05)
    process.terminate()
    raise Failure("broker_start_timeout")


def broker_request(role_dir, op, args=None):
    with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as client:
        client.settimeout(10)
        client.connect(str(role_dir / "broker.sock"))
        client.sendall(json.dumps({"op": op, "args": args or {}}).encode() + b"\n")
        response = b""
        while not response.endswith(b"\n") and len(response) < 4_194_305:
            chunk = client.recv(65536)
            if not chunk:
                break
            response += chunk
    if len(response) > 4_194_304:
        raise Failure("broker_response_too_large")
    value = json.loads(response)
    if not value.get("ok"):
        raise Failure("github_operation_failed")
    return value["stdout"]


def stop_broker(process, audit_path, role):
    if process.poll() is None:
        process.terminate()
        try:
            process.wait(timeout=5)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait(timeout=5)
    audit(audit_path, "broker_process_stopped", role=role, pid=process.pid,
          exit_code=process.returncode)


def build_sandbox(policy, mock, role_dir, worktree, role, environment):
    runner = AGENT_DIR / "mock_runner.py" if mock else shutil.which(policy["runner"])
    if not runner:
        raise Failure("runner_unavailable")
    command = ["bwrap", "--clearenv", "--ro-bind", "/usr", "/usr", "--ro-bind", "/lib", "/lib",
               "--ro-bind", "/lib64", "/lib64", "--ro-bind", "/bin", "/bin",
               "--ro-bind", "/sbin", "/sbin", "--ro-bind", "/etc", "/etc",
               "--proc", "/proc", "--dev", "/dev", "--tmpfs", "/tmp",
               "--unshare-user", "--unshare-pid", "--unshare-ipc", "--unshare-uts",
               "--unshare-cgroup-try", "--die-with-parent", "--new-session",
               "--cap-drop", "ALL", "--ro-bind", str(AGENT_DIR), str(AGENT_DIR),
               "--bind", str(role_dir), str(role_dir)]
    if role == "author":
        command += ["--bind", str(worktree), str(worktree)]
    else:
        command += ["--ro-bind", str(worktree), str(worktree)]
    if not mock:
        node = shutil.which("node")
        if not node:
            raise Failure("missing_prerequisite:node")
        command += ["--ro-bind", str(Path(node).resolve().parent), str(Path(node).resolve().parent),
                    "--ro-bind", str(Path(runner).resolve()), str(Path(runner).resolve())]
    for name, value in environment.items():
        command += ["--setenv", name, value]
    command += ["--", str(runner)]
    return command


def execute_runner(options, policy, role_dir, worktree, prompt, response_text, audit_path):
    role = options.role
    scratch = role_dir / "scratch"
    prompt_path = role_dir / "prompt.md"
    response_path = scratch / "mock-response.txt"
    observations_path = scratch / "observations.json"
    prompt_path.write_text(prompt, encoding="utf-8")
    response_path.write_text(response_text, encoding="utf-8")
    source_name = policy["environments"][role]["credential_source"]
    if options.mock:
        if not os.environ.get(source_name):
            raise Failure("missing_mock_model_credential")
        model_key = os.environ[source_name]
    else:
        model_key = os.environ.get("ANTHROPIC_API_KEY", "")
        if not model_key:
            raise Failure("missing_model_credential")
    environment = {"PATH": os.environ.get("PATH", "/usr/bin:/bin"),
                   "HOME": "/nonexistent", "LANG": os.environ.get("LANG", "C.UTF-8"),
                   "LC_ALL": os.environ.get("LC_ALL", "C.UTF-8"), "TERM": "dumb",
                   "PWD": str(worktree),
                   "ANTHROPIC_API_KEY": model_key, "AGENT_ROLE": role,
                   "AGENT_RUN_ID": options.run_id,
                   "AGENT_GH_SOCKET": str(role_dir / "broker.sock"),
                   "AGENT_WORKTREE_PERMISSION": "read-write" if role == "author" else "read-only"}
    environment = {key: environment[key] for key in policy["environments"][role]["allow"]}
    command = build_sandbox(policy, options.mock, role_dir, worktree, role, environment)
    if options.mock:
        command += [str(prompt_path), str(response_path), str(observations_path)]
    else:
        command += ["--bare", "--restricted", "--tools", "", "--strict-mcp-config",
                    "--setting-sources", "", "--no-session-persistence", "--print",
                    "--output-format", "text", "--permission-prompts", "none",
                    "--model", policy["model"][role], "--effort", policy["effort"],
                    "--system-prompt-file", str(prompt_path),
                    "Follow the supplied system prompt and output contract."]
    stdout_path = scratch / "runner-stdout.raw"
    stderr_path = scratch / "runner-stderr.raw"
    secrets = [model_key, os.environ.get("GH_TOKEN", ""), os.environ.get("GITHUB_TOKEN", "")]
    try:
        with stdout_path.open("wb") as stdout, stderr_path.open("wb") as stderr:
            process = subprocess.Popen(command, cwd=worktree, env=environment,
                                       stdin=subprocess.DEVNULL, stdout=stdout, stderr=stderr,
                                       start_new_session=True)
            audit(audit_path, "runner_started", role=role, pid=process.pid,
                  cwd=str(worktree), mock=options.mock,
                  environment_names=sorted(environment))
            try:
                code = process.wait(timeout=policy["timeouts_seconds"]["runner"])
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait(timeout=5)
                raise Failure("runner_timeout")
        if code != 0:
            diagnostic = redact(stderr_path.read_text(encoding="utf-8", errors="replace"), secrets)
            (role_dir / "transcript.txt").write_text(
                "[runner failed with exit code %d]\n%s" % (code, diagnostic), encoding="utf-8")
            raise Failure("runner_failed")
        if stdout_path.stat().st_size > policy["limits"]["transcript_bytes"]:
            raise Failure("runner_output_too_large")
        output = redact(stdout_path.read_text(encoding="utf-8", errors="replace"), secrets)
        diagnostic = redact(stderr_path.read_text(encoding="utf-8", errors="replace"), secrets)
        transcript = output + ("\n[runner stderr]\n" + diagnostic if diagnostic else "")
        (role_dir / "transcript.txt").write_text(transcript, encoding="utf-8")
        digest = hashlib.sha256(transcript.encode()).hexdigest()
        audit(audit_path, "runner_finished", role=role, pid=process.pid,
              transcript_sha256=digest, transcript_bytes=len(transcript.encode()))
        if options.mock:
            observations = json.loads(observations_path.read_text(encoding="utf-8"))
            if observations["pid"] == os.getpid() or observations["ppid"] <= 0:
                raise Failure("mock_process_isolation_failed")
            if observations["role"] != role or observations["cwd"] != str(worktree):
                raise Failure("mock_context_isolation_failed")
            if observations["other_transcript_readable"] or not observations["forbidden_github_denied"]:
                raise Failure("mock_permission_isolation_failed")
            if observations["worktree_writable"] != (role == "author"):
                raise Failure("mock_worktree_permission_failed")
            if observations["raw_credential_source_present"] or observations["github_token_present"]:
                raise Failure("mock_environment_isolation_failed")
            if set(observations["environment_names"]) != set(environment):
                raise Failure("mock_environment_allowlist_failed")
        return output
    finally:
        stdout_path.unlink(missing_ok=True)
        stderr_path.unlink(missing_ok=True)


def issue_context(issue):
    return json.dumps(issue, sort_keys=True, ensure_ascii=False)


def author(options):
    checkout = Path(options.checkout).resolve()
    root = Path(git(checkout, "rev-parse", "--show-toplevel").stdout.decode().strip()).resolve()
    if root != checkout:
        raise Failure("checkout_must_be_root")
    if not BRANCH_RE.fullmatch(options.head) or options.head == options.base:
        raise Failure("invalid_author_branch")
    run_root = Path(tempfile.mkdtemp(prefix="oxeditor-author-"))
    os.chmod(run_root, 0o700)
    options.run_id = run_root.name
    role_dir = run_root / "author"
    role_dir.mkdir(mode=0o700)
    (role_dir / "scratch").mkdir(mode=0o700)
    audit_path = run_root / "audit.jsonl"
    audit(audit_path, "run_started", role="author", run_id=options.run_id,
          issue=options.issue, mock=options.mock)
    broker = None
    worktree = None
    try:
        broker = start_broker(options, options.policy, role_dir, options.issue, audit_path)
        issue = json.loads(broker_request(role_dir, "issue_view"))
        if len(issue_context(issue).encode()) > options.policy["limits"]["issue_bytes"]:
            raise Failure("issue_context_too_large")
        template = (AGENT_DIR / "prompts" / "author.md").read_text(encoding="utf-8")
        prompt = template.replace("{{ISSUE_CONTEXT}}", issue_context(issue))
        worktree = create_worktree(checkout, options.base, role_dir)
        audit(audit_path, "worktree_created", role="author", path=str(worktree))
        fixture = load_fixture(options)
        response = execute_runner(options, options.policy, role_dir, worktree, prompt,
                                  fixture["author_response"], audit_path)
        if response.startswith("```") or "```" in response:
            raise Failure("markdown_patch_denied")
        apply_patch(worktree, response, options.policy["protected_paths"])
        audit(audit_path, "patch_applied", role="author",
              changed_paths=safe_paths(response, options.policy["protected_paths"]))
        pr_url = None
        if options.publish and not options.mock:
            publish_author(checkout, worktree, role_dir, options, audit_path)
            pr_url = broker_request(role_dir, "pr_create").strip()
        result = {"status": "passed", "role": "author", "run_dir": str(run_root),
                  "worktree_changes": str(worktree), "pr_url": pr_url,
                  "published": bool(options.publish and not options.mock)}
        audit(audit_path, "run_finished", role="author", status="passed")
        return result
    except Exception as exc:
        audit(audit_path, "run_failed", role="author", error_type=type(exc).__name__)
        raise
    finally:
        if broker is not None:
            stop_broker(broker, audit_path, "author")
        if worktree is not None:
            remove_worktree(checkout, worktree)


def publish_author(checkout, worktree, role_dir, options, audit_path):
    status = git(worktree, "status", "--porcelain").stdout.decode()
    if not status.strip():
        raise Failure("no_changes_to_publish")
    git(worktree, "add", "--all")
    git(worktree, "commit", "-m", f"agent: implement ISSUE-{options.issue}")
    git(worktree, "push", "origin", "HEAD:refs/heads/" + options.head)
    audit(audit_path, "author_branch_pushed", role="author", head=options.head)
    body = (f"Implements ISSUE-{options.issue}.\n\n"
            "## Verification\n\nNot run by the Author agent; human/CI verification is required.\n\n"
            "## Risk and sensitive areas\n\nAutomation-orchestrated change; independent review is required.\n\n"
            "## Rollback\n\nRevert the linked commit; do not bypass branch protections.\n")
    (role_dir / "pr-body.md").write_text(body, encoding="utf-8")


def reviewer(options):
    checkout = Path(options.checkout).resolve()
    root = Path(git(checkout, "rev-parse", "--show-toplevel").stdout.decode().strip()).resolve()
    if root != checkout:
        raise Failure("checkout_must_be_root")
    run_root = Path(tempfile.mkdtemp(prefix="oxeditor-reviewer-"))
    os.chmod(run_root, 0o700)
    options.run_id = run_root.name
    role_dir = run_root / "reviewer"
    role_dir.mkdir(mode=0o700)
    (role_dir / "scratch").mkdir(mode=0o700)
    audit_path = run_root / "audit.jsonl"
    audit(audit_path, "run_started", role="reviewer", run_id=options.run_id,
          pr=options.pr, mock=options.mock)
    broker = None
    worktree = None
    try:
        broker = start_broker(options, options.policy, role_dir, options.pr, audit_path)
        pr = json.loads(broker_request(role_dir, "pr_view"))
        fixture = load_fixture(options)
        issue = fixture.get("review_issue", fixture["issue"]) if options.mock else pr.get("closingIssuesReferences", [])
        diff = broker_request(role_dir, "pr_diff")
        checks = json.loads(broker_request(role_dir, "checks_view"))
        if len(diff.encode()) > options.policy["limits"]["diff_bytes"]:
            raise Failure("diff_context_too_large")
        context = json.dumps({"issue": issue, "pr": pr, "diff": diff, "ci": checks},
                             sort_keys=True, ensure_ascii=False)
        if len(context.encode()) > sum(options.policy["limits"][key] for key in
                                       ("issue_bytes", "diff_bytes", "review_bytes")) + 65536:
            raise Failure("review_context_too_large")
        worktree = create_worktree(checkout, pr["baseRefName"], role_dir)
        audit(audit_path, "worktree_created", role="reviewer", path=str(worktree),
              filesystem_permission="read-only")
        if diff.strip():
            apply_patch(worktree, diff)
        template = (AGENT_DIR / "prompts" / "reviewer.md").read_text(encoding="utf-8")
        prompt = template.replace("{{REVIEW_CONTEXT}}", context)
        response = execute_runner(options, options.policy, role_dir, worktree, prompt,
                                  fixture["review_response"], audit_path)
        try:
            review = json.loads(response)
        except ValueError as exc:
            raise Failure("invalid_review_json") from exc
        if not isinstance(review, dict) or set(review) != {"event", "body"}:
            raise Failure("invalid_review_schema")
        if review["event"] not in {"COMMENT", "REQUEST_CHANGES"}:
            raise Failure("review_event_denied")
        if not isinstance(review["body"], str) or len(review["body"].encode()) > 60000:
            raise Failure("invalid_review_body")
        review = redact(json.dumps(review, ensure_ascii=False), [os.environ.get("GH_TOKEN", ""),
                                                               os.environ.get("GITHUB_TOKEN", "")])
        review_path = role_dir / "review.json"
        review_path.write_text(review + "\n", encoding="utf-8")
        review_url = None
        if options.post:
            review_url = broker_request(role_dir, "review_submit", {"event": json.loads(review)["event"]}).strip()
        result = {"status": "passed", "role": "reviewer", "run_dir": str(run_root),
                  "review_file": str(review_path), "review_url": review_url,
                  "posted": options.post}
        audit(audit_path, "run_finished", role="reviewer", status="passed")
        return result
    except Exception as exc:
        audit(audit_path, "run_failed", role="reviewer", error_type=type(exc).__name__)
        raise
    finally:
        if broker is not None:
            stop_broker(broker, audit_path, "reviewer")
        if worktree is not None:
            remove_worktree(checkout, worktree)


def load_fixture(options):
    if not options.mock:
        return {"author_response": "", "review_response": ""}
    try:
        return json.loads(options.fixture.read_text(encoding="utf-8"))
    except (OSError, ValueError, KeyError) as exc:
        raise Failure("mock_fixture_invalid") from exc


def parse_args():
    common = argparse.ArgumentParser(add_help=False)
    common.add_argument("--policy", type=Path, default=AGENT_DIR / "policy.json")
    common.add_argument("--checkout", required=True)
    common.add_argument("--github-repo")
    common.add_argument("--mock", action="store_true")
    common.add_argument("--fixture", type=Path)
    parser = argparse.ArgumentParser()
    subparsers = parser.add_subparsers(dest="command", required=True)
    author_parser = subparsers.add_parser("author", parents=[common])
    author_parser.add_argument("--issue", required=True, type=int)
    author_parser.add_argument("--base", default="main")
    author_parser.add_argument("--head", default="agent/change")
    author_parser.add_argument("--publish", action="store_true")
    reviewer_parser = subparsers.add_parser("reviewer", parents=[common])
    reviewer_parser.add_argument("--pr", required=True, type=int)
    reviewer_parser.add_argument("--post", action="store_true")
    return parser.parse_args()


def main():
    options = parse_args()
    identifier = getattr(options, "issue", None) or getattr(options, "pr", None)
    if identifier < 1:
        raise Failure("invalid_identifier")
    options.role = options.command
    if options.fixture:
        options.fixture = options.fixture.resolve()
    if options.mock and not options.fixture:
        raise Failure("mock_fixture_required")
    if not options.github_repo:
        if options.mock:
            options.github_repo = "mock/repository"
        else:
            raise Failure("github_repo_required")
    if not re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+", options.github_repo):
        raise Failure("invalid_github_repo")
    options.policy = load_policy(options.policy)
    require_prerequisites(options.policy, options.mock)
    result = author(options) if options.command == "author" else reviewer(options)
    print(json.dumps(result, sort_keys=True))


if __name__ == "__main__":
    try:
        main()
    except Failure as exc:
        print(json.dumps({"status": "failed", "error": str(exc)}), file=sys.stderr)
        raise SystemExit(1)
    except (OSError, ValueError, KeyError, subprocess.SubprocessError) as exc:
        print(json.dumps({"status": "failed", "error": type(exc).__name__}), file=sys.stderr)
        raise SystemExit(1)
