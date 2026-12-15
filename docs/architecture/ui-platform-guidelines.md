# Host-native UI guidelines

## Status and scope

This document defines OxEditor's UI policy for Windows, macOS, GNOME, and KDE. It is an OxEditor engineering specification, not a claim of platform certification or pixel-perfect theme replication.

Source review date: **2026-12-15**. Official HIG indexes and selected pages were identified; some sites blocked direct retrieval during planning. Detailed controls must be rechecked against the current official guidance when each adapter is implemented. Verified OxEditor decisions are marked separately from platform guidance.

中文摘要：共享命令与文档模型，按 Windows、macOS、GNOME、KDE 各自规范适配窗口、菜单、工具栏、对话框、主题、输入和无障碍；不把单一 Windows 布局硬套到所有平台。

## Architectural rule

```text
shared commands + document semantics
              │
              ▼
     semantic UI tokens / intents
              │
   ┌──────────┼──────────┬──────────┐
 Windows   macOS       GNOME       KDE
 adapter   adapter     adapter     adapter
```

- Command IDs, enabled state, document operations, and acceptance behavior are shared.
- Platform adapters own window decorations, menu placement, toolbar presentation, dialogs, theme mapping, input conventions, and accessibility integration.
- Views consume semantic tokens such as `surface.primary`, `text.primary`, `focus.ring`, `control.height`, and `spacing.medium`; they do not hard-code one platform's colors or metrics everywhere.
- Platform detection may use OS, desktop environment, session type, and system theme. Users may explicitly override the presentation profile without changing command behavior.
- GPUI is the rendering framework. Do not claim native WinUI/AppKit/GTK/Qt widget usage unless a specific adapter actually uses it.

## Windows — Fluent and WinUI conventions

Official references:

- Windows app design: https://learn.microsoft.com/en-us/windows/apps/design/
- Windows typography: https://learn.microsoft.com/en-us/windows/apps/design/style/typography
- WinUI controls: https://learn.microsoft.com/en-us/windows/apps/design/controls/
- Windows accessibility: https://learn.microsoft.com/en-us/windows/apps/design/accessibility/

OxEditor decisions:

- Use Fluent-informed hierarchy, Segoe UI Variable where available, and platform light/dark/high-contrast tokens.
- Keep a conventional menu bar or command-equivalent menu surface; place frequent actions in a customizable toolbar.
- Use native file open/save and message dialogs where GPUI supports them; otherwise match Windows dialog ordering and terminology.
- Respect DPI changes, snapping, minimum window sizes, title-bar controls, IME composition, and Windows clipboard conventions.
- Test keyboard navigation, visible focus, high contrast, text scaling, and screen-reader exposure.

## macOS — Apple Human Interface Guidelines

Official references:

- macOS HIG: https://developer.apple.com/design/human-interface-guidelines/macos
- Toolbars: https://developer.apple.com/design/human-interface-guidelines/toolbars
- Accessibility: https://developer.apple.com/design/human-interface-guidelines/accessibility

OxEditor decisions:

- Use the system menu bar for application commands; do not reproduce the Windows in-window menu bar as the macOS default.
- Prefer unified title/toolbar or sidebar/toolbar patterns where appropriate, with standard window controls and concise titles.
- Use native open/save dialogs and security-scoped access; preserve access across relaunch with proper bookmarks.
- Follow macOS modifier conventions (`Command`, `Option`, `Control`, `Shift`) while retaining an explicit Reference Editor-compatible binding profile if the user chooses it.
- Support Dark Mode, accent-color awareness, IME, VoiceOver-oriented semantics, full keyboard access, and standard clipboard behavior.

## Linux GNOME — GNOME HIG and Adwaita

Official references:

- GNOME HIG: https://developer.gnome.org/hig/
- GNOME developer documentation: https://developer.gnome.org/documentation/
- Adwaita: https://gnome.pages.gitlab.gnome.org/libadwaita/doc/main/

OxEditor decisions:

- Use GNOME-style header bars and client-side decorations where they fit a desktop editor; avoid unnecessary duplicate title/menu bars.
- Provide a conventional application menu or header-bar menu and keep frequent actions in a toolbar.
- Follow Adwaita spacing, typography, selection, focus, and light/dark tokens; do not imitate Windows title-bar buttons.
- Use GTK-native file dialogs when available through the platform adapter; otherwise follow GNOME dialog ordering and labels.
- Test X11 and Wayland separately, including keyboard navigation, clipboard, IME, font scaling, and accessibility.

## Linux KDE — KDE HIG, Kirigami, and Breeze

Official references:

- KDE HIG: https://develop.kde.org/hig/
- KDE layout and navigation: https://develop.kde.org/hig/layout_and_nav/
- Plasma styles: https://develop.kde.org/docs/plasma/theme/theme-details/
- Kirigami: https://api.kde.org/kirigami/

OxEditor decisions:

- Detect KDE Plasma and map semantic tokens to Breeze/Kirigami-informed density, colors, focus, and window behavior.
- Respect KWin window controls, title-bar conventions, toolbar/menu placement, and system font settings.
- Use KDE-native file dialogs when available; preserve standard keyboard and clipboard behavior.
- Avoid forcing GNOME header-bar behavior on KDE. The same command registry may have a different default presentation profile.
- Test X11 and Wayland, high DPI, theme changes, keyboard navigation, and accessibility.

## Shared interaction rules

### Layout and density

- Use platform-aware spacing and control sizes; do not scale the entire UI as one fixed bitmap.
- Keep editor content primary. Chrome must not consume excessive vertical space on laptops.
- Support resize, minimum sizes, split views, and long-label truncation without clipping essential actions.
- Touch targets follow platform guidance; mouse/keyboard density remains appropriate for a desktop editor.

### Menus and toolbars

- Menu labels and ordering follow platform conventions while preserving Reference Editor-compatible command families where practical.
- Toolbar items are command references, not duplicated handlers.
- Less-frequent actions may move into overflow menus according to platform guidance.
- Customization persists per profile and can be reset without corrupting the command registry.

### Dialogs and file access

- Prefer native dialogs for open/save, permissions, fonts, colors, and system integration.
- Dialogs use platform-standard button order, labels, modality, and error presentation.
- Confined platforms report denied paths and external-tool restrictions with actionable messages.

### Input

- Normalize input into semantic commands; adapt modifiers and clipboard behavior per platform.
- Preserve host accessibility shortcuts and operating-system shortcuts.
- Test IME composition, dead keys, emoji/grapheme input, drag-and-drop, and pointer behavior.

### Theme and accessibility

- Support system light/dark changes plus an explicit user override.
- Windows high contrast is a distinct mode, not merely a dark theme.
- Maintain visible focus, sufficient contrast, scalable text, and non-color-only status indicators.
- Expose names, roles, values, and focus changes to platform accessibility APIs where GPUI supports them; document gaps.

## Platform detection and overrides

Recommended profile precedence:

1. Explicit user setting (`windows`, `macos`, `gnome`, `kde`, or `portable`).
2. OS + desktop environment/session detection.
3. Generic desktop fallback with conservative spacing and controls.

Changing the presentation profile must not rewrite documents, command IDs, keybinding identifiers, or saved workspace content.

## Acceptance matrix

| Area | Windows | macOS | GNOME | KDE |
| --- | --- | --- | --- | --- |
| Window controls/DPI | Required | Required | X11 + Wayland | X11 + Wayland |
| Menu placement | Required | System menu bar | Header/app menu | Plasma menu/toolbar |
| File dialogs | Native preferred | Native + scoped access | GTK native preferred | KDE native preferred |
| Theme | Light/dark/high contrast | Light/dark/accent | Adwaita light/dark | Breeze light/dark |
| Keyboard | Windows modifiers | Command modifiers | GNOME conventions | KDE conventions |
| IME | Required | Required | Required | Required |
| Accessibility | High contrast + screen reader | VoiceOver-oriented semantics | Orca-oriented semantics | Screen-reader semantics |
| Evidence | VM + screenshot/test | Mac runner/device | GNOME session | Plasma session |

Automated checks cover semantic-token mapping, profile selection, command parity, and layout invariants. Manual checks cover native feel, window-manager behavior, IME, screen readers, and dialogs. Unrun platforms remain explicitly unverified.

## Related work

- [ISSUE-4](https://github.com/OxEditor/oxeditor/issues/4)
- [Architecture overview](overview.md)
