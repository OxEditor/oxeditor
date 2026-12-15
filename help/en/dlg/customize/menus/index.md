# Customize > Menus

**Status:** planned; implementation pending

## Purpose

Organize OxEditor commands for the menus, toolbars, command palette, and keyboard. Customization changes how commands are reached; it does not duplicate command implementations.

中文摘要：集中自定义菜单、工具栏和快捷键；所有入口共用命令注册表，避免同一命令出现不同行为。

## Intended controls

- Select a menu or toolbar to edit.
- Add, remove, reorder, and separate commands.
- Assign a keyboard shortcut and inspect conflicts.
- Restore an individual menu, toolbar, or all defaults.
- Save changes for the current user and restore them after restart.

## Menu and toolbar model

The planned top-level command families are File, Edit, Insert, Convert, Bookmarks, Search, View, CSV, Sort, Compare, Macros, Tools, AI, Plug-ins, External Tools, Window, and Help. This is a command taxonomy, not a verified copy of a released default menu tree.

Main, Sort, Plug-ins, Tools, Macros, Markers, CSV, Filter, Find, and Cell bars are research candidates for default toolbars. Favorites, Markdown/HTML, and Snippets are treated as toggleable special bars, not assumed defaults.

## Shortcut rules

- Existing commands retain one stable command ID across all entry points.
- A shortcut conflict displays the competing command and context before assignment.
- Context-specific commands, such as CSV cell actions, use deterministic precedence.
- Host accessibility and operating-system shortcuts take precedence where required.
- macOS modifier mappings are shown as platform adaptations.
- Restoring defaults must be confirmed before discarding custom assignments.

## Persistence and recovery

Store customization in user settings, not documents. Invalid or outdated settings should fall back to defaults with a visible warning and a way to reset. Removing a plugin must disable its commands without breaking menus.

## Acceptance reference

Future tests `UI-1-menu-registry`, `UI-2-toolbars`, `UI-3-customize`, and `KEY-3-conflicts` cover this dialog. No passing result is claimed yet.

## Related topics

- [Help home](../../../index.md)
- [File > New](../../../cmd/file/file_new.md)
