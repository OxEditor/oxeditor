# Host-native UI conformance across Windows, Linux, and macOS

- **Local ID:** ISSUE-4
- **Type:** feature
- **Area:** ui, platform, a11y
- **Priority:** P0
- **Milestone:** M0 foundations, M2 interaction conformance, M4 distribution validation
- **State:** ready
- **Compatibility:** planned
- **Automation:** human-review

## Problem

OxEditor must feel native on each host operating system rather than presenting one hard-coded Windows layout everywhere. Shared editor behavior must coexist with Windows, GNOME, KDE, and macOS interface conventions.

中文摘要：共享编辑命令与功能模型，但窗口、菜单、工具栏、对话框、快捷键、主题和无障碍行为必须遵循宿主系统规范。

## Scope

- Windows: Fluent/WinUI conventions, native window and menu integration, high contrast, DPI, IME.
- macOS: Apple HIG, native menu bar and window conventions, toolbar/sidebar behavior, Dark Mode, accessibility, scoped file access.
- Linux GNOME: GNOME HIG/Adwaita, header bars and client-side decorations where appropriate.
- Linux KDE: KDE HIG/Kirigami/Breeze conventions, Plasma window and settings integration.
- Shared command registry, semantic UI tokens, platform capability detection, and explicit user overrides.
- Acceptance matrix covering layout, input, themes, accessibility, and dialogs.

## Non-goals

- Replacing GPUI with a different UI framework without a separate architectural decision.
- Claiming pixel-perfect replication of every platform theme.
- Copying proprietary icons, screenshots, or platform assets without appropriate licenses.
- Hiding platform differences behind a single lowest-common-denominator layout.

## Acceptance criteria

- [ ] `UI-PLATFORM-1`: a documented capability layer selects platform conventions and supports an explicit user override.
- [ ] `UI-PLATFORM-2`: menus, toolbars, window controls, and dialogs follow the documented host convention on each target.
- [ ] `UI-PLATFORM-3`: Windows high contrast, DPI, IME, and keyboard navigation pass.
- [ ] `UI-PLATFORM-4`: macOS menu bar, Dark Mode, accessibility, IME, and scoped-file dialog behavior pass.
- [ ] `UI-PLATFORM-5`: GNOME and KDE each receive a documented native layout/theme/input review.
- [ ] `UI-PLATFORM-6`: shared editor commands produce equivalent behavior across platform adapters.
- [ ] `UI-PLATFORM-7`: automated token/layout tests and manual platform acceptance evidence are recorded without overstating unrun platforms.

## Dependencies

- [Platform UI guidelines](../../docs/architecture/ui-platform-guidelines.md)
- [Architecture overview](../../docs/architecture/overview.md)
- M0 GPUI shell and M2 menu/toolbar/dock implementation

## Sources

Official HIG sources and the distinction between verified platform guidance and OxEditor decisions are recorded in the linked guideline document.
