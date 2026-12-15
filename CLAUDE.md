# OxEditor agent instructions

These instructions apply to all work in this repository. Read the relevant issue, compatibility row, and ADR before changing behavior.

## Scope and truthfulness

- Current status: M0 is in progress with a buildable Rust/GPUI workspace and headless core. Do not imply full M0/M1 completion; use issue evidence for exact status.
- Keep unsupported behavior and unrun checks explicitly unverified. Never invent output, version numbers, approvals, or completion.
- Compatibility baseline: official stable documentation retrieved **2026-12-15**. an unconfirmed reference release is referenced by the site but the exact current release is unconfirmed; the detailed benchmark is an older professional build.
- Add or update original docs and acceptance tests with every behavior change.
- Document identifiers never use zero padding: `ISSUE-1`, `adr-1`, `CORE-1`, `UI-PLATFORM-1`.

## Clean-room boundary

- Do not copy or redistribute proprietary code, binaries, icons, screenshots, plugin modules, help prose, or SDK headers.
- Cite official URLs and paraphrase observed/documented behavior. Help paths may align with official structure; prose must be original.
- Do not claim Reference Editor plugin binary compatibility.

## Engineering constraints

- Use Rust 1.100.1 through `cargo +1.100.1`; the workspace toolchain is pinned in `rust-toolchain.toml`.
- Keep `ox-core` and other UI-independent logic free of unsafe code. Confine any unsafe to narrow, reviewed platform adapters.
- Use the disk-backed piece table architecture in `docs/architecture/adr/adr-1.md`.
- Keep file I/O, indexing, and large transformations off the UI thread.
- Materialize bounded viewport, clipboard, and search windows only.
- Preserve the original file on save failure or cancellation.
- GPUI is pinned to verified crates.io release 0.3.0 with a committed lockfile; review upgrades as potentially breaking.
- Shared command IDs drive menus, toolbars, palette, keymaps, macros, and automation.
- Follow host UI conventions: Windows Fluent/WinUI, macOS Apple HIG, GNOME/Adwaita, and KDE/Kirigami. See `docs/architecture/ui-platform-guidelines.md` and [ISSUE-4](https://github.com/OxEditor/oxeditor/issues/4).

## Required verification

Before reporting a code task complete, run and report applicable results:

```text
cargo +1.100.1 fmt --all -- --check
cargo +1.100.1 clippy --workspace --all-targets --all-features -- -D warnings
cargo +1.100.1 test --locked --workspace
cargo +1.100.1 build --release --locked --workspace
```

For document changes, include UTF-8 boundary, newline, selection/anchor, undo, cancellation, and atomic-save failure tests. For large-file changes, use the deterministic M1 fixtures and record latency/RSS conditions. Report unavailable GUI/platform tests as skipped, not passed.

## Issues and changes

- Every behavior change links an issue and has acceptance evidence.
- Preserve capability IDs in `docs/compatibility/matrix.csv`; do not silently change an ID's meaning.
- Use the states and labels in `docs/governance/`.
- PRs describe risk, tests, docs, compatibility impact, rollback, and sensitive areas.

## Git, secrets, and automation

- The public remote `OxEditor/oxeditor` is connected. Do not push or commit unless the user explicitly authorizes the current batch.
- Never expose tokens, private email, credentials, or signing material. Use the configured GitHub noreply identity for authorized commits.
- GitHub SHA-256 repository creation was verified; a real push/clone round trip remains a bootstrap gate.
- An authoring agent cannot approve its own PR. Automated findings need human or independent verification.
- Auto-merge requires low risk, required checks/reviews, audit evidence, and a separate policy decision. Plugins, file I/O, security, packaging, public APIs, benchmark regressions, and releases require human approval.
- Automation must not change its own protections. Pin third-party Actions to full commit SHAs and use least-privilege tokens.

中文摘要：保持净室实现与原创文档；未运行不得声称通过；提交和推送必须获得当前批次授权；AI 不得自我批准或绕过人工审核。
