# Contributor and agent guide

OxEditor is a clean-room, issue-driven Rust/GPUI editor under active implementation. This file is the shared entry point; `CLAUDE.md` adds agent-specific reporting rules.

## Start here

1. Read `README.md` and the relevant milestone.
2. Read the linked issue and its compatibility capability IDs.
3. Read `docs/architecture/overview.md` and applicable ADRs.
4. Check `docs/governance/labels.md` before changing workflow metadata.
5. Confirm scope with the user before build scaffolding, source changes, commits, remotes, or releases.

## Non-negotiable boundaries

- Windows-first, cross-platform; M1 accepts exactly 1,000,000,000 valid UTF-8 bytes.
- Official stable documentation baseline is dated **2026-12-15**, with exact current Reference Editor version uncertainty. Keep claims sourced and edition-specific.
- Clean-room means original implementation and prose. No proprietary code, assets, binaries, plugin modules, help text, screenshots, or headers.
- The public remote `OxEditor/oxeditor` is connected. Do not push or commit unless the user explicitly authorizes the current batch.
- Keep secrets out of files and output. Use the configured GitHub noreply identity for authorized commits.
- Document identifiers never use zero padding: `ISSUE-1`, `adr-1`, `CORE-1`, `UI-PLATFORM-1`.
- Do not claim a successful GitHub SHA-256 push/clone round trip until the bootstrap verification passes.

## Architecture expectations

- `ox-core`: chunked disk-backed piece table, sparse line index, selections, transactions, undo.
- `ox-fs`: streaming, atomic replacement, file watching, encoding hooks.
- `ox-ui`/`ox-app`: GPUI views, command dispatch, keymaps, sessions.
- `ox-search`, `ox-csv`, `ox-syntax`: focused UI-independent services where practical.
- `ox-plugin-host`: versioned manifests, capabilities, isolated processes, timeouts.
- `ox-cli`, `ox-test-kit`, `apps/oxeditor`: automation, shared fixtures, desktop entry point.
- Core crates forbid unsafe code; platform adapters require explicit review.
- UI-independent work uses `u64` UTF-8 byte offsets, stable anchors, and revision-checked edits.

- Follow host UI conventions: Windows Fluent/WinUI, macOS Apple HIG, GNOME/Adwaita, and KDE/Kirigami. Read `docs/architecture/ui-platform-guidelines.md` before UI work.

The initial `ox-core`, `ox-fs`, `ox-command`, `ox-config`, `xtask`, and `apps/oxeditor` crates are implemented; the remaining layout is planned.

## Quality and evidence

- Use Rust 1.100.1 and `cargo +1.100.1`.
- Add deterministic tests with each behavior change; test failure and cancellation paths.
- Use bounded memory and background I/O. Never load an entire large file for display.
- Record fixture, hardware, cache conditions, and measurements for performance claims.
- Keep GUI tests honest: unavailable display/runner means skipped.
- Update original help, compatibility status, and issue evidence together.

## Automation

Use `docs/governance/automation.md` as policy. AI authors cannot approve their own work. Auto-merge is limited to independently reviewed low-risk PRs with required checks and audit records. Plugins, file I/O, security, packaging, public APIs, benchmark regressions, and releases always need human approval.

中文摘要：以 Issue 和验收证据驱动开发；架构与性能预算优先；保持本地仓库与干净 room 边界；自动化只能辅助，不能自我批准或代替人工发布。
