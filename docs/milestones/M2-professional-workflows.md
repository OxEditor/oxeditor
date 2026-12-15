# M2 — Professional Workflows

## Purpose

M2 delivers representative professional editing, data, search, comparison, workspace, and customization workflows on the M1 document core. This is an acceptance specification, not a completion report. Current status: **planned**.

中文摘要：M2把M1文档核心扩展为可验证的专业工作流；每项能力必须绑定兼容矩阵ID、确定性测试和三平台证据。

## Entry conditions and authority

- The M1 open/edit/save/undo/reopen and large-file safety gates have reviewed evidence.
- Each implementation issue links exactly one primary milestone, normally `M2`, and its capability IDs.
- Official sources use the 2026-12-15 baseline with edition/version uncertainty preserved.
- GitHub Issues hold acceptance and evidence; Project cards are mirrors, not proof of completion.

## Scope and capability coverage

| Workflow | Required capability IDs |
| --- | --- |
| CSV/TSV/DSV detection, headings, cell operations, transforms, fill | `CSV-1` through `CSV-5` |
| Unicode normalization and encoded-text conversion | `ENC-3` |
| Find modes, Unicode regex, cross-file replacement | `FIND-1` through `FIND-3` |
| Document comparison, rescan, and report | `COMPARE-1` |
| Workspace restore, tabs, groups, splits, projects, symbols | `WORKSPACE-1`, `WORKSPACE-2` |
| Command taxonomy, toolbars, customization, layouts, status | `UI-1` through `UI-5` |
| Default, contextual, and customized shortcuts | `KEY-1` through `KEY-3` |
| Original command record/replay | `MACRO-1` |

M2 does not add plugins, store packaging, vendor binary compatibility, JavaScript/VBScript runtimes, persisted undo, or 16 TB parity.

## Measurable acceptance gates

### Data and transformation workflows

- Detection tests cover CSV, TSV, DSV, quoted delimiters, embedded newlines, Unicode, empty input, and malformed records. Delimiter override and reopen preservation have golden results.
- Heading protection prevents navigation or cell operations from changing protected rows; unfreezing restores normal editing.
- Cell selection, sort, filter, insert/delete row, and insert/delete column tests compare exact output bytes for deterministic fixtures.
- Conversion, join, pivot, AutoFill, and Flash Fill fixtures have golden outputs or explicitly documented unsupported cases. Unsupported cases fail clearly without modifying the source.
- Large data operations use bounded windows or an explicitly bounded external workspace. Cancellation or limit exhaustion preserves the original file. Record the memory bound and fixture size for every performance claim.
- `ENC-3` known vectors pass normalization and encoded-text conversion tests; conversion is explicit and never silently rewrites content.

### Search, comparison, and workspace workflows

- `FIND-1` golden cases cover literal, escape, number-range, fuzzy, and regex modes, including empty matches and overlapping boundaries.
- `FIND-2` golden cases cover Unicode captures, lookaround, and replacement backreferences. Invalid or unsupported constructs produce explicit errors, never panics or partial replacements.
- `FIND-3` cross-file tests cover preview, cancellation, read-only files, permission failures, external changes, and per-file result isolation. Batch replacement never reports a failed file as successful.
- `COMPARE-1` tests cover changed-file comparison, synchronized scroll, rescan after external update, and an exported report linked to the compared revisions.
- `WORKSPACE-1` restores files, settings, and bookmarks across restart while preserving the distinction between recovery and undo.
- `WORKSPACE-2` tests tabs, groups, splits, project membership, symbol navigation, focus, and persisted layout after restart.

### Commands, customization, and accessibility

- `UI-1` dispatches every required File-through-Help command family through registered command IDs; unavailable actions explain why rather than silently doing nothing.
- `UI-2` distinguishes verified defaults from toggleable Favorites, Markdown/HTML, and Snippets toolbars.
- `UI-3` tests command reordering, conflict reporting, reset, and persistence. `UI-4` tests split bars, docks, groups, and window/toolbar restoration. `UI-5` tests status item reorder/hide and encoding, newline, position, and progress values.
- `KEY-1` verifies the documented defaults, including Ctrl+N/O/S, Ctrl+W/F4, Ctrl+F/H, and F3/Shift+F3 in their applicable contexts.
- `KEY-2` verifies F2/Shift+F2 in CSV mode and the documented navigation/bookmark/compare shortcuts, including Ctrl+G, Ctrl+F2, Ctrl+F12, F6/Shift+F6, Ctrl+Tab, F11, Ctrl+Shift+R/P, and Ctrl+K.
- `KEY-3` tests duplicate and chorded bindings, deterministic precedence, conflict UI, reset, and host accessibility shortcut precedence. macOS modifier adaptations are explicit.
- `MACRO-1` records and replays a deterministic command sequence, rejects unsafe host operations, and reports the failing command without corrupting the document.
- Keyboard-only completion, visible focus, high-contrast/DPI behavior, and screen-reader smoke evidence are recorded for each supported desktop platform. Unavailable assistive-technology runs are reported as skipped, not passed.

## Verification and platform evidence

Run the repository's required formatting, lint, locked workspace tests, and locked release build. Each workflow also has issue-linked deterministic acceptance tests. Repeat required workflows on Windows, Linux, and macOS; host-native behavior and deliberate deviations are recorded in the compatibility matrix.

Performance evidence includes fixture identity/hash, hardware, build profile, cache state, sample count, command, and exclusions. Any proposed budget or scope change requires human review and an issue decision before the gate is evaluated.

## Exit gate

M2 passes only when all of the following are evidenced:

1. Every in-scope capability ID has reviewed, passing acceptance evidence; no capability is marked verified from documentation alone.
2. The representative professional workflows pass on Windows, Linux, and macOS, with unavailable platforms explicitly preventing a full-pass claim.
3. Failure, cancellation, external-change, and original-file preservation paths pass where applicable.
4. No open P0 issue remains, and every required P1 workflow is done. Any scope removal has an explicit human-approved gate revision and documented deviation.
5. Help, shortcuts, customization docs, and the compatibility matrix match observed behavior and preserve source uncertainty.
6. Required checks and independent reviews are complete; human approval exists for sensitive file I/O, public API, benchmark, and security changes.
7. A human milestone review links the evidence and records known limitations.
