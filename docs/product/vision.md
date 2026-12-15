# Product vision

## Vision

OxEditor will be a dependable Windows-first editor for source code, logs, structured data, and very large text files. It will combine familiar Reference Editor-style workflows with a transparent compatibility program, responsive large-file editing, and a safer extension model.

中文摘要：做Windows优先、兼容路径清晰、大数据可靠、插件隔离的现代编辑器；兼容以可测试能力而非营销口号衡量。

## Baseline and promise

The research baseline is official stable documentation available **2026-12-15**. The official site references an unconfirmed reference release, but an exact current release was not confirmed; the detailed published benchmark uses an older professional build. OxEditor promises measurable, cited capabilities and documented deviations, not bit-for-bit equivalence or unverified edition parity.

Vendor performance and feature claims remain claims until OxEditor reproduces its own acceptance tests.

## Audiences and scenarios

- **Developers:** navigate large source trees, edit UTF-8/UTF-16 files, search across files, customize commands, and extend behavior safely.
- **Data workers:** detect and edit CSV/TSV/DSV, freeze headings, sort/filter cells, and convert structured data without loading everything into memory.
- **Operations and DFIR users:** inspect long-running logs and huge text files, search progressively, compare documents, and preserve recoverable edits.
- **Web designers:** work with markup and structured text using familiar editing and conversion workflows.

Acceptance uses end-to-end tasks, not isolated feature checkboxes.

## Product priorities

1. **Trustworthy document handling:** open/edit/save/undo/reopen without corruption; cancellation and failure preserve the original.
2. **Large-file utility:** M1's deterministic 1 GB UTF-8 fixture, bounded memory, responsive viewport/search, and progress reporting.
3. **Windows familiarity:** command taxonomy, shortcut defaults, dialogs, layouts, and MSIX packaging, while respecting host conventions elsewhere.
4. **Data workflows:** CSV modes, advanced search, comparison, bookmarks, syntax, and customization.
5. **Safe extensibility:** an original Rust plugin SDK with process isolation and explicit capabilities.

## Non-goals at initial milestones

- Reproducing Reference Editor's 16 TB claims or large-file-controller parity at M1.
- Loading proprietary plugins, binaries, icons, screenshots, or help content.
- Binary compatibility with Windows C++ DLL plugins or JavaScript/VBScript macro runtimes.
- Guaranteed store approval, signing credentials, or hosted repository availability.
- Unqualified claims across Free and Professional editions.

## Cross-platform approach

Windows behavior and MSIX are prioritized. Linux AppImage/Snap and macOS sandboxed bundles proceed in parallel. The shared editor model is presented through host-native adapters: Fluent/WinUI on Windows, Apple HIG on macOS, GNOME/Adwaita on GNOME, and KDE/Kirigami on KDE. File pickers, window decorations, menus, modifiers, themes, accessibility, and confined filesystem access follow those conventions; deliberate differences are recorded in the compatibility matrix and [ISSUE-4](https://github.com/OxEditor/oxeditor/issues/4).

Strict Snap confinement and macOS scoped file access constrain external tools and file operations. Those constraints must shape the design rather than appear as release surprises.

## Success measures

- **M1:** the 1 GB gate passes on Windows, Linux, and macOS with published conditions.
- **M2:** representative professional workflows and documented shortcuts pass acceptance tests.
- **M3:** failing or malicious plugins cannot corrupt host documents or hang the UI.
- **M4:** clean install/open/edit/save/update works for each supported channel.
- **M5:** P0 issues are resolved, deviations are explicit, and a human approves the release candidate.

## Governance

Delivery is issue-driven. Every behavior has a source, capability ID, acceptance test, milestone, and evidence status. AI accelerates implementation and review but cannot self-approve or bypass sensitive-change review. Git remains local until a remote is explicitly authorized.
