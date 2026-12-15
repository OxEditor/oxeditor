# Reference Editor feature findings

## Evidence status

Baseline: official stable documentation available **2026-12-15**. This is a research inventory, not a claim that OxEditor implements these features. Every matrix capability remains `planned` until tests pass.

The official site references **an unconfirmed reference release**, but an exact current release page was not confirmed. The detailed benchmark below identifies **an older professional build**. Do not merge these into a single asserted version or extrapolate Professional behavior to Free.

中文摘要：以下均为官方资料的研究线索，不是已实现功能；版本仍待确认，矩阵状态统一为 planned。

## Large files and performance

Official pages claim support up to **16 TB / 1,099 billion lines**, a Professional **Large File Controller above 16 TB**, and progressive editing of a **50 GB** file before loading completes. OxEditor does not claim this parity at M1.

A published vendor benchmark example reports a **1 GB file with 12,783,832 lines searched in 0.688 s**, using an older professional build on Windows 11, Ryzen 9 9950X, 64 GB RAM, and SSD. This is vendor evidence, not an OxEditor result. Reproduction requires our own deterministic fixtures and published hardware/cache conditions.

OxEditor M1 instead requires exactly **1,000,000,000 bytes of valid UTF-8**, first viewport ≤3 s, warm viewport scrolling p95 ≤100 ms, document-owned heap <128 MiB, process RSS growth <256 MiB over empty-editor baseline (excluding OS cache/GPU), and first search results ≤200 ms.

Sources:

- SRC-REF-05
- SRC-REF-06
- SRC-REF-07

## Application scope

Official positioning emphasizes code editing, CSV/data handling, very-large-file and log processing, and DFIR, with workflows for programmers and web designers. OxEditor converts these into end-to-end scenarios: inspect a log, edit code, transform a delimited dataset, compare versions, and recover interrupted work.

Sources:

- SRC-REF-01
- SRC-REF-03

## CSV and structured data

Documented workflows include:

- CSV/TSV/DSV detection and format handling.
- Frozen and protected headings; cell selection.
- Filtering, sorting, row and column operations.
- Conversion, joins, pivot tables, AutoFill and Flash Fill.

These require streaming-friendly parsing and bounded materialization. Exact edition availability and menu placement need further verification before parity claims.

Source: SRC-REF-02

## Encoding and text semantics

Documented support includes UTF-7, UTF-8, UTF-16LE/BE, and Windows-available encodings, with BOM and newline preservation, Unicode normalization, and encoded-text conversions. Acceptance must cover byte-preserving reopen where no edit occurs, explicit conversion behavior, invalid input handling, and original-file preservation on failure.

Edition and code-page availability must be recorded per capability rather than assumed.

Source: SRC-REF-02

## Search and replacement

The documented search family includes literal, escape, number-range, fuzzy, and regex modes; Unicode-aware captures/lookaround; replacement backreferences; Find/Replace in Files; and batch replacement.

OxEditor should expose shared command IDs across UI, keybindings, macros, and automation. Search must remain cancellable, report progress, and avoid unbounded allocation for long lines.

Source: SRC-REF-02

## Comparison and workspace memory

Document comparison includes synchronized scrolling, rescan, and reports. The Free edition has a documented default-options limitation; the precise edition matrix remains a research task.

Workspace Memory covers files, settings, bookmarks, and recovery. Persisted undo needs an explicit storage/security decision; it is not silently included. Tabs/groups/splits, projects, and symbols are related workflows.

Sources:

- SRC-REF-02
- SRC-REF-04 editor-free/

## Shortcuts

Official shortcut references should feed a context-aware registry with conflict handling. Verified examples for research include:

- Ctrl+N/O/S; Ctrl+W and F4.
- Ctrl+F/H; F3/Shift+F3; Ctrl+Shift+F/H.
- Ctrl+G; Ctrl+F2; F2/Shift+F2; Ctrl+F12.
- F6/Shift+F6; Ctrl+Tab; F11.
- Ctrl+Shift+R/P; Ctrl+K.

Context matters: for example, F2 has CSV-cell behavior. macOS uses host-appropriate modifier adaptations, which must be recorded as deliberate deviations.

Sources:

- SRC-REF-11
- SRC-REF-12
- SRC-REF-17

## Plugins and macros

Reference Editor native plugins are Windows C++ DLLs; scriptable macros use JavaScript/VBScript. OxEditor will not load these proprietary binaries or claim binary compatibility.

The planned alternative is a versioned Rust SDK and process-isolated protocol with capability checks, transaction validation, timeouts, and crash containment. Record/replay macros and host APIs are separate deliverables. Plugin lifecycle, permissions, and malicious/failing-plugin tests gate M3.

Sources:

- SRC-REF-20
- SRC-REF-21
- SRC-REF-08

## Research limits

- A complete released-build default menu tree was not verified.
- Exact Free/Professional capability boundaries need targeted verification.
- No Reference Editor executable, plugin, help export, or proprietary asset is required or permitted for this work.
- Official claims should be captured with retrieval date, edition, claimed behavior, verification status, and OxEditor acceptance test.

See [the source register](sources.md) and [the compatibility matrix](../compatibility/matrix.csv).
