# M5 — Compatibility Certification & 1.0

## Purpose

M5 is the internal certification gate for a release candidate: it consolidates M1 through M4 evidence, resolves release blockers, audits trust and clean-room boundaries, and records explicit human approval. It is not vendor endorsement or an unverified compatibility claim. Current status: **planned**.

中文摘要：M5汇总M1至M4证据，清零发布阻塞项并完成人工候选版审批；认证是内部验收，不代表厂商背书或未经验证的兼容承诺。

## Entry conditions and authority

- M1 large-file, M2 professional workflow, M3 plugin isolation, and M4 distribution gates have reviewed evidence for the release-candidate scope.
- The release candidate is an authorized commit with pinned dependencies and platform-specific passing checks.
- GitHub Issues are authoritative for blockers, deviations, evidence, and the release decision.
- Security, packaging, public API, benchmark-threshold, and release changes require human approval; automation cannot approve its own work or change its protections.

## Certification scope

- End-to-end document safety and large-file performance on Windows, Linux, and macOS.
- Professional workflows, accessibility basics, and documented platform deviations.
- Plugin containment, capability denial, SDK compatibility, and recovery.
- Installation, integrity, update, rollback, confinement, and removal for supported channels.
- Supply-chain inventory, licensing, secrets hygiene, and clean-room compliance.
- Original help, release notes, known limitations, support, and incident/recovery instructions.

## Measurable acceptance gates

### Consolidated behavior and performance

- Re-run the complete M1 gate, including the exactly 1,000,000,000-byte valid UTF-8 fixture, first viewport ≤3 seconds, warm scrolling p95 ≤100 ms, document-owned heap <128 MiB, and RSS growth <256 MiB under the documented reference conditions.
- Re-run the representative M2 workflow suite and M3 malicious/crash/timeout suite against the release candidate on all three platforms.
- Verify failure, cancellation, external-change, and atomic-save paths preserve original documents and accepted edits.
- Any performance threshold change has prior human approval, a linked issue, revised fixture conditions, and a documented compatibility impact. Never substitute vendor results for OxEditor measurements.

### Security, privacy, and supply chain

- Zero open P0 issues remain in the release-candidate milestone.
- No known unremediated critical or high-severity vulnerability is present in shipped components. Any lower-severity accepted risk has an owner, rationale, mitigation, and human approval recorded on an issue.
- Plugin capability denial and isolation tests pass; no unresolved privilege-escalation, sandbox escape, or host-document corruption finding remains.
- Secrets and privacy scan finds no credentials, tokens, signing material, private email, or private user data in source, artifacts, logs, or release notes.
- The software bill of materials, dependency/license inventory, pinned toolchain, and artifact checksums match the shipped candidate.
- Security advisories, disclosure status, and recovery contacts are handled through authorized private channels without exposing sensitive details publicly.

### Distribution and recovery

- Every supported channel passes the M4 installed-artifact clean install, open/edit/save/reopen, update, failed-update recovery, and uninstall tests for the exact release candidate.
- Verify artifact SHA-256 checksums and applicable signatures/notarization. Exclude failed, skipped, or not-run platforms from supported claims.
- Exercise at least one documented recovery procedure per supported platform and record that user documents remain intact.
- Release notes enumerate supported platforms/channels, passed/failed/skipped/not-run evidence, known limitations, upgrade steps, and rollback constraints.

### Documentation, accessibility, and clean-room audit

- Original help routes and links validate; commands, shortcuts, settings, and recovery instructions match the candidate.
- Keyboard-only core workflows, visible focus, high contrast, DPI scaling, and platform screen-reader smoke evidence are recorded. Unavailable assistive-technology checks are disclosed, not counted as passes.
- Compatibility matrix rows have stable IDs, sanitized source references, retrieval dates, edition/version uncertainty, acceptance evidence, and explicit deviations. Verified claims have reviewed passing evidence.
- Clean-room review confirms no proprietary code, binaries, icons, screenshots, headers, plugin modules, help prose, or unlicensed assets are redistributed.
- No claim asserts vendor endorsement, binary compatibility, unconfirmed edition parity, 16 TB parity, Store approval, or unverified GitHub SHA-256/`gh` support.

### Release decision and operations

- Zero open P1 release-blocking issues remain. P2/P3 follow-ups are linked to the next appropriate primary milestone and disclosed when user-visible.
- Required checks and independent reviews pass for the candidate commit; no author or authoring agent self-approval is counted.
- A human release owner records approval or rejection on the release-candidate issue, including candidate commit, evidence links, accepted risks, and supported-platform scope.
- Rollback/recovery ownership and incident triage are documented. Automation failures block release until diagnosed; no protection or permission is weakened to obtain a green result.
- Publication, Store submission, signing, and announcement occur only under separate explicit authorization.

## Exit gate and certification record

M5 passes only when every gate above has reviewed evidence and a human release owner approves the candidate. The certification record links the candidate commit, artifact hashes, test matrix, benchmark conditions, security review, distribution results, compatibility deviations, open follow-ups, and approval identity/date.

A failed or skipped required check, unavailable required platform, unresolved P0/P1 blocker, or missing human approval prevents certification. Documentation creation alone cannot certify a release.
