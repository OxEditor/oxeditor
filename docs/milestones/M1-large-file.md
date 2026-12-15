# M1 — Large-File Core

## Purpose

M1 delivers a trustworthy Windows-first open/edit/save/undo/reopen workflow for very large UTF-8 text, with Linux and macOS validation. This is an acceptance plan, not a claim that implementation or tests exist.

中文摘要：M1以10亿字节合法UTF-8文件为验收核心，同时约束延迟、内存、取消与保存安全；三平台实测通过后才能宣告完成。

## Functional scope

- Open, edit, save, undo, redo, selection, and encoding/newline handling.
- Baseline find/replace with bounded windows and cancellation.
- File recovery and useful status/progress information.
- Disk-backed piece table and sparse line index per [ADR 1](../architecture/adr/adr-1.md).
- Atomic sibling-temp save with sync and replace; original preserved on failure.

## Required fixtures

Generate deterministically and record SHA-256, byte count, and generation command:

1. Exactly **1,000,000,000 bytes of valid UTF-8**.
2. Many-lines fixture, including the published-example scale where practical.
3. CRLF and mixed-newline fixtures.
4. Non-ASCII, combining, ZWJ, and CJK-width cases.
5. Multi-megabyte single line.
6. Empty file and small randomized differential fixtures.

The 1 GB fixture must be exactly 1,000,000,000 bytes, not 1 GiB.

### Fixture generator contract

[ISSUE-26](https://github.com/OxEditor/oxeditor/issues/26) requires `xtask fixture <path> --bytes <n>` to produce exactly `n` bytes of valid UTF-8 for every requested size. The generator tracks code-point boundaries across stream chunks. If the final requested byte would split a code point, it emits the longest valid pattern prefix and pads the remaining bytes with ASCII `x`; it never truncates the requested byte count.

Acceptance evidence lives in `xtask/src/main.rs`: a deterministic property test compares many target sizes across small chunk and code-point boundaries with a character-based reference, and a file-level regression covers the reported 26,214,401-byte failure plus empty and small fixtures. These tests establish fixture-generation correctness only; they do not complete the M1 editor, performance, or platform gates.

## Performance budgets

Initial budgets to calibrate on a documented reference host:

| Metric | Budget |
| --- | --- |
| First viewport | ≤3 s |
| Warm viewport scrolling | p95 ≤100 ms |
| Document-owned heap | <128 MiB |
| Process RSS growth over empty-editor baseline | <256 MiB, excluding OS cache/GPU |
| First search results | ≤200 ms |

Publish hardware, build profile, fixture hashes, cache state, sample counts, and exclusions. Do not compare OxEditor results directly with the vendor's 0.688 s example without reproducing conditions; that example used an older professional build, Windows 11, Ryzen 9 9950X, 64 GB RAM, and SSD.

Source: SRC-REF-05

## Correctness and safety gates

- Randomized differential edits match a small `String` reference.
- UTF-8 boundaries, grapheme movement, CJK width, LF/CRLF, empty files, and huge lines pass.
- Selections/anchors map correctly; undo grouping and revision conflicts are tested.
- Edit/save/reopen preserves expected content and SHA-256 where byte preservation is required.
- No-edit save preserves original bytes, BOM, and newline convention.
- Injected sync/write/replace failures and cancellation leave the original intact.
- External changes and Windows sharing/replacement behavior are explicit.
- I/O and indexing remain off the UI thread with progress and cancellation.

## Platform gate

Repeat the complete gate on **Windows, Linux, and macOS** before declaring M1 passed. Windows behavior is prioritized but does not substitute for other targets. Report unavailable platforms as not run, not passed.

## Non-goals

- Reference Editor's 16 TB / 1,099 billion-line parity or Large File Controller UI.
- Full CSV, advanced regex, compare, customization, macros, or plugins.
- Persisted undo without a separate approved storage design.
- Store packaging and release approval.

## Exit evidence

A milestone report links each fixture, test command/result, performance table, platform run, known limitation, and rollback/recovery check. A human reviews any change to budgets or scope. M1 cannot pass on documentation alone.
