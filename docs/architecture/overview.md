# Architecture overview

## Status

This document describes the target architecture and the currently implemented foundation. M0 is in progress; exact build/test status belongs to ISSUE-1 and benchmark evidence belongs to ISSUE-2.

中文摘要：这是目标架构而非完成报告；核心与UI解耦，大文件以磁盘分块piece table为基础，所有I/O可取消且保存原子化。

## System shape

```text
apps/oxeditor ──> ox-app ──> ox-ui (GPUI)
                     │
                     ├──> ox-command (shared command registry)
                     ├──> ox-search / ox-csv / ox-syntax
                     ├──> ox-plugin-host ──> isolated plugin processes
                     └──> ox-core / ox-fs
```

`ox-core` owns document semantics; `ox-fs` owns streaming and atomic file operations. UI, plugins, and automation consume host services rather than bypassing document invariants. `ox-cli` provides headless checks; `ox-test-kit` supplies deterministic fixtures and acceptance helpers.

The initial workspace contains `ox-core`, `ox-fs`, `ox-command`, `ox-config`, `xtask`, and the GPUI `oxeditor` shell. The remaining crates below are planned.

## Document model

- A chunked piece table references immutable file-backed and heap sources.
- Initial tuning targets: 8–16 MiB read cache and 64–256 KiB chunks; calibrate with measurements.
- Positions are `u64` UTF-8 byte offsets. Line/column conversion is explicit.
- Pieces split only at code-point boundaries; selections move by grapheme cluster.
- Stable anchors and revision-checked edits preserve selections and reject stale mutations.
- A sparse line index builds incrementally with checkpoints every 64 KiB or 256 lines.
- Multi-megabyte single lines never require whole-line allocation.
- Only bounded viewport, clipboard, and search windows are materialized.

See [ADR 1](adr/adr-1.md).

## Transactions, I/O, and recovery

Edits are transactions with validation, undo/coalescing, and revision checks. File I/O, indexing, search, and large transformations run off the UI thread. Long operations report progress and honor cancellation.

Saves stream to a sibling temporary file, sync it, then atomically replace the destination. Failure or cancellation leaves the original untouched. Windows sharing/replacement semantics require dedicated tests. Autosave/recovery is first-class; persisted undo remains a separate storage decision.

## Command and UI layers

A shared command registry drives menus, toolbars, palette, keybindings, macros, and automation. Each command declares ID, label metadata, enabled context, default bindings, and availability. Context-sensitive commands such as CSV cell operations use deterministic precedence and conflict reporting.

GPUI components are views over core state, not document owners. Layouts persist window/bar positions. UI-independent core crates forbid unsafe code; any unsafe is confined to narrow, reviewed platform adapters.

GPUI is pinned to crates.io release 0.3.0 with a committed lockfile. It is pre-1.0; review upgrades as potentially breaking and keep platform-specific behavior behind adapters.

### Host-native UI conventions

The command model and editor semantics are shared, but presentation follows the host operating system. Windows uses Fluent/WinUI conventions, macOS uses Apple HIG, and Linux supports GNOME/Adwaita and KDE/Kirigami conventions. Platform adapters own window decorations, menu placement, dialogs, theme tokens, modifier/clipboard behavior, IME, and accessibility integration. See [the platform UI guidelines](ui-platform-guidelines.md) and [ISSUE-4](https://github.com/OxEditor/oxeditor/issues/4).

## Plugins and macros

Plugins run outside the host process behind a versioned protocol. Manifests declare capabilities; the host validates transactions, enforces timeouts, and contains crashes. This is not Reference Editor DLL compatibility. Record/replay macros and richer host APIs are separate deliverables.

See [ADR 2](adr/adr-2.md).

## Compatibility and testing

The [compatibility matrix](../compatibility/matrix.csv) is the capability index. Tests use stable capability IDs and deterministic fixtures. Core validation includes randomized differential edits against a small `String` reference, UTF-8 boundaries, combining/ZWJ, CJK width, LF/CRLF, empty files, and huge single lines.

M1 adds the exact 1 GB UTF-8 gate, latency/RSS measurement, cancellation, atomic-save failures, and Windows/Linux/macOS repetition. Benchmark reports must identify fixture, hardware, cache state, and exclusions; OS cache and GPU are excluded from the RSS-growth budget.

GUI tests report skipped or partial when the required interaction is not exercised. CI definitions exist, but hosted enforcement awaits an authorized remote.

## Platform boundaries

Windows/MSIX is prioritized. Linux targets AppImage and strict Snap; macOS targets sandboxed, signed/notarized distribution. Confinement and scoped file access affect dialogs, recovery, and external tools. Store credentials, approvals, signing, and notarization are external gates.

## Security and automation boundaries

Least-privilege tokens, pinned Actions, required reviews/checks, and audit records govern automation. Authoring agents cannot approve their own PRs. Sensitive areas require human approval. The public remote is connected; commits and pushes require current-batch authorization.

Sources: https://github.com/zed-industries/gpui and https://docs.rs/ropey/latest/ropey/.
