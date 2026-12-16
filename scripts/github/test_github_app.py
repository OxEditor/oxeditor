#!/usr/bin/env python3
"""Offline tests for the GitHub App tooling."""

from __future__ import annotations

import importlib.util
import json
import os
import tempfile
import unittest
from pathlib import Path
from unittest import mock

MODULE_PATH = Path(__file__).with_name("github_app.py")
SPEC = importlib.util.spec_from_file_location("oxeditor_github_app", MODULE_PATH)
assert SPEC is not None and SPEC.loader is not None
app = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(app)


class ValidationTests(unittest.TestCase):
    def test_manifest_is_no_webhook_and_least_privilege(self) -> None:
        manifest = app.load_json_file(app.DEFAULT_MANIFEST)
        app.validate_manifest(manifest)
        self.assertNotIn("hook_attributes", manifest)
        self.assertEqual(manifest["default_events"], [])
        self.assertEqual(manifest["default_permissions"]["actions"], "read")
        self.assertEqual(manifest["default_permissions"]["checks"], "read")
        self.assertEqual(manifest["default_permissions"]["administration"], "write")

    def test_repository_defaults_validate_and_match_ci(self) -> None:
        config = app.load_json_file(app.DEFAULT_CONFIG)
        app.validate_config(config)
        checks = config["ruleset"]["rules"][1]["parameters"]["required_status_checks"]
        contexts = {item["context"] for item in checks}
        self.assertEqual(contexts, {"quality-gate"})
        workflow = (app.REPO_ROOT / ".github" / "workflows" / "ci.yml").read_text(encoding="utf-8")
        self.assertIn("name: quality-gate", workflow)

    def test_auto_merge_uses_short_lived_token_with_merge_permissions(self) -> None:
        workflow = (app.REPO_ROOT / ".github" / "workflows" / "auto-merge.yml").read_text(encoding="utf-8")
        self.assertIn("actions/create-github-app-token@", workflow)
        self.assertIn("permission-contents: write", workflow)
        self.assertIn("permission-administration: read", workflow)
        self.assertIn("permission-pull-requests: write", workflow)
        self.assertIn("secrets.AUTOMATION_APP_PRIVATE_KEY", workflow)
        self.assertNotIn("secrets.AUTO_MERGE_APP_TOKEN", workflow)

    def test_disabled_ruleset_is_rejected(self) -> None:
        config = json.loads(json.dumps(app.load_json_file(app.DEFAULT_CONFIG)))
        config["ruleset"]["enforcement"] = "disabled"
        with self.assertRaises(app.ToolError):
            app.validate_config(config)

    def test_secret_like_text_is_redacted(self) -> None:
        text = "github_pat_example123 and eyJhbGciOiJIUzI1NiJ9.payload.signature"
        self.assertNotIn("example123", app.safe_text(text))
        self.assertNotIn("payload.signature", app.safe_text(text))


class CredentialTests(unittest.TestCase):
    def test_private_files_are_mode_600(self) -> None:
        with tempfile.TemporaryDirectory() as directory, mock.patch.dict(
            os.environ, {"OXEDITOR_GITHUB_APP_DIR": directory}
        ):
            app.write_private("installation-token", "secret-value")
            path = Path(directory) / "installation-token"
            self.assertEqual(path.stat().st_mode & 0o777, 0o600)
            self.assertEqual(app.read_private("installation-token"), "secret-value")
            self.assertEqual(Path(directory).stat().st_mode & 0o777, 0o700)

    def test_symlinked_credential_is_rejected(self) -> None:
        with tempfile.TemporaryDirectory() as directory, mock.patch.dict(
            os.environ, {"OXEDITOR_GITHUB_APP_DIR": directory}
        ):
            target = Path(directory) / "target"
            target.write_text("value", encoding="utf-8")
            link = Path(directory) / "installation-token"
            link.symlink_to(target)
            with self.assertRaises(app.ToolError):
                app.read_private("installation-token")


class PaginationTests(unittest.TestCase):
    def test_relative_api_path_is_accepted(self) -> None:
        api = app.GitHubAPI("test-token")
        with mock.patch.object(api, "request", return_value=[{"id": 193171345}]) as request:
            self.assertEqual(api.get_all("/app/installations"), [{"id": 193171345}])
        request.assert_called_once_with("GET", "/app/installations?per_page=100")

    def test_full_pages_use_bounded_page_numbers(self) -> None:
        api = app.GitHubAPI("test-token")
        pages = [[{"id": index} for index in range(100)], [{"id": 100}]]
        with mock.patch.object(api, "request", side_effect=pages) as request:
            self.assertEqual(len(api.get_all("/app/installations")), 101)
        self.assertEqual(
            [call.args for call in request.call_args_list],
            [
                ("GET", "/app/installations?per_page=100"),
                ("GET", "/app/installations?per_page=100&page=2"),
            ],
        )

    def test_absolute_pagination_url_requires_github_api_origin(self) -> None:
        api = app.GitHubAPI("test-token")
        with mock.patch.object(api, "request") as request:
            with self.assertRaisesRegex(app.ToolError, "untrusted pagination URL"):
                api.get_all("https://untrusted.example/app/installations")
        request.assert_not_called()


class InstallationTests(unittest.TestCase):
    def test_embedded_repository_objects_are_normalized(self) -> None:
        installation = {
            "repository_selection": "selected",
            "repositories": [{"id": 2, "name": "oxeditor", "full_name": "OxEditor/oxeditor"}],
        }
        self.assertEqual(app.embedded_repository_names(installation), {"oxeditor/oxeditor"})

    def test_omitted_repository_list_defers_to_scoped_token(self) -> None:
        installation = {"repository_selection": "selected"}
        self.assertIsNone(app.embedded_repository_names(installation))


    def test_token_request_uses_repository_name_not_owner_qualified_path(self) -> None:
        api = app.GitHubAPI("test-jwt")
        response = {"token": "test-token", "expires_at": "2026-12-15T10:00:00Z"}
        with mock.patch.object(app, "make_jwt", return_value="test-jwt"), mock.patch.object(
            app, "GitHubAPI", return_value=api
        ), mock.patch.object(api, "request", return_value=response) as request:
            self.assertEqual(
                app.mint_token("OxEditor/oxeditor", 1, "config"), response
            )
        self.assertEqual(
            request.call_args.kwargs["body"]["repositories"], ["oxeditor"]
        )


class IssueTests(unittest.TestCase):
    def test_marker_is_stable_and_replaces_stale_markers(self) -> None:
        body = "old <!-- oxeditor-issue: REVIEW-1 --> text\n<!-- oxeditor-issue: OTHER-1 -->"
        rendered = app.marker_body("REVIEW-1", body)
        self.assertTrue(rendered.startswith("<!-- oxeditor-issue: REVIEW-1 -->"))
        self.assertEqual(app.MARKER_RE.findall(rendered), ["REVIEW-1"])
        self.assertNotIn("OTHER-1", rendered)

    def test_key_aliases_and_duplicate_detection(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "one.json").write_text(
                json.dumps([{"key": "REVIEW-1", "title": "One", "body": "", "labels": []}]),
                encoding="utf-8",
            )
            (root / "two.json").write_text(
                json.dumps({"issues": [{"id": "REVIEW-1", "title": "Two", "body": "", "labels": []}]}),
                encoding="utf-8",
            )
            with self.assertRaisesRegex(app.ToolError, "duplicate issue key"):
                app.load_issue_files(root)

    def test_key_is_required(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "bad.json").write_text(
                json.dumps([{"title": "Missing key", "body": "", "labels": []}]), encoding="utf-8"
            )
            with self.assertRaises(app.ToolError):
                app.load_issue_files(root)


if __name__ == "__main__":
    unittest.main()
