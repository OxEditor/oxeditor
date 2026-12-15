# M1 document core and 1 GB vertical slice

- **Local ID:** ISSUE-2
- **Type:** epic
- **Area:** core, large-file, encoding, search, platform
- **Priority:** P0
- **Milestone:** M1
- **State:** in-progress
- **Compatibility:** planned
- **Automation:** human-review

## Problem

OxEditor needs a trustworthy large-file workflow: open, edit, save, undo, redo, find, and reopen exactly 1,000,000,000 bytes of valid UTF-8 within bounded memory and responsive latency budgets.

中文摘要：实现以数据安全为底线的10亿字节编辑闭环，并在Windows、Linux、macOS三平台复测。

## Scope

- Disk-backed chunked piece table, sparse line index, selections/anchors, transactions, undo/coalescing.
- Streaming/atomic file I/O, encoding/newline handling, recovery, progress/status.
- Baseline find/replace with bounded windows and cancellation.
- Deterministic fixtures, differential tests, benchmark harness, and desktop smoke coverage.

## Non-goals

- 16 TB parity or Reference Editor Large File Controller UI.
- Full CSV/compare/plugins/macros or store packaging.
- Whole-file `String` or in-memory rope as the primary model.
- Persisted undo without an approved storage design.

## Acceptance criteria

- [x] `M1-FIXTURE-001`: generate a valid UTF-8 fixture of exactly 1,000,000,000 bytes and record SHA-256/generation command.
- [ ] `M1-FIXTURE-002`: cover many lines, CRLF, non-ASCII, combining/ZWJ, CJK, empty file, and multi-megabyte single line. Small unit fixtures cover several cases; the 1 GB matrix is incomplete.
- [ ] `M1-CORE-1`: randomized differential edits and UTF-8/undo tests pass; grapheme movement, anchor mapping integration, and coalescing remain incomplete.
- [ ] `M1-VIEW-001`: headless first 64 KiB read is sub-millisecond; GUI first viewport and warm scrolling p95 remain unmeasured.
- [ ] `M1-MEM-001`: post-review process RSS growth was 524,288 bytes; document-owned heap is not separately instrumented.
- [ ] `M1-SEARCH-001`: first search results ≤200 ms on the 1 GB fixture; results/cancellation are correct.
- [ ] `M1-SAVE-001`: unchanged 1 GB atomic save/reopen SHA-256 matches; edited-content/BOM/newline roundtrip remains partial.
- [ ] `M1-FAILURE-001`: injected read failure leaves the original untouched on Linux; Windows replace/sharing cases remain open.
- [ ] `M1-RECOVERY-001`: interrupted work recovers without silently overwriting newer external changes.
- [ ] `M1-PLATFORM-1`: full gate repeated on Windows, Linux, and macOS with published hardware/cache conditions.

## Test evidence

See [the 2026-12-15 Linux headless benchmark](../../docs/benchmarks/2026-12-15-linux-1gb.md). The exact 1,000,000,000-byte fixture has SHA-256 `d82b85349f1d382f54108bb60142f5bff225b1fab2db503dd395f74536af5efc`. Post-review measurements: line index 735 ms, stream 4,509 ms, unchanged atomic save/reopen 2,809 ms with verified expected hash, process RSS growth 524,288 bytes. Headless tests cover randomized edits, UTF-8 boundaries, undo/redo, source reclamation, line/column indexing, newline styles, keymaps, stale-save rejection, Save As, symlink safety, and Linux save failure. This is not the full M1 gate.

## Sources and dependencies

- SRC-REF-05
- SRC-REF-06
- https://docs.rs/ropey/latest/ropey/
- https://github.com/zed-industries/gpui

Depends on M0 build foundation and [ADR 1](../../docs/architecture/adr/adr-1.md).

## Risks and rollback

- Piece-table/index complexity: use differential and soak tests.
- Cache/I/O latency: publish bounded-cache and background-I/O measurements.
- Windows replacement semantics: preserve original on every failure path.
- External edits/recovery conflicts: require explicit user resolution.
- Rollback must never delete or truncate user documents; keep temporary recovery artifacts per policy.

## Review remediation

- [x] Reject stale saves after external modification; refresh origin after save/Save As.
- [x] Reject symlink replacement and preserve link/target on failure.
- [x] Sync parent directory after replacement on Unix and report post-replace durability failures.
- [x] Reclaim unreferenced heap sources and coalesce adjacent pieces.
- [x] Bound line/column scanning for huge single lines.
- [x] Reject invalid UTF-8 incrementally on open.
- [x] Preserve redo history when redo preparation fails.
- [x] Propagate line-index read failures instead of returning a partial current index.
- [x] Enforce expected fixture SHA-256, RSS, bounded-read budget, and CI timeout.
- [x] Fix CRLF detection across the 64 KiB sample boundary.
- [x] Detect in-place external source mutation before reading stale bytes.

## Completion checklist

- [ ] All acceptance evidence reviewed across three platforms.
- [ ] Performance budgets calibrated and any threshold change human-approved.
- [ ] Known limitations documented.
- [ ] No claim of 16 TB parity or unrun platform results.
