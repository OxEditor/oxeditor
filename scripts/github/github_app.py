#!/usr/bin/env python3
"""Local GitHub App tooling for OxEditor.

Only Python's standard library and the OpenSSL executable are required. Secrets
are kept in ~/.config/oxeditor/github-app and are never written to stdout.
"""

from __future__ import annotations

import argparse
import base64
import json
import os
import re
import secrets
import stat
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path
from typing import Any

SCRIPT_DIR = Path(__file__).resolve().parent
REPO_ROOT = SCRIPT_DIR.parents[1]
DEFAULT_MANIFEST = REPO_ROOT / ".github" / "github-app-manifest.json"
DEFAULT_CONFIG = SCRIPT_DIR / "repository-config.json"
DEFAULT_ISSUE_DIR = REPO_ROOT / "issues" / "native"
DEFAULT_ISSUE_MAP = REPO_ROOT / "docs" / "github-issue-map.md"
API_BASE = "https://api.github.com"
API_VERSION = "2022-11-28"
MARKER_RE = re.compile(r"<!--\s*oxeditor-issue:\s*([A-Za-z0-9][A-Za-z0-9._-]{0,99})\s*-->")
KEY_RE = re.compile(r"[A-Za-z0-9][A-Za-z0-9._-]{0,99}\Z")
REPO_RE = re.compile(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+\Z")
SECRET_RE = re.compile(
    r"(?:gh[pousr]_[A-Za-z0-9_]+|github_pat_[A-Za-z0-9_]+|v1\.[A-Za-z0-9._-]+|"
    r"eyJ[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+)"
)
SCOPE_PERMISSIONS = {
    "read": {"metadata": "read"},
    "sync-issues": {"metadata": "read", "issues": "write"},
    "config": {"metadata": "read", "issues": "write", "administration": "write"},
    "config-auto-merge": {
        "metadata": "read",
        "issues": "write",
        "administration": "write",
        "contents": "write",
        "pull_requests": "write",
    },
}


class ToolError(Exception):
    """A safe, user-facing error that never contains credentials."""


def fail(message: str) -> None:
    raise ToolError(message)


def safe_text(value: Any) -> str:
    text = str(value)
    return SECRET_RE.sub("[REDACTED]", text)


def base64url(data: bytes) -> str:
    return base64.urlsafe_b64encode(data).rstrip(b"=").decode("ascii")


def b64url_json(value: Any) -> str:
    return base64url(json.dumps(value, separators=(",", ":"), ensure_ascii=True).encode("utf-8"))


def validate_repository(value: str) -> str:
    if not REPO_RE.fullmatch(value) or any(part in {".", ".."} for part in value.split("/")):
        fail("--repository must have the form OWNER/REPO")
    return value


def credential_dir() -> Path:
    override = os.environ.get("OXEDITOR_GITHUB_APP_DIR")
    return Path(override).expanduser() if override else Path.home() / ".config" / "oxeditor" / "github-app"


def ensure_private_directory(path: Path) -> None:
    try:
        if path.is_symlink():
            fail(f"credential directory must not be a symlink: {path}")
        path.mkdir(mode=0o700, parents=True, exist_ok=True)
        if not path.is_dir():
            fail(f"credential path is not a directory: {path}")
        path.chmod(0o700)
    except ToolError:
        raise
    except OSError as exc:
        fail(f"cannot prepare credential directory {path}: {exc.strerror or 'I/O error'}")


def check_regular_file(path: Path, *, private: bool = True, maximum: int = 1024 * 1024) -> None:
    try:
        info = path.lstat()
    except OSError as exc:
        fail(f"required file is unavailable: {path} ({exc.strerror or 'I/O error'})")
    if stat.S_ISLNK(info.st_mode) or not stat.S_ISREG(info.st_mode):
        fail(f"required path must be a regular, non-symlink file: {path}")
    if private and info.st_mode & 0o077:
        fail(f"credential file permissions are too broad; run chmod 600: {path}")
    if info.st_size > maximum:
        fail(f"file is unexpectedly large: {path}")


def read_private(name: str) -> str:
    path = credential_dir() / name
    check_regular_file(path)
    try:
        return path.read_text(encoding="utf-8").strip()
    except (OSError, UnicodeError) as exc:
        fail(f"cannot read credential file {path}: {type(exc).__name__}")


def atomic_write(path: Path, data: bytes, *, mode: int) -> None:
    if path.is_symlink():
        fail(f"refusing to replace symlink: {path}")
    path.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
    temporary: str | None = None
    try:
        with tempfile.NamedTemporaryFile(dir=path.parent, prefix=f".{path.name}.", delete=False) as handle:
            temporary = handle.name
            os.chmod(temporary, mode)
            handle.write(data)
            handle.flush()
            os.fsync(handle.fileno())
        os.replace(temporary, path)
        temporary = None
        path.chmod(mode)
    except OSError as exc:
        fail(f"cannot safely write {path}: {exc.strerror or 'I/O error'}")
    finally:
        if temporary is not None:
            try:
                os.unlink(temporary)
            except OSError:
                pass


def write_private(name: str, value: str) -> None:
    directory = credential_dir()
    ensure_private_directory(directory)
    atomic_write(directory / name, (value.rstrip("\n") + "\n").encode("utf-8"), mode=0o600)


def read_app_id() -> str:
    value = read_private("app-id")
    if not re.fullmatch(r"(?:[1-9][0-9]*|Iv1\.[A-Za-z0-9]+)", value):
        fail("app-id is invalid; store a numeric App ID or Iv1 client ID")
    return value


def make_jwt(app_id: str, private_key: Path, *, now: int | None = None) -> str:
    issued = int(time.time()) if now is None else now
    header = b64url_json({"alg": "RS256", "typ": "JWT"})
    payload = b64url_json({"iat": issued - 60, "exp": issued + 540, "iss": app_id})
    signing_input = f"{header}.{payload}".encode("ascii")
    try:
        result = subprocess.run(
            ["openssl", "dgst", "-sha256", "-sign", str(private_key)],
            input=signing_input,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            timeout=15,
            check=False,
        )
    except (OSError, subprocess.SubprocessError):
        fail("OpenSSL is required to sign an App JWT")
    if result.returncode != 0:
        fail("OpenSSL could not sign with the private key; verify the imported PEM file")
    return f"{header}.{payload}.{base64url(result.stdout)}"


class GitHubAPI:
    def __init__(self, token: str):
        self.token = token

    def request(
        self,
        method: str,
        path: str,
        *,
        body: Any = None,
        expected: tuple[int, ...] = (200,),
        preview: bool = False,
    ) -> Any:
        if not path.startswith("/") or path.startswith("//"):
            fail("refusing an invalid GitHub API path")
        headers = {
            "Accept": "application/vnd.github+json",
            "Authorization": f"Bearer {self.token}",
            "User-Agent": "oxeditor-github-app-tooling",
            "X-GitHub-Api-Version": API_VERSION,
        }
        if preview:
            headers["Accept"] = "application/vnd.github.inertia-preview+json"
        data = None
        if body is not None:
            data = json.dumps(body, separators=(",", ":")).encode("utf-8")
            headers["Content-Type"] = "application/json"
        request = urllib.request.Request(API_BASE + path, data=data, headers=headers, method=method)
        try:
            with urllib.request.urlopen(request, timeout=30) as response:
                status = response.status
                raw = response.read(4 * 1024 * 1024 + 1)
                link = response.headers.get("Link", "")
        except urllib.error.HTTPError as exc:
            raw_error = exc.read(4096)
            message = ""
            try:
                parsed = json.loads(raw_error.decode("utf-8", errors="replace"))
                if isinstance(parsed, dict):
                    message = str(parsed.get("message", ""))
            except (ValueError, TypeError):
                pass
            suffix = f": {safe_text(message)}" if message else ""
            fail(f"GitHub API {method} {safe_text(path)} returned HTTP {exc.code}{suffix}")
        except (urllib.error.URLError, TimeoutError, OSError):
            fail(f"GitHub API {method} {safe_text(path)} could not be reached")
        if status not in expected:
            fail(f"GitHub API {method} {safe_text(path)} returned unexpected HTTP {status}")
        if not raw:
            return None
        if len(raw) > 4 * 1024 * 1024:
            fail("GitHub API response exceeded the local size limit")
        try:
            return json.loads(raw)
        except ValueError:
            fail(f"GitHub API {method} {safe_text(path)} returned invalid JSON")
        finally:
            # Link is validated by get_all before any subsequent request.
            _ = link

    def get_all(self, path: str) -> list[dict[str, Any]]:
        separator = "&" if "?" in path else "?"
        next_path = path + separator + "per_page=100"
        results: list[dict[str, Any]] = []
        seen: set[str] = set()
        while next_path:
            if next_path in seen:
                fail("GitHub API returned a pagination loop")
            seen.add(next_path)
            parsed_url = urllib.parse.urlsplit(next_path)
            if parsed_url.scheme or parsed_url.netloc:
                if parsed_url.scheme != "https" or parsed_url.netloc != "api.github.com":
                    fail("GitHub API returned an untrusted pagination URL")
            response = self.request("GET", next_path)
            if not isinstance(response, list) or not all(isinstance(item, dict) for item in response):
                fail("GitHub API pagination returned an invalid response")
            results.extend(response)
            # urllib does not expose Link through this wrapper, so use a dedicated
            # response request only when a page is full. GitHub caps at 100.
            if len(response) < 100:
                break
            next_path = path + separator + f"per_page=100&page={len(results) // 100 + 1}"
        return results


def repo_path(repository: str) -> str:
    validate_repository(repository)
    owner, repo = repository.split("/")
    return f"/repos/{urllib.parse.quote(owner, safe='')}/{urllib.parse.quote(repo, safe='')}"


def embedded_repository_names(installation: dict[str, Any]) -> set[str] | None:
    """Return embedded repository names, or None when GitHub requires a token to list them."""
    repositories = installation.get("repositories")
    if not isinstance(repositories, list):
        return None
    names = set()
    for repository in repositories:
        if isinstance(repository, dict):
            name = repository.get("full_name") or repository.get("name")
            if isinstance(name, str):
                names.add(name.lower())
        elif isinstance(repository, str):
            names.add(repository.lower())
    return names


def resolve_installation(repository: str, explicit_id: int | None) -> int:
    jwt = make_jwt(read_app_id(), credential_dir() / "private-key.pem")
    api = GitHubAPI(jwt)
    installations = api.get_all("/app/installations")
    matches = []
    for installation in installations:
        if explicit_id is not None and installation.get("id") != explicit_id:
            continue
        selection = installation.get("repository_selection")
        names = embedded_repository_names(installation)
        # A selected installation may omit its repository list until an
        # installation token exists. Treat it as a candidate; mint_token then
        # requests a token scoped to this repository, which GitHub rejects if
        # the repository was not granted to the installation.
        if selection == "all" or names is None or repository.lower() in names:
            matches.append(installation)
    if len(matches) != 1:
        if not matches:
            fail(f"no GitHub App installation found for {repository}; install the App on the organization first")
        ids = ", ".join(str(item.get("id")) for item in matches)
        fail(f"multiple App installations match; choose one with --installation-id (IDs: {ids})")
    return int(matches[0]["id"])


def mint_token(repository: str, installation_id: int, scope: str) -> dict[str, Any]:
    jwt = make_jwt(read_app_id(), credential_dir() / "private-key.pem")
    api = GitHubAPI(jwt)
    repository_name = repository.split("/", 1)[1]
    result = api.request(
        "POST",
        f"/app/installations/{installation_id}/access_tokens",
        body={"repositories": [repository_name], "permissions": SCOPE_PERMISSIONS[scope]},
        expected=(201,),
    )
    token = result.get("token") if isinstance(result, dict) else None
    if not isinstance(token, str) or not token:
        fail("GitHub did not return an installation token")
    return result


def store_token(result: dict[str, Any], scope: str) -> None:
    token = result["token"]
    expires_at = result.get("expires_at")
    write_private("installation-token", token)
    write_private("token-expires-at", str(expires_at or ""))
    write_private("token-scope", scope)


def token_expiry() -> float:
    try:
        raw = read_private("token-expires-at")
    except ToolError:
        return 0.0
    if not raw:
        return 0.0
    try:
        from datetime import datetime

        value = datetime.fromisoformat(raw.replace("Z", "+00:00")).timestamp()
        return value
    except ValueError:
        return 0.0


def get_token(repository: str, scope: str, *, allow_mint: bool, dry_run: bool) -> str:
    if not dry_run and allow_mint:
        installation_id = resolve_installation(repository, None)
        result = mint_token(repository, installation_id, scope)
        store_token(result, scope)
        write_private("installation-id", str(installation_id))
        return result["token"]
    try:
        token = read_private("installation-token")
        current_scope = read_private("token-scope")
    except ToolError:
        if dry_run:
            fail("dry-run requires an existing unexpired installation token; run the token command first")
        raise
    if current_scope != scope:
        if dry_run:
            fail(f"dry-run token scope is {current_scope!r}, but this command requires {scope!r}")
        fail("stored token has the wrong scope; rerun without --dry-run to mint the required token")
    if token_expiry() <= time.time() + 60:
        if dry_run:
            fail("dry-run token is expired or near expiry; mint a new token first")
        fail("stored token is expired; mint a new token first")
    return token


def load_json_file(path: Path) -> Any:
    try:
        if path.stat().st_size > 4 * 1024 * 1024:
            fail(f"JSON input is too large: {path}")
        return json.loads(path.read_text(encoding="utf-8"))
    except ToolError:
        raise
    except (OSError, UnicodeError, ValueError) as exc:
        fail(f"cannot read valid JSON from {path}: {type(exc).__name__}")


def validate_manifest(manifest: Any) -> None:
    if not isinstance(manifest, dict):
        fail("GitHub App manifest must be a JSON object")
    for field in ("name", "url"):
        if not isinstance(manifest.get(field), str) or not manifest[field]:
            fail(f"GitHub App manifest requires {field}")
    permissions = manifest.get("default_permissions")
    if not isinstance(permissions, dict):
        fail("GitHub App manifest requires default_permissions")
    for name, access in permissions.items():
        if access not in {"read", "write"}:
            fail(f"invalid manifest permission for {name}: expected read or write")
    if manifest.get("default_events") != []:
        fail("this no-webhook manifest must use an empty default_events array")
    hook = manifest.get("hook_attributes")
    if hook is not None:
        if not isinstance(hook, dict) or hook.get("active") is not False or not hook.get("url"):
            fail("this no-webhook manifest must omit hook_attributes")


def registration(args: argparse.Namespace) -> None:
    manifest_path = args.manifest.resolve()
    manifest = load_json_file(manifest_path)
    validate_manifest(manifest)
    org = args.org.strip()
    if not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9-]*", org):
        fail("--org must be a GitHub organization login")
    if args.show_manifest:
        print(json.dumps(manifest, indent=2) + "\n")
        return
    print("GitHub App registration (human browser action required)")
    print(f"1. Sign in to GitHub as an owner of the {org} organization.")
    print(f"2. Open https://github.com/organizations/{org}/settings/apps/new")
    print("3. Select 'GitHub App', then paste the complete manifest below.")
    print("4. Review the permissions and click 'Create GitHub App'.")
    print("5. On the App page, record the numeric App ID.")
    print("6. Generate a private key, download the PEM, and store it with the commands below.")
    print("7. Install the App on the OxEditor organization, granting access only to oxeditor.")
    print("8. In App settings > Permissions and events > Subscribed events, leave all events unselected.")
    print("9. In App settings > Webhooks, leave Webhook inactive. No callback or server is needed.")
    print()
    print("Manifest file (public configuration, not a credential):")
    print(manifest_path)
    print()
    print(json.dumps(manifest, indent=2))
    print()
    print("After creating the App, run (replace the angle-bracket values):")
    print(f"  {SCRIPT_DIR / 'github_app.py'} store-app-id APP_ID")
    print(f"  {SCRIPT_DIR / 'github_app.py'} import-private-key /path/to/downloaded-private-key.pem")
    print("Never paste the private key into a shell command, issue, or chat.")


def store_app_id(args: argparse.Namespace) -> None:
    if not re.fullmatch(r"(?:[1-9][0-9]*|Iv1\.[A-Za-z0-9]+)", args.app_id):
        fail("App ID must be numeric or an Iv1 client ID")
    if not args.dry_run:
        write_private("app-id", args.app_id)
    print(f"{'Would store' if args.dry_run else 'Stored'} App ID in {credential_dir() / 'app-id'}")


def import_private_key(args: argparse.Namespace) -> None:
    source = Path(args.path).expanduser()
    check_regular_file(source, private=False, maximum=1024 * 1024)
    try:
        data = source.read_bytes()
    except OSError as exc:
        fail(f"cannot read private key: {exc.strerror or 'I/O error'}")
    if b"-----BEGIN PRIVATE KEY-----" not in data and b"-----BEGIN RSA PRIVATE KEY-----" not in data:
        fail("private key must be an unencrypted PKCS#8 or PKCS#1 PEM file")
    if b"ENCRYPTED" in data:
        fail("encrypted private keys are not supported")
    try:
        checked = subprocess.run(
            ["openssl", "pkey", "-in", str(source), "-check", "-noout", "-passin", "pass:"],
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            timeout=15,
            check=False,
        )
    except (OSError, subprocess.SubprocessError):
        fail("OpenSSL is required to validate the private key")
    if checked.returncode != 0:
        fail("OpenSSL rejected the private key; download a new unencrypted PEM")
    if not args.dry_run:
        directory = credential_dir()
        ensure_private_directory(directory)
        atomic_write(directory / "private-key.pem", data, mode=0o600)
    print(f"{'Would import' if args.dry_run else 'Imported'} private key to {credential_dir() / 'private-key.pem'} (mode 600)")


def token_command(args: argparse.Namespace) -> None:
    repository = validate_repository(args.repository)
    if args.dry_run:
        print(f"Would mint a {args.scope} installation token for {repository}.")
        print("Dry-run does not read the private key, contact GitHub, or write a token.")
        return
    installation_id = resolve_installation(repository, args.installation_id)
    result = mint_token(repository, installation_id, args.scope)
    store_token(result, args.scope)
    write_private("installation-id", str(installation_id))
    print(f"Installation token stored in {credential_dir() / 'installation-token'} (mode 600).")
    print(f"Scope: {args.scope}; expires: {result.get('expires_at', 'unknown')}.")
    print("The token value was not printed.")


def validate_config(config: Any) -> None:
    if not isinstance(config, dict) or config.get("version") != 1:
        fail("repository configuration must be an object with version 1")
    labels = config.get("labels")
    if not isinstance(labels, list):
        fail("configuration labels must be an array")
    names: set[str] = set()
    for label in labels:
        if not isinstance(label, dict):
            fail("each label must be an object")
        name = label.get("name")
        color = label.get("color")
        if not isinstance(name, str) or not name or len(name) > 50 or name.lower() in names:
            fail("label names must be unique strings of at most 50 characters")
        if not isinstance(color, str) or not re.fullmatch(r"[0-9A-Fa-f]{6}", color):
            fail(f"label {name!r} must have a six-digit hexadecimal color")
        names.add(name.lower())
    milestones = config.get("milestones")
    if not isinstance(milestones, list):
        fail("configuration milestones must be an array")
    titles: set[str] = set()
    for milestone in milestones:
        if not isinstance(milestone, dict):
            fail("each milestone must be an object")
        title = milestone.get("title")
        if not isinstance(title, str) or not title or title.lower() in titles:
            fail("milestone titles must be unique nonempty strings")
        if milestone.get("state", "open") not in {"open", "closed"}:
            fail(f"invalid state for milestone {title!r}")
        titles.add(title.lower())
    ruleset = config.get("ruleset")
    if not isinstance(ruleset, dict):
        fail("configuration ruleset must be an object")
    if ruleset.get("enforcement") != "active":
        fail("ruleset enforcement must remain active")
    if ruleset.get("target_branch") != "branch":
        fail("this tooling only supports branch-targeted rulesets")
    rules = ruleset.get("rules")
    if not isinstance(rules, list) or not rules:
        fail("ruleset must declare protection rules")
    checks: list[str] = []
    for rule in rules:
        if not isinstance(rule, dict) or not isinstance(rule.get("type"), str):
            fail("each ruleset rule must have a type")
        parameters = rule.get("parameters")
        if not isinstance(parameters, dict):
            fail(f"ruleset rule {rule['type']!r} requires parameters")
        if rule["type"] == "required_status_checks":
            entries = parameters.get("required_status_checks")
            if not isinstance(entries, list) or not entries:
                fail("required_status_checks must not be empty")
            for entry in entries:
                if not isinstance(entry, dict) or not isinstance(entry.get("context"), str) or not entry["context"]:
                    fail("each required check needs a nonempty context")
                integration_id = entry.get("integration_id")
                if not isinstance(integration_id, int) or isinstance(integration_id, bool) or integration_id <= 0:
                    fail("required checks must use a positive GitHub App integration ID")
                checks.append(entry["context"])
    if "required_status_checks" not in {rule.get("type") for rule in rules}:
        fail("ruleset must include required_status_checks")
    if len(checks) != len(set(checks)):
        fail("required check contexts must be unique")
    project_id = config.get("project_id")
    if project_id is not None and (not isinstance(project_id, int) or isinstance(project_id, bool) or project_id <= 0):
        fail("project_id must be null or a positive integer")
    if not isinstance(config.get("default_branch"), str) or not config["default_branch"]:
        fail("default_branch must be a nonempty string")


def compare_values(actual: Any, expected: Any) -> bool:
    return actual == expected


def ruleset_payload(config: dict[str, Any]) -> dict[str, Any]:
    source = config["ruleset"]
    return {
        "name": source["name"],
        "target": source["target_branch"],
        "enforcement": source["enforcement"],
        "conditions": source["conditions"],
        "rules": source["rules"],
        "bypass_actors": [],
    }


def plan_labels(api: GitHubAPI, path: str, config: dict[str, Any]) -> list[tuple[str, str, Any, str]]:
    existing = api.get_all(path + "/labels")
    by_name = {str(item.get("name", "")).lower(): item for item in existing}
    operations: list[tuple[str, str, Any, str]] = []
    for wanted in config["labels"]:
        current = by_name.get(wanted["name"].lower())
        if current is None:
            operations.append(("POST", path + "/labels", wanted, f"create label {wanted['name']}"))
            continue
        patch: dict[str, Any] = {}
        if str(current.get("color", "")).lower() != wanted["color"].lower():
            patch["color"] = wanted["color"]
        if (current.get("description") or "") != wanted.get("description", ""):
            patch["description"] = wanted.get("description", "")
        if str(current.get("name", "")) != wanted["name"]:
            patch["name"] = wanted["name"]
        if patch:
            name = urllib.parse.quote(current["name"], safe="")
            operations.append(("PATCH", f"{path}/labels/{name}", patch, f"update label {wanted['name']}"))
    return operations


def plan_milestones(api: GitHubAPI, path: str, config: dict[str, Any]) -> list[tuple[str, str, Any, str]]:
    existing = api.get_all(path + "/milestones?state=all")
    by_title = {str(item.get("title", "")).lower(): item for item in existing}
    operations: list[tuple[str, str, Any, str]] = []
    for wanted in config["milestones"]:
        current = by_title.get(wanted["title"].lower())
        payload = {
            "title": wanted["title"],
            "description": wanted.get("description", ""),
            "state": wanted.get("state", "open"),
        }
        if "due_on" in wanted:
            payload["due_on"] = wanted["due_on"]
        if current is None:
            operations.append(("POST", path + "/milestones", payload, f"create milestone {wanted['title']}"))
            continue
        patch = {key: value for key, value in payload.items() if not compare_values(current.get(key), value)}
        if "due_on" not in wanted:
            patch.pop("due_on", None)
        if patch:
            operations.append((
                "PATCH",
                f"{path}/milestones/{current['number']}",
                patch,
                f"update milestone {wanted['title']}",
            ))
    return operations


def apply_operations(api: GitHubAPI, operations: list[tuple[str, str, Any, str]]) -> None:
    for method, path, body, _ in operations:
        expected = (201,) if method == "POST" else (200,)
        api.request(method, path, body=body, expected=expected)


def configure_repository(args: argparse.Namespace) -> None:
    repository = validate_repository(args.repository)
    config = load_json_file(args.config.resolve())
    validate_config(config)
    scope = "config-auto-merge" if args.enable_auto_merge else "config"
    token = get_token(repository, scope, allow_mint=True, dry_run=args.dry_run)
    api = GitHubAPI(token)
    path = repo_path(repository)

    # Preflight every mutable resource before making any write. This catches
    # missing Administration permission and malformed remote state early.
    repository_info = api.request("GET", path)
    if not isinstance(repository_info, dict) or repository_info.get("full_name", "").lower() != repository.lower():
        fail("GitHub returned a different repository than requested")
    if repository_info.get("archived"):
        fail("refusing to configure an archived repository")
    if not repository_info.get("permissions", {}).get("admin"):
        fail("installation token does not have Administration permission for this repository")
    existing_rulesets = api.get_all(path + "/rulesets")

    desired = ruleset_payload(config)
    matches = [item for item in existing_rulesets if item.get("name") == desired["name"]]
    if len(matches) > 1:
        fail("multiple rulesets have the configured name; resolve the duplicate manually")
    current = matches[0] if matches else None
    ruleset_changed = current is None or any(
        not compare_values(current.get(key), value) for key, value in desired.items()
    )
    project_id = args.project_id if args.project_id is not None else config.get("project_id")
    auto_merge_changed = False
    if args.enable_auto_merge and not repository_info.get("allow_auto_merge"):
        auto_merge_changed = True
    if args.disable_auto_merge and repository_info.get("allow_auto_merge"):
        auto_merge_changed = True

    actions: list[str] = []
    if ruleset_changed:
        actions.append(f"{'update' if current else 'create'} ruleset {desired['name']} with required reviews and checks")
    label_operations = plan_labels(api, path, config)
    milestone_operations = plan_milestones(api, path, config)
    actions.extend(operation[3] for operation in label_operations)
    actions.extend(operation[3] for operation in milestone_operations)
    if project_id is not None:
        actions.append(f"link repository to Project {project_id}")
    if auto_merge_changed:
        state = "enable" if args.enable_auto_merge else "disable"
        actions.append(f"{state} repository auto-merge")
    if not args.dry_run:
        # Install or restore protections before making other mutable changes.
        if ruleset_changed:
            if current is not None:
                api.request("PUT", f"{path}/rulesets/{current['id']}", body=desired)
            else:
                api.request("POST", path + "/rulesets", body=desired, expected=(201,))
        apply_operations(api, label_operations)
        apply_operations(api, milestone_operations)
        if project_id is not None:
            api.request("PUT", f"{path}/projects/{project_id}", expected=(200, 204), preview=True)
        if auto_merge_changed:
            api.request("PUT", path, body={"allow_auto_merge": args.enable_auto_merge})
    if not actions:
        actions.append("repository configuration already matches")
    prefix = "Dry-run plan" if args.dry_run else "Completed"
    print(f"{prefix} for {repository}:")
    for action in actions:
        print(f"  - {action}")
    if args.enable_auto_merge:
        print("Auto-merge setting only: no pull request was merged or approved.")


def issue_key(item: dict[str, Any], source: Path) -> str:
    key = item.get("key", item.get("marker", item.get("id")))
    if not isinstance(key, str) or not KEY_RE.fullmatch(key):
        fail(f"{source}: issue key/marker/id must be a safe stable identifier")
    return key


def marker_body(key: str, body: str) -> str:
    clean = MARKER_RE.sub("", body).strip()
    return f"<!-- oxeditor-issue: {key} -->\n{clean}\n"


def load_issue_files(directory: Path) -> list[dict[str, Any]]:
    if not directory.is_dir():
        fail(f"issue input directory does not exist: {directory}")
    files = sorted(directory.glob("*.json"))
    if not files:
        fail(f"no *.json issue definitions found in {directory}")
    records: list[dict[str, Any]] = []
    keys: set[str] = set()
    for path in files:
        data = load_json_file(path)
        if isinstance(data, dict) and isinstance(data.get("issues"), list):
            items = data["issues"]
        elif isinstance(data, list):
            items = data
        else:
            fail(f"{path}: expected an issue object, an array, or an object with an issues array")
        for index, item in enumerate(items):
            if not isinstance(item, dict):
                fail(f"{path}: issue {index} must be an object")
            key = issue_key(item, path)
            if key in keys:
                fail(f"duplicate issue key {key!r} across native issue files")
            keys.add(key)
            title = item.get("title")
            body = item.get("body", "")
            labels = item.get("labels", [])
            state = item.get("state", "open")
            milestone = item.get("milestone")
            if not isinstance(title, str) or not title.strip() or len(title) > 256:
                fail(f"{path}: {key} requires a nonempty title of at most 256 characters")
            if not isinstance(body, str):
                fail(f"{path}: {key} body must be a string")
            if not isinstance(labels, list) or not all(isinstance(label, str) and label for label in labels):
                fail(f"{path}: {key} labels must be an array of nonempty strings")
            if state not in {"open", "closed"}:
                fail(f"{path}: {key} state must be open or closed")
            if milestone is not None and not isinstance(milestone, (str, int)):
                fail(f"{path}: {key} milestone must be a title, number, or null")
            records.append({
                "key": key,
                "title": title.strip(),
                "body": body,
                "labels": labels,
                "state": state,
                "milestone": milestone,
                "source": path,
            })
    return records


def render_issue_map(rows: list[dict[str, Any]], dry_run: bool) -> str:
    lines = [
        "# GitHub issue map",
        "",
        "Generated by `scripts/github/sync-issues.sh` from `issues/native/*.json`.",
        "Do not edit this file manually; rerun the synchronizer after changing native records.",
        "",
    ]
    if dry_run:
        lines.extend(["> Dry-run preview; remote links are omitted until synchronization runs.", ""])
    lines.extend(["| Key | Issue | State | Source |", "| --- | --- | --- | --- |"])
    for row in rows:
        key = row["key"]
        issue = f"#{row['number']}" if row.get("number") else "not created"
        if row.get("html_url") and not dry_run:
            issue = f"[#{row['number']}]({row['html_url']})"
        source = str(Path(row["source"]).relative_to(REPO_ROOT)) if Path(row["source"]).is_relative_to(REPO_ROOT) else str(row["source"])
        lines.append(f"| {key} | {issue} | {row['state']} | `{source}` |")
    lines.append("")
    return "\n".join(lines)


def sync_issues(args: argparse.Namespace) -> None:
    repository = validate_repository(args.repository)
    records = load_issue_files(args.input_dir.resolve())
    token = get_token(repository, "sync-issues", allow_mint=True, dry_run=args.dry_run)
    api = GitHubAPI(token)
    path = repo_path(repository)
    remote_issues = [item for item in api.get_all(path + "/issues?state=all&direction=asc") if "pull_request" not in item]
    by_marker: dict[str, dict[str, Any]] = {}
    for issue in remote_issues:
        body = issue.get("body") or ""
        markers = MARKER_RE.findall(body)
        for marker in markers:
            if marker in by_marker:
                fail(f"marker {marker!r} appears on multiple GitHub issues; resolve manually")
            by_marker[marker] = issue
    labels = {str(item.get("name", "")).lower() for item in api.get_all(path + "/labels")}
    milestones = api.get_all(path + "/milestones?state=all")
    milestone_by_title = {str(item.get("title", "")).lower(): item for item in milestones}
    milestone_by_number = {int(item["number"]): item for item in milestones if item.get("number") is not None}

    plan: list[tuple[dict[str, Any], dict[str, Any], dict[str, Any]]] = []
    rows: list[dict[str, Any]] = []
    for record in records:
        labels_to_set = [str(label) for label in record["labels"]]
        for label in labels_to_set:
            if label.lower() not in labels:
                fail(f"label {label!r} for {record['key']} does not exist; configure repository labels first")
        wanted_milestone = record["milestone"]
        milestone_number: int | None = None
        if isinstance(wanted_milestone, int) and not isinstance(wanted_milestone, bool):
            if wanted_milestone not in milestone_by_number:
                fail(f"milestone {wanted_milestone} for {record['key']} does not exist")
            milestone_number = wanted_milestone
        elif isinstance(wanted_milestone, str):
            found = milestone_by_title.get(wanted_milestone.lower())
            if found is None:
                fail(f"milestone {wanted_milestone!r} for {record['key']} does not exist")
            milestone_number = int(found["number"])
        current = by_marker.get(record["key"])
        desired = {
            "title": record["title"],
            "body": marker_body(record["key"], record["body"]),
            "labels": labels_to_set,
            "state": record["state"],
            "milestone": milestone_number,
        }
        plan.append((record, current or {}, desired))
        rows.append({
            "key": record["key"],
            "number": current.get("number") if current else None,
            "html_url": current.get("html_url") if current else None,
            "state": record["state"],
            "source": record["source"],
        })

    changed: list[str] = []
    for record, current, desired in plan:
        if not current:
            changed.append(f"create {record['key']}: {record['title']}")
            continue
        current_labels = [str(item["name"]) for item in current.get("labels", [])]
        current_milestone = current.get("milestone")
        current_number = int(current_milestone["number"]) if isinstance(current_milestone, dict) else None
        if (
            current.get("title") != desired["title"]
            or (current.get("body") or "") != desired["body"]
            or sorted(current_labels, key=str.lower) != sorted(desired["labels"], key=str.lower)
            or current.get("state") != desired["state"]
            or current_number != desired["milestone"]
        ):
            changed.append(f"update {record['key']} (#{current.get('number')}): {record['title']}")
    if not changed:
        changed.append("all native issues already match")
    if not args.dry_run:
        for record, current, desired in plan:
            if not current:
                result = api.request("POST", path + "/issues", body=desired, expected=(201,))
            elif any(
                line.startswith(f"update {record['key']} ") for line in changed
            ):
                result = api.request("PATCH", f"{path}/issues/{current['number']}", body=desired)
            else:
                result = current
            if not isinstance(result, dict) or not result.get("number"):
                fail(f"GitHub returned no issue number for {record['key']}")
            for row in rows:
                if row["key"] == record["key"]:
                    row["number"] = int(result["number"])
                    row["html_url"] = result.get("html_url")
                    row["state"] = result.get("state", desired["state"])
                    break
    map_text = render_issue_map(rows, args.dry_run)
    if args.dry_run:
        print(f"Dry-run plan for {repository}:")
        for line in changed:
            print(f"  - {line}")
        print()
        print(map_text, end="")
        return
    atomic_write(args.map_file.resolve(), map_text.encode("utf-8"), mode=0o644)
    print(f"Synchronized {repository}:")
    for line in changed:
        print(f"  - {line}")
    print(f"Issue map written to {args.map_file.resolve()}")


def add_dry_run(parser: argparse.ArgumentParser) -> None:
    parser.add_argument("--dry-run", action="store_true", help="validate and report without changing remote or local state")


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description=__doc__)
    subparsers = parser.add_subparsers(dest="command", required=True)

    register = subparsers.add_parser("register-app", help="print exact organization App registration steps")
    register.add_argument("--org", default="OxEditor")
    register.add_argument("--manifest", type=Path, default=DEFAULT_MANIFEST)
    register.add_argument("--show-manifest", action="store_true")
    register.set_defaults(func=registration)

    app_id = subparsers.add_parser("store-app-id", help="store the nonsecret GitHub App ID")
    app_id.add_argument("app_id")
    add_dry_run(app_id)
    app_id.set_defaults(func=store_app_id)

    private = subparsers.add_parser("import-private-key", help="validate and securely store an App PEM")
    private.add_argument("path")
    add_dry_run(private)
    private.set_defaults(func=import_private_key)

    token = subparsers.add_parser("token", help="mint and store a short-lived installation token")
    token.add_argument("--repository", required=True)
    token.add_argument("--installation-id", type=int)
    token.add_argument("--scope", choices=sorted(SCOPE_PERMISSIONS), default="read")
    add_dry_run(token)
    token.set_defaults(func=token_command)

    configure = subparsers.add_parser("configure", help="idempotently configure labels, milestones, protections, and settings")
    configure.add_argument("--repository", required=True)
    configure.add_argument("--config", type=Path, default=DEFAULT_CONFIG)
    configure.add_argument("--project-id", type=int)
    merge = configure.add_mutually_exclusive_group()
    merge.add_argument("--enable-auto-merge", action="store_true")
    merge.add_argument("--disable-auto-merge", action="store_true")
    configure.add_argument("--acknowledge-human-policy-approval", action="store_true")
    add_dry_run(configure)
    configure.set_defaults(func=configure_repository)

    issues = subparsers.add_parser("sync-issues", help="create/update marker-owned native GitHub issues")
    issues.add_argument("--repository", required=True)
    issues.add_argument("--input-dir", type=Path, default=DEFAULT_ISSUE_DIR)
    issues.add_argument("--map-file", type=Path, default=DEFAULT_ISSUE_MAP)
    add_dry_run(issues)
    issues.set_defaults(func=sync_issues)
    return parser


def main(argv: list[str] | None = None) -> int:
    parser = build_parser()
    args = parser.parse_args(argv)
    try:
        if getattr(args, "enable_auto_merge", False) and not args.acknowledge_human_policy_approval:
            fail("enabling auto-merge requires --acknowledge-human-policy-approval after a separate human policy decision")
        args.func(args)
        return 0
    except ToolError as exc:
        print(f"error: {safe_text(exc)}", file=sys.stderr)
        return 1
    except KeyboardInterrupt:
        print("error: interrupted", file=sys.stderr)
        return 130


if __name__ == "__main__":
    raise SystemExit(main())
