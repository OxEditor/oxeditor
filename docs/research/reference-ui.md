# Reference Editor UI findings

## Evidence and scope

Baseline: official stable documentation available **2026-12-15**. Exact current version is unconfirmed: the site references an unconfirmed reference release, while the detailed benchmark identifies an older professional build. Findings guide original OxEditor design and acceptance tests; they do not assert parity or permit copying UI assets.

中文摘要：研究官方信息架构和交互习惯，界面与帮助均原创；完整默认菜单树和精确版本尚未验证。

## Command taxonomy

Documented top-level commands are organized as:

`File`, `Edit`, `Insert`, `Convert`, `Bookmarks`, `Search`, `View`, `CSV`, `Sort`, `Compare`, `Macros`, `Tools`, `AI`, `Plug-ins`, `External Tools`, `Window`, `Help`.

A complete released-build default menu tree was **not verified**. Build OxEditor's registry from confirmed commands and record gaps instead of guessing exact labels or ordering.

Source: SRC-REF-10

## Toolbars and bars

Documented default toolbars: **Main menu, Toolbar 1, Sort, Plug-ins, Tools, Macros, Markers, CSV, Filter, Find, Cell**.

**Favorites, Markdown/HTML, and Snippets** are toggleable special toolbars, not assumed defaults. Customization includes four custom-bar edges, horizontal/vertical splits, document groups, Output Bar, Outline/Guide, sidebars, and reorderable/configurable status items. Layouts retain window and toolbar positions.

Acceptance should cover default visibility separately from user customization, persistence across restart, restored geometry, and graceful handling of removed commands or unavailable plugins.

Sources:

- SRC-REF-18
- SRC-REF-14
- SRC-REF-15
- SRC-REF-16

## Menus, shortcuts, and contexts

The customization dialog and keyboard properties describe user-assigned commands and shortcuts. OxEditor should use one command registry for menus, toolbars, command palette, keybindings, macros, and automation, with deterministic precedence and conflict reporting.

Verified shortcut examples include Ctrl+N/O/S, Ctrl+W/F4, Ctrl+F/H, F3/Shift+F3, Ctrl+Shift+F/H, Ctrl+G, Ctrl+F2, F2/Shift+F2, Ctrl+F12, F6/Shift+F6, Ctrl+Tab, F11, Ctrl+Shift+R/P, and Ctrl+K. F2 in CSV cell mode demonstrates context sensitivity. macOS modifier mappings are adaptations, not literal Windows-key parity.

Sources:

- SRC-REF-11
- SRC-REF-12
- SRC-REF-17
- SRC-REF-14

## Help information architecture

Use official-style route organization with original content:

- `help/en/cmd/<category>/<command_slug>.md`
- `help/en/dlg/<dialog_path>.md`
- `help/en/macro/`
- `help/en/plugin/`
- `help/en/howto/`

Add `zh-cn` and other locales only as authored. Keep original slugs as aliases/metadata when useful. Never copy help prose, screenshots, icons, SDK headers, or other assets.

The initial examples are [File > New](../../help/en/cmd/file/file_new.md) and [Customize > Menus](../../help/en/dlg/customize/menus/index.md).

Sources:

- SRC-REF-09
- SRC-REF-10
- SRC-REF-13

## Plugins and extensibility UI

Official plugin pages describe native Windows DLL extensibility and exported interfaces. OxEditor will instead present an original Rust SDK with a visible permission model, process isolation, lifecycle/error feedback, timeouts, and crash containment. JavaScript/VBScript macro compatibility is not promised; record/replay is a separate feature.

Sources:

- SRC-REF-20
- SRC-REF-21
- SRC-REF-08

## Platform adaptation

- **Windows:** prioritize familiar menus, shortcuts, native dialogs, file semantics, and MSIX.
- **Linux:** support AppImage and strict Snap; confinement affects filesystem and external-tool access.
- **macOS:** follow host window/menu conventions, adapt modifiers, and respect App Sandbox scoped file access.

GPUI is viable but pre-1.0. Pin an exact verified release/commit and lock dependencies; keep the document core UI-independent. Do not claim a current GPUI version from unverified reports.

Sources:

- https://github.com/zed-industries/gpui
- https://learn.microsoft.com/en-us/windows/msix/overview/
- https://snapcraft.io/docs/snap-confinement
- https://developer.apple.com/documentation/xcode/configuring-the-macos-app-sandbox

## Open UI research tasks

- Verify the complete default menu and toolbar trees against a licensed released build.
- Record edition-specific command visibility without collecting proprietary assets.
- Confirm context behavior and shortcut conflicts with automated registry tests.
- Inventory accessibility semantics, focus order, high-contrast behavior, and localized layouts.
- Validate save/open dialogs and external tools under each platform's confinement model.
