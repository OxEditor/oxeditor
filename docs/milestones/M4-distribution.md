# M4 — Cross-Platform Distribution

## Purpose

M4 delivers verified, recoverable installation and update channels for supported desktop platforms. Packaging is Windows-first but must not imply support for untested platforms. This is an acceptance specification, not a completion report. Current status: **planned**.

中文摘要：M4验证各平台干净安装、编辑保存、更新与卸载；产物必须来自已通过该平台测试的提交，签名和商店审核不能凭空宣称。

## Entry conditions and authority

- Required M1 large-file safety, M2 professional workflow, and M3 plugin containment evidence is reviewed for the candidate.
- Each distribution issue has exactly one primary milestone, normally `M4`, and links platform capability IDs.
- Packaging, signing, notarization, store submission, release, and supply-chain changes require human approval.
- GitHub Issues hold acceptance and evidence; release notes and Project cards summarize rather than replace them.

## Scope and channels

| Platform | Required channels and capability |
| --- | --- |
| Windows 11 | MSIX clean install, open/edit/save, update, uninstall (`PLATFORM-1`); Store submission only when separately authorized |
| Linux | AppImage and strict Snap install/open/edit/save/update/uninstall (`PLATFORM-2`) |
| macOS | App bundle with sandbox/scoped access, clean install/edit/save/update, signing and notarization when authorized (`PLATFORM-3`) |

M4 includes channel-specific installation docs, artifact integrity metadata, recovery instructions, and release notes. It does not guarantee Store approval, possession of signing credentials, or GitHub-hosted SHA-256 repository support.

## Measurable acceptance gates

### Build provenance and artifact integrity

- Every package is built from an authorized commit that passed that platform's required build and acceptance tests. Untested or failed platforms are excluded from the release manifest.
- Build records include commit, toolchain, dependency lockfile, build command, platform runner, artifact filename, and test links.
- Generate SHA-256 checksums for release artifacts and verify them after download/staging. Also verify any platform-required signing or notarization result. Do not claim GitHub SHA-256 Git hosting or `gh` interoperability without separate verification.
- Produce a software bill of materials and license/dependency inventory for shipped artifacts. Resolve prohibited or unreviewed dependencies before release.
- Rebuild checks compare expected artifact contents where reproducible; explain timestamp, signing, or platform-caused differences rather than hiding them.
- No artifact or build record contains credentials, tokens, private email, signing material, or private user data.

### Clean installation and core workflows

- On a clean VM or equivalent isolated profile for each supported platform and channel, install the candidate without developer-only setup.
- Open, edit, save, undo, redo, close, and reopen a deterministic fixture; verify expected bytes and SHA-256 where byte preservation is required.
- Verify file associations, file pickers, menus, shortcuts, themes, and host-native UI behavior, or explicitly exclude the association with a documented reason.
- Verify accessibility basics: keyboard-only core workflow, visible focus, high contrast, DPI scaling, and the platform screen-reader smoke test. Report unavailable assistive-technology runs as skipped.
- Run the representative M2 professional workflow and M3 plugin load/disable smoke test against the installed artifact, not only a development build.

### Update, rollback, and removal

- Test update from the previous supported candidate, interrupted download, interrupted installation, failed verification, insufficient permission, and cancellation. Failure leaves the prior working installation usable and preserves user documents.
- Test downgrade or rollback policy explicitly. Never delete or overwrite user documents to complete an update or rollback.
- Verify update metadata is authenticated by the platform mechanism where available and rejects mismatched architecture, version, or checksum.
- Uninstall removes application-owned files while preserving user documents and settings according to documented policy. Reinstall and recovery behavior match the docs.
- Recovery instructions work without developer tools and cover corrupted installation, lost channel access, and failed update.

### Platform confinement and store readiness

- `PLATFORM-1` records MSIX install, update, uninstall, file access, and signing results. Store submission and approval are separate externally controlled gates.
- `PLATFORM-2` verifies strict Snap confinement, user-selected file access, confined storage, and external-tool restrictions. Denied access is explained without data loss.
- `PLATFORM-3` verifies macOS scoped file access, sandboxed recovery storage, app relocation behavior where supported, and signed/notarized results when credentials are authorized.
- Release notes list passed, failed, skipped, and not-run platforms/channels. Partial results are never described as all-platform green.

## Verification evidence

Each channel has a clean-environment test record with OS build, architecture, hardware class, candidate commit, artifact hash, installation command or steps, workflow results, update source, rollback result, and uninstall result. Attach sanitized logs and screenshots only when original and free of private data.

Run the repository's required formatting, lint, locked workspace tests, and locked release build for the candidate. Distribution evidence additionally requires the installed-artifact tests above.

## Exit gate

M4 passes only when all of the following are evidenced:

1. Every supported platform/channel has reviewed clean install, open/edit/save/reopen, update, rollback/recovery, and uninstall results.
2. Artifact provenance, SHA-256 verification, dependency inventory, and applicable signing/notarization results are recorded.
3. Interrupted and failed updates preserve user documents and leave a recoverable installation.
4. Confinement and scoped-access tests pass, and platform limitations are explicit.
5. No open P0 issue remains, and every required P1 distribution workflow is done. Any excluded channel requires a human-approved scope revision.
6. Required checks, independent review, and human approval for packaging, signing, and release changes are complete.
7. A human milestone review approves the release notes and supported-platform matrix without claiming unrun channels or external Store approval.
