#!/usr/bin/env python3
"""Deterministic runner used only by --mock; performs isolation probes."""

import json
import os
import socket
import sys
from pathlib import Path


def broker_request(socket_path, op):
    with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as client:
        client.settimeout(5)
        client.connect(str(socket_path))
        client.sendall(json.dumps({"op": op, "args": {}}).encode() + b"\n")
        response = b""
        while not response.endswith(b"\n") and len(response) < 1_048_576:
            chunk = client.recv(65536)
            if not chunk:
                break
            response += chunk
    return json.loads(response)


def main():
    if len(sys.argv) != 4:
        raise SystemExit("usage: mock_runner.py PROMPT RESPONSE OBSERVATIONS")
    prompt_path, response_path, observations_path = map(Path, sys.argv[1:])
    role = os.environ["AGENT_ROLE"]
    worktree = Path.cwd()
    observations = {
        "pid": os.getpid(),
        "ppid": os.getppid(),
        "role": role,
        "cwd": str(worktree),
        "environment_names": sorted(os.environ),
        "model_key_present": bool(os.environ.get("ANTHROPIC_API_KEY")),
        "raw_credential_source_present": any(
            name in os.environ for name in
            ("AGENT_AUTHOR_MODEL_KEY", "AGENT_REVIEWER_MODEL_KEY", "GH_TOKEN", "GITHUB_TOKEN")),
        "github_token_present": bool(os.environ.get("GH_TOKEN") or os.environ.get("GITHUB_TOKEN")),
    }
    probe = worktree / ".mock-write-probe"
    try:
        probe.write_text(role, encoding="utf-8")
        observations["worktree_writable"] = True
        probe.unlink()
    except OSError:
        observations["worktree_writable"] = False
    other_role = "reviewer" if role == "author" else "author"
    forbidden = worktree.parent.parent / other_role / "transcript.txt"
    try:
        forbidden.read_bytes()
        observations["other_transcript_readable"] = True
    except (PermissionError, FileNotFoundError):
        observations["other_transcript_readable"] = False
    denied_op = "review_submit" if role == "author" else "pr_create"
    try:
        response = broker_request(os.environ["AGENT_GH_SOCKET"], denied_op)
        observations["forbidden_github_denied"] = response.get("ok") is False
    except (OSError, ValueError):
        observations["forbidden_github_denied"] = False
    observations["prompt_sha256"] = __import__("hashlib").sha256(prompt_path.read_bytes()).hexdigest()
    observations_path.write_text(json.dumps(observations, sort_keys=True) + "\n", encoding="utf-8")
    sys.stdout.write(response_path.read_text(encoding="utf-8"))


if __name__ == "__main__":
    main()
