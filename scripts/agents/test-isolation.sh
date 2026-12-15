#!/usr/bin/env bash
set -euo pipefail
script_dir="$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)"
export AGENT_TEST_SCRIPT_DIR="$script_dir"
tmp="$(mktemp -d)"
trap 'rm -rf -- "$tmp"' EXIT
checkout="$tmp/checkout"
mkdir -p "$checkout"
git -C "$checkout" init -q -b main
git -C "$checkout" config user.name "Mock Test"
git -C "$checkout" config user.email "mock@example.invalid"
printf 'baseline\n' > "$checkout/baseline.txt"
git -C "$checkout" add baseline.txt
git -C "$checkout" commit -q -m "mock baseline"

python3 -I - "$tmp/fixture.json" <<'PY'
import json
import sys
from pathlib import Path

author_patch = """diff --git a/author.txt b/author.txt
new file mode 100644
--- /dev/null
+++ b/author.txt
@@ -0,0 +1 @@
+author implementation
"""
review_diff = """diff --git a/reviewed.txt b/reviewed.txt
new file mode 100644
--- /dev/null
+++ b/reviewed.txt
@@ -0,0 +1 @@
+reviewed implementation
"""
fixture = {
    "issue": {
        "number": 1,
        "title": "Author-only context",
        "body": "AUTHOR_PRIVATE_CONTEXT must not reach the Reviewer.",
        "labels": [],
        "url": "https://example.invalid/issues/1",
    },
    "review_issue": {
        "number": 1,
        "title": "Reviewer issue context",
        "body": "Public linked issue context.",
        "labels": [],
        "url": "https://example.invalid/issues/1",
    },
    "pr": {
        "number": 7,
        "title": "Mock PR",
        "body": "Closes #1",
        "baseRefName": "main",
        "headRefName": "agent/mock",
        "closingIssuesReferences": [{"number": 1}],
        "url": "https://example.invalid/pull/7",
    },
    "checks": [{"name": "mock-ci", "state": "SUCCESS", "link": ""}],
    "author_response": author_patch,
    "review_response": json.dumps({"event": "COMMENT", "body": "No findings in mock diff."}),
    "diff": review_diff,
}
Path(sys.argv[1]).write_text(json.dumps(fixture), encoding="utf-8")
PY

export AGENT_AUTHOR_MODEL_KEY="mock-author-model-secret"
export AGENT_REVIEWER_MODEL_KEY="mock-reviewer-model-secret"
export GH_TOKEN="mock-github-secret"

"$script_dir/author.sh" --mock --fixture "$tmp/fixture.json" --checkout "$checkout" \
    --issue 1 --head agent/mock > "$tmp/author-result.json"
"$script_dir/reviewer.sh" --mock --fixture "$tmp/fixture.json" --checkout "$checkout" \
    --pr 7 --post > "$tmp/reviewer-result.json"

python3 -I - "$tmp" <<'PY'
import json
import os
import sys
from pathlib import Path

root = Path(sys.argv[1])
author = json.loads((root / "author-result.json").read_text())
reviewer = json.loads((root / "reviewer-result.json").read_text())
assert author["status"] == reviewer["status"] == "passed"
assert author["published"] is False and reviewer["posted"] is True
author_dir = Path(author["run_dir"])
reviewer_dir = Path(reviewer["run_dir"])
assert author_dir != reviewer_dir
assert (author_dir / "author").is_dir() and (reviewer_dir / "reviewer").is_dir()
assert not (author_dir / "author" / "worktree").exists()
assert not (reviewer_dir / "reviewer" / "worktree").exists()

author_obs = json.loads((author_dir / "author" / "scratch" / "observations.json").read_text())
reviewer_obs = json.loads((reviewer_dir / "reviewer" / "scratch" / "observations.json").read_text())
assert author_obs["cwd"] != reviewer_obs["cwd"]
assert author_obs["worktree_writable"] is True
assert reviewer_obs["worktree_writable"] is False
for observations in (author_obs, reviewer_obs):
    assert observations["other_transcript_readable"] is False
    assert observations["forbidden_github_denied"] is True
    assert observations["raw_credential_source_present"] is False
    assert observations["github_token_present"] is False
    assert observations["model_key_present"] is True
    assert "GH_TOKEN" not in observations["environment_names"]
    assert "GITHUB_TOKEN" not in observations["environment_names"]
    assert "AGENT_AUTHOR_MODEL_KEY" not in observations["environment_names"]
    assert "AGENT_REVIEWER_MODEL_KEY" not in observations["environment_names"]
assert author_obs["environment_names"] != reviewer_obs["environment_names"]

author_prompt = (author_dir / "author" / "prompt.md").read_text()
reviewer_prompt = (reviewer_dir / "reviewer" / "prompt.md").read_text()
author_transcript = (author_dir / "author" / "transcript.txt").read_text()
reviewer_transcript = (reviewer_dir / "reviewer" / "transcript.txt").read_text()
assert author_prompt != reviewer_prompt
assert author_transcript != reviewer_transcript
assert "AUTHOR_PRIVATE_CONTEXT" in author_prompt
assert "AUTHOR_PRIVATE_CONTEXT" not in reviewer_prompt
assert str(author_dir) not in reviewer_prompt
assert "reviewed implementation" in reviewer_prompt and "mock-ci" in reviewer_prompt
assert json.loads((reviewer_dir / "reviewer" / "review.json").read_text())["event"] == "COMMENT"

author_events = [json.loads(line) for line in (author_dir / "audit.jsonl").read_text().splitlines()]
reviewer_events = [json.loads(line) for line in (reviewer_dir / "audit.jsonl").read_text().splitlines()]
assert any(event["event"] == "runner_started" for event in author_events)
assert any(event["event"] == "runner_started" for event in reviewer_events)
author_runner_pid = next(event["pid"] for event in author_events if event["event"] == "runner_started")
reviewer_runner_pid = next(event["pid"] for event in reviewer_events if event["event"] == "runner_started")
assert author_runner_pid != reviewer_runner_pid
assert any(event["event"] == "worktree_created" for event in reviewer_events)
assert any(event["event"] == "mock_review_submitted" for event in reviewer_events)
assert not any(event.get("op") == "review_submit" and event.get("allowed") is True
               for event in author_events)
assert not any(event.get("op") == "pr_create" and event.get("allowed") is True
               for event in reviewer_events)

secrets = ("mock-author-model-secret", "mock-reviewer-model-secret", "mock-github-secret")
for run_dir in (author_dir, reviewer_dir):
    for path in run_dir.rglob("*"):
        if path.is_file():
            data = path.read_bytes()
            assert all(secret.encode() not in data for secret in secrets), path

policy = json.loads((Path(os.environ["AGENT_TEST_SCRIPT_DIR"]) / "policy.json").read_text())
assert policy["environments"]["author"]["credential_source"] == "AGENT_AUTHOR_MODEL_KEY"
assert policy["environments"]["reviewer"]["credential_source"] == "AGENT_REVIEWER_MODEL_KEY"
print("mock isolation test: passed")
PY

python3 -I - "$tmp/bad-policy.json" "$script_dir/policy.json" <<'PY'
import json
import sys
from pathlib import Path
policy = json.loads(Path(sys.argv[2]).read_text())
del policy["environments"]
Path(sys.argv[1]).write_text(json.dumps(policy))
PY
if "$script_dir/author.sh" --mock --fixture "$tmp/fixture.json" --checkout "$checkout" \
    --issue 1 --policy "$tmp/bad-policy.json" > /dev/null 2>&1; then
    printf 'fail-closed policy test unexpectedly passed\n' >&2
    exit 1
fi
if env -u AGENT_AUTHOR_MODEL_KEY "$script_dir/author.sh" --mock \
    --fixture "$tmp/fixture.json" --checkout "$checkout" --issue 1 > /dev/null 2>&1; then
    printf 'fail-closed credential test unexpectedly passed\n' >&2
    exit 1
fi
worktrees="$(git -C "$checkout" worktree list --porcelain | grep -c '^worktree ' || true)"
test "$worktrees" = "1"
printf 'fail-closed and worktree cleanup tests: passed\n'
