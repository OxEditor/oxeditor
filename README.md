# OxEditor

OxEditor is a Windows-first, cross-platform text and data editor built with Rust 1.100.1 and GPUI. Its goal is clean-room behavioral compatibility with documented Reference Editor workflows, not copying proprietary implementation, assets, or wording.

**Current status (2026-12-15): M0 in progress.** The repository has a buildable GPUI shell, a disk-backed document core, command/keymap support, configuration validation, CI definitions, and 56 passing workspace tests. A deterministic 1 GB UTF-8 fixture was indexed and atomically saved/reopened with matching expected SHA-256. Full M1 GUI/search/cross-platform acceptance is not complete.

中文摘要：已建立可构建的 Rust/GPUI 基础与磁盘文档核心；1 GB 无界面基准通过首轮测量。尚未完成 GUI 编辑闭环、搜索、三平台验收或 M0/M1 最终门禁。

## Principles

- Windows desktop behavior and MSIX delivery come first; Linux and macOS remain first-class build targets. UI conventions follow the host: Fluent/WinUI on Windows, Apple HIG on macOS, and GNOME/Adwaita or KDE/Kirigami on Linux.
- The first large-file gate is **exactly 1,000,000,000 bytes of valid UTF-8**, with latency and memory budgets.
- A disk-backed, chunked piece table is the primary document model; the UI must not require a whole-file `String`.
- Capabilities are issue-driven, sourced, tested, and recorded in [the compatibility matrix](docs/compatibility/matrix.csv).
- Plugins will use an original, versioned, process-isolated Rust SDK, not Reference Editor DLL compatibility.
- AI may propose code, tests, and original documentation. Auto-merge is restricted to independently reviewed, low-risk changes; sensitive work requires human approval.
- The public remote `OxEditor/oxeditor` is connected. Bootstrap commits and push proceed only in the authorized issue-driven batches.

## Compatibility baseline

The baseline is official stable documentation available on **2026-12-15**. The site references an unconfirmed reference release, but an exact current release was not confirmed. A detailed published benchmark identifies an older professional build. Do not describe an unconfirmed reference release as the verified version or generalize benchmark results to every edition.

Vendor claims are test hypotheses, not OxEditor guarantees. The matrix marks capabilities `planned` until implementation and acceptance evidence exist.

## Repository map

| Path | Purpose |
| --- | --- |
| `crates/ox-core` | Disk-backed piece table, sparse line index, selections, undo/redo |
| `crates/ox-fs` | Random-access file source and atomic streaming save |
| `crates/ox-command` | Command registry, keymap parsing/resolution, Windows defaults |
| `crates/ox-config` | Validated editor settings |
| `apps/oxeditor` | GPUI desktop shell |
| `xtask` | Deterministic fixtures and headless benchmarks |
| `docs/research/` | Sourced Reference Editor feature and UI findings |
| `docs/compatibility/` | Capability IDs and acceptance mapping |
| `docs/architecture/` | Intended architecture, ADRs, and host UI guidelines |
| `docs/benchmarks/` | Measured results and limitations |
| `docs/governance/` | Issues, labels, and automation policy |
| `help/en/` | Original help prose using Reference Editor-aligned routes |
| `issues/` | Local issue records until a remote is explicitly authorized |

## Build and verification

```sh
cargo +1.100.1 fmt --all -- --check
cargo +1.100.1 clippy -p ox-core -p ox-fs -p ox-command -p ox-config -p xtask --all-targets -- -D warnings
cargo +1.100.1 test --locked -p ox-core -p ox-fs -p ox-command -p ox-config -p xtask
cargo +1.100.1 build -p oxeditor
```

Run the desktop shell with `cargo +1.100.1 run -p oxeditor`. The current shell verifies GPUI startup/rendering infrastructure; it is not yet the full editor UI.

Generate and benchmark the 1 GB fixture:

```sh
cargo +1.100.1 build --release -p xtask
./target/release/xtask fixture fixtures/generated/1gb.txt --bytes 1000000000
./target/release/xtask benchmark fixtures/generated/1gb.txt
```

See [the first benchmark report](docs/benchmarks/2026-12-15-linux-1gb.md). The post-review run records a 735 ms line-index build, 524,288 bytes process RSS growth, verified expected SHA-256, and an exact 1 GB save/reopen hash on the development host. These are headless measurements, not a completed M1 gate.

## Delivery outline

| Milestone | Gate |
| --- | --- |
| M0 | Buildable foundation, pinned toolchain, CI definitions, evidence baseline |
| M1 | Open/edit/save/undo/reopen a deterministic 1 GB UTF-8 fixture within calibrated budgets |
| M2 | CSV, advanced search, comparison, bookmarks, syntax, customization, macros/snippets |
| M3 | Isolated plugin SDK and host hardening |
| M4 | Windows portable/MSIX, Linux, and macOS distribution |
| M5 | Compatibility certification and human-approved 1.0 release |

See [M0](docs/milestones/M0-foundation.md) and [M1](docs/milestones/M1-large-file.md) for measurable criteria.

## Documentation and research

- [Product vision](docs/product/vision.md)
- [Reference Editor feature findings](docs/research/reference-features.md)
- [Reference Editor UI findings](docs/research/reference-ui.md)
- [Source register](docs/research/sources.md)
- [Host-native UI guidelines](docs/architecture/ui-platform-guidelines.md)
- [Issue-driven workflow](docs/governance/issue-driven.md)
- [Automation policy](docs/governance/automation.md)

Help routes mirror official organization for discoverability, but all OxEditor prose is original. Do not import screenshots, icons, SDK headers, binaries, or copied help text.

## Repository operations

The public remote is <https://github.com/OxEditor/oxeditor>. GitHub Issues are authoritative; local records are archived imports and `docs/github-issue-map.md` preserves stable ID mappings. GitHub SHA-256 creation, push, and a fresh clone were verified on 2026-12-15. Hosted pull-request CI currently checks out the proposed head because the default PR merge ref was unavailable; see [the SHA-256 CI limitation](docs/operations/github-actions-sha256.md). Commit identity is `janssenkm` with the verified GitHub noreply address. Store credentials, signing, notarization, and store approval remain separate external gates.
