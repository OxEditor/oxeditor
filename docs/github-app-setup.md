# GitHub App and repository setup

This runbook creates a private, organization-owned GitHub App for local OxEditor repository maintenance. It does not create a remote, push code, commit, approve a pull request, or merge anything. Hosted setup has not been exercised by creating this runbook.

The implementation is deliberately local and polling-based. There is no webhook server, callback server, OAuth flow, or background process. Short-lived installation tokens replace a long-lived personal access token.

## Files

| Path | Purpose |
| --- | --- |
| `.github/github-app-manifest.json` | Organization App registration manifest; contains no secrets |
| `scripts/github/register-app.sh` | Prints the exact browser registration procedure and manifest |
| `scripts/github/mint-installation-token.sh` | Mints and stores a repository-scoped installation token |
| `scripts/github/configure-repository.sh` | Idempotently applies labels, milestones, ruleset, required check, optional Project link, and repository auto-merge setting |
| `scripts/github/sync-issues.sh` | Creates or updates marker-owned issues from `issues/native/*.json` |
| `scripts/github/repository-config.json` | Declarative labels, milestones, ruleset, and check defaults |
| `scripts/github/github_app.py` | Standard-library implementation used by the shell entry points |
| `scripts/github/test_github_app.py` | Offline validation, marker, redaction, and credential-permission tests |

Requirements: Python 3.9 or newer and OpenSSL on `PATH`. No Python packages, `gh`, `jq`, or GitHub CLI authentication are required.

## 1. Review and register the App in a browser

Run the registration helper from the repository root:

```sh
./scripts/github/register-app.sh
```

The helper validates `.github/github-app-manifest.json` and prints the full JSON to paste. To inspect only the JSON, run:

```sh
./scripts/github/register-app.sh --show-manifest
```

Then perform these browser steps yourself:

1. Sign in to GitHub with an account that has organization-owner permission for `OxEditor`.
2. Open <https://github.com/organizations/OxEditor/settings/apps/new>.
3. Choose **GitHub App**.
4. Replace the contents of the manifest text area with the complete JSON printed by the helper. The `url` is the OxEditor repository homepage; it is not a webhook endpoint.
5. Review the requested permissions and click **Create GitHub App**.
6. Confirm the resulting App is owned by `OxEditor`, not by an individual. Confirm **Visibility** is private.
7. Open **General** and copy the numeric **App ID**. A client ID beginning with `Iv1.` is also accepted by the signing code.
8. Under **Permissions and events > Subscribed events**, leave every event unselected. The manifest has an empty `default_events` list and omits `hook_attributes`; this is the intended no-webhook configuration.
9. Under **Webhooks**, confirm the webhook is inactive and has no secret or delivery URL. No local listener is needed.

If a future maintainer adds `hook_attributes` or nonempty `default_events`, the registration helper rejects the manifest rather than silently enabling event delivery.

### Permission rationale

The manifest requests the following repository permissions:

| Permission | Level | Reason |
| --- | --- | --- |
| Metadata | Read | Mandatory repository identity and installation discovery |
| Issues | Write | Labels, milestones, and native issue synchronization |
| Pull requests | Write | Pull-request merge setting support |
| Contents | Write | Enabling repository auto-merge and future authorized merge operations |
| Administration | Write | Repository rulesets and the repository auto-merge setting |
| Actions | Read | Read-only visibility; no workflow dispatch or mutation |
| Checks | Read | Read-only visibility; ruleset check contexts do not require check-write |

`Administration: write` is powerful and is required by GitHub's repository ruleset API. Restrict installation to `OxEditor/oxeditor`, and keep the App private. The scripts do not add bypass actors or disable enforcement.

`Projects` is an organization permission, not a repository manifest permission. The manifest therefore does **not** request it. Project linking is optional and disabled in the default configuration. To enable it, an organization owner must explicitly add **Organization permissions > Projects > Read and write** in the App settings, save, and approve the organization permission update. Do not grant unrelated organization permissions.

## 2. Store the App ID and private key locally

Create the protected credential directory and store the App ID:

```sh
umask 077
./scripts/github/github_app.py store-app-id 123456
```

Replace `123456` with the actual App ID. Do not invent or reuse an example value.

Download the private key through GitHub's UI:

1. Open the organization App settings page.
2. Under **Private keys**, click **Generate a private key**.
3. Save the downloaded PEM somewhere outside the repository, preferably in a directory only your account can read.
4. Import it with the helper; the key contents are never printed or passed as a command-line data:

```sh
./scripts/github/github_app.py import-private-key "$HOME/Downloads/oxeditor.2026-12-15.private-key.pem"
```

Use the actual downloaded filename. The importer rejects encrypted keys, invalid PEM data, oversized files, and symlinks. It validates the key with OpenSSL before storing it.

The resulting files are:

```text
~/.config/oxeditor/github-app/
├── app-id                 # nonsecret identifier, mode 600
├── private-key.pem        # signing key, mode 600
├── installation-id        # most recently selected installation
├── installation-token     # short-lived token, mode 600
├── token-expires-at       # token expiry, not a credential
└── token-scope            # requested token permission scope
```

The directory is mode `700`; private files are written atomically with mode `600`. The helpers reject symlinked credential files and credential files readable by group or other users. Never commit this directory, paste its contents into issues, or attach it to logs. The token commands never print token values or private keys.

For an isolated test or alternate home, `OXEDITOR_GITHUB_APP_DIR` can point to a different directory. The same permission and symlink checks apply. Do not point it at a shared directory.

## 3. Install the App on the organization repository

In the browser:

1. From the organization App page, open **Install App** in the sidebar.
2. Click **Install**.
3. Choose **Only select repositories**.
4. Select only `oxeditor`.
5. Click **Install** and approve any organization permission prompt.

Do not grant access to all current or future repositories. The App must be installed before any installation token can be minted.

## 4. Mint an installation token

The default `read` scope is useful for validation and read-only troubleshooting:

```sh
./scripts/github/mint-installation-token.sh \
  --repository OxEditor/oxeditor \
  --scope read
```

The helper signs a JWT whose lifetime is at most ten minutes, discovers the unique installation containing `oxeditor`, requests a one-hour installation token limited to that repository, and stores it in the protected directory. If multiple installations match, pass `--installation-id NUMBER` explicitly. The command prints only the storage path, scope, and expiry.

Available scopes are:

- `read`: metadata read only.
- `sync-issues`: metadata and issue writes.
- `config`: metadata, issue, and administration writes.
- `config-auto-merge`: the configuration scope plus contents and pull-request writes.

`configure-repository.sh` and `sync-issues.sh` mint the exact scope they need automatically on a real run. A dry run never mints or refreshes a token; it requires an existing token with the matching scope and more than 60 seconds of validity.

## 5. Configure labels, milestones, protections, and auto-merge

First validate the declarative configuration and inspect the plan with an existing read token:

```sh
./scripts/github/mint-installation-token.sh --repository OxEditor/oxeditor --scope read
./scripts/github/configure-repository.sh --repository OxEditor/oxeditor --dry-run
```

A configuration dry run requires a `config` token because it must read labels, milestones, and rulesets. Mint that scope after reviewing the local config:

```sh
./scripts/github/mint-installation-token.sh --repository OxEditor/oxeditor --scope config
./scripts/github/configure-repository.sh --repository OxEditor/oxeditor --dry-run
```

Apply the configuration:

```sh
./scripts/github/configure-repository.sh --repository OxEditor/oxeditor
```

The command is idempotent. It:

- creates or updates the labels defined in `docs/governance/labels.md`;
- creates or updates the documented `M0` through `M5` milestones;
- creates or updates the named branch ruleset for `~DEFAULT_BRANCH`;
- requires one approving review, stale-review dismissal, approval after the latest push, and resolved review threads;
- requires the exact `quality-gate` check context from the current CI workflow and strict up-to-date branches;
- sets no bypass actors;
- leaves repository auto-merge unchanged unless explicitly requested.

Rulesets are applied before labels, milestones, Project links, or auto-merge settings. Existing unmarked issues and unrelated labels/milestones are left alone. Remote reads and input validation happen before writes; GitHub API failures stop the command rather than weakening protection. A partial metadata update can still occur if a later write fails, so rerun the idempotent command after fixing the reported problem.

### Auto-merge requires a separate human decision

The repository auto-merge setting is not enabled by this runbook or by the default configuration. Enabling it does not approve or merge any particular pull request. It only permits eligible pull requests to use GitHub's auto-merge feature.

After the independent human policy decision required by `docs/governance/automation.md`, run:

```sh
./scripts/github/mint-installation-token.sh \
  --repository OxEditor/oxeditor \
  --scope config-auto-merge
./scripts/github/configure-repository.sh \
  --repository OxEditor/oxeditor \
  --enable-auto-merge \
  --acknowledge-human-policy-approval
```

The acknowledgement is a fail-closed confirmation flag, not evidence of approval. Record the actual decision and audit link in the repository's governance process. To reverse the setting after authorization:

```sh
./scripts/github/configure-repository.sh \
  --repository OxEditor/oxeditor \
  --disable-auto-merge
```

### Optional Project link

The default `project_id` is `null`. ProjectV2/classic-project API support must be verified against the target GitHub product before relying on this optional operation. If it is supported for the chosen project, an organization owner first grants the App the organization Projects permission described above, then supplies the numeric project ID:

```sh
./scripts/github/configure-repository.sh \
  --repository OxEditor/oxeditor \
  --project-id 123456
```

The ID is a GitHub project database ID, not a project number guessed from its URL. The helper uses the repository-project linking endpoint with the preview media type. If GitHub rejects the ID or project type, leave Project linking disabled and link the repository manually in the browser; do not broaden organization permissions just to force the operation.

## 6. Synchronize native issue records

Native issue content is authored separately under `issues/native/`. Each JSON file may contain one issue object, an array of issue objects, or an object with an `issues` array. Required and supported fields are:

```json
{
  "key": "REVIEW-1",
  "title": "Short actionable title",
  "body": "Original Markdown body without an ownership marker.",
  "labels": ["type: chore", "area: automation"],
  "milestone": "M0",
  "source": "local review record",
  "verdict": "confirmed"
}
```

- `key` is the stable identifier and generates `<!-- oxeditor-issue: KEY -->`. `marker` and then `id` are accepted as fallback field names.
- `title`, `body`, and `labels` are required in practice; `labels` may be an empty array.
- `milestone` may be a milestone title, numeric milestone number, or `null`.
- `state` may be `open` or `closed`; the default is `open`.
- Additional fields such as `source` and `verdict` remain in the native JSON but are not interpreted as policy or approval.

The key must contain only letters, digits, dots, underscores, or hyphens and start with a letter or digit. Duplicate keys across files are rejected.

Run a preview before applying:

```sh
./scripts/github/sync-issues.sh --repository OxEditor/oxeditor --dry-run
```

Apply and generate the derived map:

```sh
./scripts/github/sync-issues.sh --repository OxEditor/oxeditor
```

The synchronizer:

1. Validates all local records before any write.
2. Reads all open and closed repository issues, excluding pull requests.
3. Finds existing issues only by the HTML ownership marker; it never assumes that a matching title means ownership.
4. Fails if a marker appears on multiple issues or if a referenced label/milestone does not exist.
5. Creates missing issues and updates only title, body, labels, milestone, and state on marker-owned issues.
6. Removes stale ownership markers from a native body and inserts exactly one stable marker.
7. Writes the generated `docs/github-issue-map.md` after remote synchronization succeeds.

An unmarked issue with the same title is never overwritten. This is intentional: duplicate titles are safer than destructive automation. Dry runs print the plan and map preview without changing remote issues or the map file.

## Verification and rollback

Run the offline tests:

```sh
python3 -I scripts/github/test_github_app.py -v
```

The tests do not contact GitHub. Live App registration, installation-token minting, ruleset application, Project linking, and hosted CI remain unverified until an authorized operator performs them.

To stop using the App:

1. Uninstall it from the organization or repository in GitHub settings; this revokes installation tokens.
2. Delete the local private key and token files from `~/.config/oxeditor/github-app/`.
3. If a ruleset must be removed, have an organization owner inspect its audit history and remove it manually. The tooling intentionally has no command to disable or delete protections.

Official references:

- [Creating a GitHub App from a manifest](https://docs.github.com/en/apps/sharing-github-apps/creating-a-github-app-from-a-manifest)
- [Generating a GitHub App JWT](https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/generating-a-json-web-token-jwt-for-a-github-app)
- [Generating an installation access token](https://docs.github.com/en/apps/authenticating-with-github-apps#generating-an-installation-access-token)
- [Repository rulesets REST API](https://docs.github.com/en/rest/repos/rules)
- [GitHub App permissions](https://docs.github.com/en/apps/creating-github-apps/registering-a-github-app/choosing-permissions-for-a-github-app)
