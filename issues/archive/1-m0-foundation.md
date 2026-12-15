# M0 foundation and evidence baseline

- **Local ID:** ISSUE-1
- **Type:** epic
- **Area:** core, platform, automation
- **Priority:** P0
- **Milestone:** M0
- **State:** in-progress
- **Compatibility:** planned
- **Automation:** human-review

## Problem

OxEditor has an approved product and governance plan but no buildable implementation. M0 must establish the repository, toolchain, minimal desktop build, CI definitions, and sourced compatibility evidence without overstating what exists.

中文摘要：建立可构建、可验证、可治理的M0基础；当前文档批次不等于M0完成。

## Scope

- Local Git setup, ignore/attribute policy, Rust 1.100.1 pin, workspace and minimal GPUI app.
- Linux/Windows/macOS CI definitions; hosted execution only after remote authorization.
- Original architecture, governance, research, compatibility matrix, issue templates, and help examples.
- Linux desktop smoke path with honest display/runner skip reporting.

## Non-goals

- Creating a remote, pushing, committing, or exposing credentials.
- Completing M1 document behavior or claiming the full M1 benchmark gate.
- Claiming hosted GitHub SHA-256 support before verification.
- Claiming exact Reference Editor version parity.

## Acceptance criteria

- [x] `M0-REPO-001`: local SHA-256 repository policy is present; no remote; no commit made.
- [x] `M0-TOOLCHAIN-001`: Rust 1.100.1 is pinned and verification uses `cargo +1.100.1`.
- [x] `M0-BUILD-001`: minimal GPUI app builds and remains running during a 10-second Linux startup probe.
- [x] `M0-CI-001`: Linux/Windows/macOS workflow definitions exist; hosted runs are not reported as passed.
- [x] `M0-DOCS-001`: research cites official URLs with 2026-12-15 baseline and preserves version/edition uncertainty.
- [x] `M0-MATRIX-001`: matrix rows have capability ID, URL, edition, `planned` status, acceptance test, and milestone.
- [x] `M0-HELP-1`: original help examples use official-aligned routes and passed the documentation agent's link check.
- [x] `M0-GOV-001`: issue/label/automation policy and templates exist; AI self-approval is forbidden.
- [ ] `M0-SMOKE-001`: full GUI launch/open/edit/save/undo/reopen remains pending; shell startup only is verified.
- [ ] `M0-GATE-001`: fmt, full-workspace Clippy, tests, and release build pass; clean-clone verification remains pending because no commit is authorized.

## Test evidence

- `git rev-parse --show-object-format` → `sha256`; branch `main`; no remote.
- `cargo +1.100.1 fmt --all -- --check` → passed.
- Full-workspace Clippy with `-D warnings` → passed.
- `cargo +1.100.1 test --locked --workspace` → 53 passed, 0 failed.
- `cargo +1.100.1 build --release --locked --workspace` → passed.
- `cargo +1.100.1 check -p oxeditor` and GPUI Clippy → passed.
- Linux startup probes → debug and release executables remained alive for 10 seconds and were stopped intentionally. Screenshot capture failed under the available Wayland/X11 capture tools, so no visual claim is made.
- Hosted CI, Windows/macOS builds, full GUI editing, and clean-clone verification are not claimed.

## Sources and dependencies

- https://github.com/zed-industries/gpui
- SRC-REF-09
- SRC-REF-10
- SRC-REF-13
- SRC-REF-02

Depends on authorized build/repository scaffolding and available GPUI/Linux dependencies.

## Risks and rollback

- GPUI is pre-1.0: pin a verified release/commit and lockfile.
- GUI environments may be unavailable: report skipped.
- SHA-256 hosting and `gh` interoperability are unverified: do not create a remote.
- Rollback removes/reverts only authorized scaffold changes; no user data or secrets are touched.

## Completion checklist

- [ ] All acceptance evidence reviewed.
- [ ] Known limitations published.
- [ ] Human approval for automation/platform changes.
- [ ] No fabricated completion or benchmark claims.
