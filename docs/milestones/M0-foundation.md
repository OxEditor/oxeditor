# M0 — Foundation & Governance

## Purpose

M0 establishes a buildable, governed foundation and a sourced compatibility baseline. This file defines the gate; it is **not** a completion report.

Current batch status (2026-12-15): **in progress**. Local SHA-256 Git, Rust workspace, headless core, GPUI shell, CI definitions, research, governance, and help examples exist. Headless tests and Linux GPUI build/startup probe pass. Full GUI editing, hosted CI, Windows/macOS builds, clean-clone verification, and final gate review remain open.

中文摘要：M0目标包含可构建基础与证据基线；本次仅完成文档部分，不得据此宣称M0通过。

## Scope

- Public GitHub repository `OxEditor/oxeditor` with ignore/attribute policy and verified SHA-256 creation.
- Rust 1.100.1 toolchain pin and workspace scaffolding.
- Linux/Windows/macOS CI definitions; hosted runs activate after the authorized bootstrap push.
- Minimal GPUI desktop application buildable locally on Linux after system dependencies.
- Original product/research/architecture/governance/help documentation.
- Sourced Reference Editor capability, menu, toolbar, shortcut, plugin, and help matrix.
- Issue records and forms with acceptance/evidence fields.

## Work items and evidence

| Item | Required evidence |
| --- | --- |
| Repository | Public `OxEditor/oxeditor`; ignore/attribute policy; SHA-256 creation verified; no secrets |
| Toolchain | `rust-toolchain.toml` pins 1.100.1; commands use `cargo +1.100.1` |
| Workspace | Minimal Linux build with recorded dependency setup |
| CI definitions | Linux/Windows/macOS jobs defined; hosted enforcement pending bootstrap push |
| Research | Sources dated 2026-12-15; version/edition uncertainty preserved |
| Compatibility matrix | Stable capability IDs, URLs, edition, `planned` status, acceptance tests, milestones |
| Docs/help | Original prose; official-style routes; link checks |
| Issues/templates | M0/M1/research records, bug/feature forms, PR template |
| Desktop smoke | Launch/open/edit/save/undo/reopen where display/runner exists; otherwise skipped |

## Verification gate

Run the full local gate with:

```sh
cargo +1.100.1 fmt --all -- --check
cargo +1.100.1 clippy --workspace --all-targets --all-features -- -D warnings
cargo +1.100.1 test --locked --workspace
cargo +1.100.1 build --release --locked --workspace
```

All four commands passed on Linux on 2026-12-15. Hosted CI and other operating systems remain unverified.

Gate conditions:

- A clean authorized checkout can bootstrap and pass the commands above.
- CI definitions cover Linux, Windows, and macOS; unavailable hosted runs are not reported as passed.
- GUI smoke tests report actual pass/skip status.
- No generated secrets or private email are present.
- Known limitations are documented.
- Documentation links and matrix structure validate. Recursive Markdown validation retains the `.git`, `target`, and `node_modules` exclusions and prunes only the repository-level `.claude/worktrees/` path within `.claude`; Markdown under `.claude/commands/` and `.claude/skills/` remains in scope for [ISSUE-1](https://github.com/OxEditor/oxeditor/issues/1).
- No push or commit occurs outside an explicitly authorized batch.

## Dependencies and risks

- GPUI is pre-1.0; pin an exact verified release/commit and lock dependencies.
- Linux GUI dependencies may require host setup; record instructions rather than hiding failures.
- GitHub SHA-256 creation is verified; push/clone interoperability remains a bootstrap gate.
- Exact current Reference Editor version and complete default menu tree remain uncertain.
- Clean clone/bootstrap remains pending until the authorized batch history is committed and pushed.

## Exit decision

M0 passes only when all gate evidence is reviewed. Documentation creation alone does not satisfy build, CI, repository, or GUI criteria. Sensitive automation and packaging work still requires human approval.
