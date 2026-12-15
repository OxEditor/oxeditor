# ADR 1: Disk-backed piece table

- **Status:** accepted for planned M1 architecture; implementation pending
- **Date:** 2026-12-15
- **Scope:** primary document model and large-file acceptance

## Context

OxEditor must open, edit, save, and search a deterministic **1,000,000,000-byte valid UTF-8** file with bounded document-owned memory and responsive viewport behavior. A whole-file `String` or ordinary in-memory rope does not satisfy the out-of-core requirement. `ropey` is therefore not required for M1.

Official Reference Editor large-file claims extend to 16 TB and beyond with a Professional controller. Those claims motivate research, not M1 scope or guarantees.

Sources:

- SRC-REF-05
- SRC-REF-06
- https://docs.rs/ropey/latest/ropey/

## Decision

Use a **chunked piece table over immutable file-backed and heap sources** as the primary document model.

- Start with 64–256 KiB chunks and an 8–16 MiB bounded read cache, then calibrate.
- Keep heap chunks immutable and shared; represent the document as ordered source spans.
- Store positions as `u64` UTF-8 byte offsets; split pieces only at code-point boundaries.
- Move selections by grapheme cluster using stable anchors and revision-checked edits.
- Maintain a sparse line index with checkpoints every 64 KiB or 256 lines; build incrementally with bounded scans and progress.
- Materialize only bounded viewport, clipboard, and search windows.
- Run I/O and indexing off the UI thread; support cancellation.
- Stream saves to a sibling temporary file, sync, then atomically replace.

UI-independent core crates forbid unsafe code. File mapping or platform-specific operations, if needed, belong in narrow reviewed adapters. `ox-fs` denies unsafe by default and allows it only in its Windows platform module, which queries volume serial number and file index from an already-open handle; path metadata and document logic remain outside that adapter.

## Consequences

### Benefits

- Memory use is bounded by working windows rather than file size.
- Large single lines and sparse navigation are feasible.
- Immutable sources simplify snapshots, undo, and failure safety.
- The model can serve UI, search, CLI, and compatibility tests consistently.

### Costs and risks

- Piece bookkeeping, index maintenance, and cache policy add complexity.
- External file changes and Windows sharing semantics need explicit handling.
- Random access can cause I/O latency; progress and cancellation are essential.
- Undo/recovery storage needs careful bounds and lifecycle rules.

## Acceptance and validation

- Differential randomized edits against a small `String` reference model.
- UTF-8 boundary, combining/ZWJ, CJK width, LF/CRLF, empty-file, and huge-single-line cases.
- Selection/anchor mapping, undo grouping, revision conflicts, and keymap context tests.
- Save-failure/cancellation tests proving the original remains unchanged.
- File-identity tests on each OS, including Windows open-handle volume/file-index identity and replacement detection.
- M1 fixture exactly 1,000,000,000 valid UTF-8 bytes; first viewport ≤3 s; warm viewport scrolling p95 ≤100 ms; document-owned heap <128 MiB; process RSS growth <256 MiB over empty-editor baseline excluding OS cache/GPU; first search results ≤200 ms.
- Repeat the gate on Windows, Linux, and macOS before declaring it passed.

## Alternatives rejected

- **Whole-file `String`:** simple but violates memory and responsiveness goals.
- **Ordinary in-memory rope:** useful for text editing but not an out-of-core solution.
- **Direct whole-file memory mapping as the model:** may help reads but does not alone provide bounded working memory, encoding semantics, transactions, or safe saves.

## Revisit triggers

Revisit if measured M1 budgets cannot be met, if a dependency offers a clearly safer disk-backed model, or if persisted workspace undo requires a different storage layer. Any change needs a new decision record and compatibility-test impact review.
