# Automation and AI policy

## Status and authority

This document defines policy and records the hosted setup. The public remote, ruleset, GitHub App installation, and workflow files are active; individual hosted check results must be recorded from their runs. No model credential is stored in GitHub.

AI may implement code, tests, and original documentation, but it is an author/proposer, not an approval authority.

中文摘要：远程仓库、规则集、App安装与工作流已启用；每次检查结果仍须以实际运行证据为准。AI不能自我批准，敏感变更必须由人审核。

## Intended automation

- GitHub Actions for formatting, lint, tests, builds, security/dependency checks, docs validation, benchmark reporting, and compatibility-matrix validation.
- Intake from `ready` issues; automated links, labels, milestones, and PR evidence summaries.
- Independent automated review of correctness, tests, docs, compatibility, and security.
- A separate policy evaluation before any merge decision.

Hosted execution and branch protection are active. The organization GitHub App is installed only on `OxEditor/oxeditor`; its numeric App ID is `6229176`. Auto-merge mints a repository-scoped, short-lived token through `actions/create-github-app-token`, requesting only Contents write, Administration read, Checks read, Issues write, and Pull requests write. The token is revoked after the job. `AUTOMATION_APP_ID` and `AUTOMATION_APP_PRIVATE_KEY` are Actions Secrets; no model credential is stored in GitHub.

## Platform validation and build participation

Platform work is isolated so one OS does not stall unrelated progress:

1. **Shared headless core:** Windows, Linux, and macOS compile/test jobs run independently. A shared-core failure blocks integration because it can affect every platform.
2. **GUI and platform adapters:** each OS has independent build and acceptance jobs. A Windows-only or macOS-only failure blocks that platform, not Linux development.
3. **Packaging:** a platform package is produced only from a commit that passed that platform's required build and tests. Untested or failed platforms are excluded from packaging and release manifests.
4. **Aggregate reporting:** a partial platform pass is reported as `partial`, never as all-platform green. Release notes list passed, failed, skipped, and not-run platforms explicitly.
5. **Cross-platform claims:** no platform may be claimed supported until its own GUI, accessibility, install/update, and packaging evidence passes.

中文摘要：共享核心故障阻塞合并；单平台 GUI 故障只阻塞该平台。打包只纳入本平台已通过测试的产物，汇总状态不得把部分通过伪装成全平台通过。

## Pull request trust rules

- An authoring agent cannot approve its own PR.
- Automated review findings are advisory until independently verified.
- Required checks, reviews, CODEOWNERS, and audit records cannot be waived by an agent.
- Pin third-party Actions to full commit SHAs.
- Default `GITHUB_TOKEN` to read-only; grant permissions per job.
- PRs created with the default token do not trigger other workflows. Later merge automation must use an approved GitHub App token or a metadata-only trusted workflow that never checks out untrusted code.
- Automation cannot alter its own protections, bypass approvals, or expand its permissions.

## Auto-merge eligibility

Auto-merge is allowed only when **all** conditions hold:

1. The PR is low risk and linked to a `ready` issue with clear acceptance criteria.
2. Required checks and independent reviews pass; the author did not self-approve.
3. Scope is limited to low-risk docs, tests, or implementation with no sensitive-area trigger.
4. No unexplained generated files, dependency surprises, or lockfile changes.
5. Compatibility and test evidence are present; benchmark claims are reproducible.
6. Rollback/recovery is documented where relevant.
7. A separate policy evaluator records the decision and audit trail.

The label `automation: candidate` indicates eligibility for evaluation, never automatic approval.

## Mandatory human approval

Human approval is required for:

- Plugins, plugin protocol/public APIs, or sandbox changes.
- File I/O, atomic save, recovery, or document-integrity behavior.
- Security, privacy, credentials, permissions, or trust boundaries.
- Packaging, signing, notarization, store submission, or release changes.
- Public APIs and breaking compatibility changes.
- Benchmark regressions or changes to acceptance thresholds.
- Dependency/toolchain changes with supply-chain impact.
- Any exception to policy or ambiguous risk classification.

## Secrets and repository operations

- Never commit or expose `.env`, credentials, tokens, private email, or signing material.
- Use the configured GitHub noreply identity for authorized commits.
- Push only within an explicitly authorized batch.
- GitHub SHA-256 creation, push, and fresh clone were verified on 2026-12-15. Hosted PR CI checks out the proposed head because the default PR merge ref was unavailable; see [the SHA-256 CI limitation](../operations/github-actions-sha256.md). Merge-queue support remains unverified and disabled.
- Use least-privilege, short-lived credentials where supported.

## Reporting

Automation reports must distinguish `passed`, `failed`, `skipped`, and `not run`. GUI tests without a display/runner are skipped. Performance reports include fixture identity/hash, hardware, cache state, command, and exclusions. Never fabricate completion, approvals, version parity, or benchmark results.

## Failure handling

On policy or check failure, block merge and preserve diagnostics without secrets. Rollback must not destroy user data. A human investigates changes to protections, unexpected token permissions, untrusted-code execution, or repeated reviewer failures.
