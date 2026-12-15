#!/usr/bin/env python3
"""Local, operation-scoped GitHub broker. Tokens never cross the socket."""

import argparse
import json
import os
import re
import socket
import socketserver
import struct
import subprocess
import sys
import tempfile
from pathlib import Path

ALLOWED = {
    "author": {"issue_view", "pr_create"},
    "reviewer": {"pr_view", "pr_diff", "checks_view", "review_submit"},
}
EVENTS = {"COMMENT", "REQUEST_CHANGES"}
SECRET_RE = re.compile(r"(?:sk-ant-[A-Za-z0-9_-]+|gh[pousr]_[A-Za-z0-9_]+|github_pat_[A-Za-z0-9_]+)")


def audit(path, event, **fields):
    record = {"event": event, "pid": os.getpid(), **fields}
    data = (json.dumps(record, sort_keys=True) + "\n").encode()
    fd = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_APPEND, 0o600)
    try:
        os.write(fd, data)
    finally:
        os.close(fd)


class Broker(socketserver.StreamRequestHandler):
    def handle(self):
        peer_pid, peer_uid, _ = struct.unpack(
            "3i", self.connection.getsockopt(socket.SOL_SOCKET, socket.SO_PEERCRED, 12))
        if peer_uid != os.getuid():
            self.reply({"ok": False, "error": "peer_denied"}, {})
            return
        secret_values = self.server.secret_values
        line = self.rfile.readline(1_048_577)
        if len(line) > 1_048_576 or not line.endswith(b"\n"):
            self.reply({"ok": False, "error": "invalid_request"}, secret_values)
            return
        try:
            request = json.loads(line)
        except (ValueError, UnicodeDecodeError):
            self.reply({"ok": False, "error": "invalid_json"}, secret_values)
            return
        if not isinstance(request, dict) or set(request) != {"op", "args"}:
            self.reply({"ok": False, "error": "invalid_request"}, secret_values)
            return
        op = request["op"]
        args = request["args"]
        allowed = op in ALLOWED[self.server.role]
        audit(self.server.audit_path, "github_request", role=self.server.role,
              op=op if isinstance(op, str) else "invalid", allowed=allowed)
        if not allowed or not isinstance(args, dict):
            self.reply({"ok": False, "error": "operation_denied"}, secret_values)
            return
        if op == "review_submit":
            if args not in ({"event": "COMMENT"}, {"event": "REQUEST_CHANGES"}):
                self.reply({"ok": False, "error": "invalid_arguments"}, secret_values)
                return
        elif args != {}:
            self.reply({"ok": False, "error": "invalid_arguments"}, secret_values)
            return
        try:
            stdout, stderr, code = self.execute(op, args)
        except Exception as exc:
            audit(self.server.audit_path, "github_failure", role=self.server.role,
                  op=op, error_type=type(exc).__name__)
            self.reply({"ok": False, "error": "broker_failure"}, secret_values)
            return
        for name, value in secret_values.items():
            stdout = stdout.replace(value, "[REDACTED]")
            stderr = stderr.replace(value, "[REDACTED]")
        stdout = SECRET_RE.sub("[REDACTED]", stdout)
        stderr = SECRET_RE.sub("[REDACTED]", stderr)
        audit(self.server.audit_path, "github_response", role=self.server.role,
              op=op, exit_code=code)
        self.reply({"ok": code == 0, "stdout": stdout, "stderr": stderr,
                    "exit_code": code}, secret_values)

    def reply(self, value, secrets):
        data = json.dumps(value).encode() + b"\n"
        if len(data) > 4_194_304:
            data = json.dumps({"ok": False, "error": "response_too_large"}).encode() + b"\n"
        self.wfile.write(data)

    def execute(self, op, args):
        if self.server.mock:
            return self.mock(op, args)
        commands = {
            "issue_view": ["gh", "issue", "view", str(self.server.number),
                           "--repo", self.server.repo, "--json",
                           "number,title,body,labels,url"],
            "pr_view": ["gh", "pr", "view", str(self.server.number),
                        "--repo", self.server.repo, "--json",
                        "number,title,body,baseRefName,headRefName,closingIssuesReferences,url"],
            "pr_diff": ["gh", "pr", "diff", str(self.server.number),
                        "--repo", self.server.repo],
            "checks_view": ["gh", "pr", "view", str(self.server.number),
                            "--repo", self.server.repo, "--json", "statusCheckRollup"],
            "pr_create": ["gh", "pr", "create", "--repo", self.server.repo,
                          "--base", self.server.base, "--head", self.server.head,
                          "--title", self.server.title, "--body-file", self.server.body],
            "review_submit": ["gh", "pr", "review", str(self.server.number),
                              "--repo", self.server.repo, "--event", args["event"],
                              "--body-file", self.server.review_body],
        }
        result = subprocess.run(commands[op], capture_output=True, text=True,
                                timeout=self.server.timeout, check=False)
        return result.stdout, result.stderr, result.returncode

    def mock(self, op, args):
        fixture = self.server.fixture
        if op == "issue_view":
            value = fixture["issue"]
        elif op == "pr_view":
            value = {key: fixture["pr"][key] for key in
                     ("number", "title", "body", "baseRefName", "headRefName", "closingIssuesReferences", "url")}
        elif op == "pr_diff":
            return fixture["diff"], "", 0
        elif op == "checks_view":
            value = {"statusCheckRollup": fixture["checks"]}
        elif op == "pr_create":
            return fixture["pr"]["url"], "", 0
        elif op == "review_submit":
            audit(self.server.audit_path, "mock_review_submitted",
                  role=self.server.role, review_event=args["event"])
            return fixture["pr"]["url"], "", 0
        else:
            return "", "unknown mock operation", 2
        return json.dumps(value), "", 0


class Server(socketserver.ThreadingMixIn, socketserver.UnixStreamServer):
    daemon_threads = True


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--role", required=True, choices=sorted(ALLOWED))
    parser.add_argument("--repo", required=True)
    parser.add_argument("--number", required=True, type=int)
    parser.add_argument("--run-dir", required=True)
    parser.add_argument("--audit", required=True)
    parser.add_argument("--timeout", required=True, type=int)
    parser.add_argument("--mock", action="store_true")
    parser.add_argument("--fixture")
    parser.add_argument("--base")
    parser.add_argument("--head")
    parser.add_argument("--title")
    parser.add_argument("--body")
    parser.add_argument("--review-body")
    options = parser.parse_args()
    run_dir = Path(options.run_dir).resolve()
    os.umask(0o077)
    audit_path = Path(options.audit)
    fixture = {}
    if options.mock:
        if not options.fixture:
            parser.error("mock mode requires --fixture")
        fixture = json.loads(Path(options.fixture).read_text(encoding="utf-8"))
    if options.role == "author" and not options.mock:
        if not all((options.base, options.head, options.title, options.body)):
            parser.error("author broker requires publication arguments")
    if options.role == "reviewer" and not options.mock and not options.review_body:
        parser.error("reviewer broker requires --review-body")
    socket_path = run_dir / "broker.sock"
    server = Server(str(socket_path), Broker)
    server.role = options.role
    server.repo = options.repo
    server.number = options.number
    server.audit_path = str(audit_path)
    server.timeout = options.timeout
    server.mock = options.mock
    server.fixture = fixture
    server.base = options.base
    server.head = options.head
    server.title = options.title
    server.body = options.body
    server.review_body = options.review_body
    server.secret_values = {name: os.environ[name] for name in
                            ("GH_TOKEN", "GITHUB_TOKEN") if os.environ.get(name)}
    server.request_queue_size = 4
    audit(audit_path, "broker_started", role=options.role, mock=options.mock)
    try:
        server.serve_forever(poll_interval=0.1)
    finally:
        server.server_close()
        socket_path.unlink(missing_ok=True)
        audit(audit_path, "broker_stopped", role=options.role)


if __name__ == "__main__":
    main()
