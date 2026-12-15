# OxEditor Help

OxEditor is a planned Windows-first text and data editor. This help area uses familiar command and dialog routes while providing original OxEditor documentation.

**Status:** documentation only. Features described here are planned unless an issue and acceptance evidence show otherwise.

中文摘要：本帮助为原创计划文档，路径参考官方信息架构；未实现或未验证的功能不会标记为完成。

## Start with

- [File > New](cmd/file/file_new.md): create a document with explicit encoding and newline choices.
- [Customize > Menus](dlg/customize/menus/index.md): organize commands, toolbars, and shortcuts.

## Command and dialog areas

The route layout reserves `cmd/` for commands, `dlg/` for dialogs, `macro/` for macro topics, `plugin/` for extension author topics, and `howto/` for task guides. Topics are added as they are authored and implemented; missing pages are not evidence of missing implementation by themselves.

## Compatibility and safety

The research baseline is official stable documentation available on 2026-12-15. Exact current Reference Editor version is unconfirmed. OxEditor documentation is original and does not include proprietary screenshots, icons, binaries, plugin modules, or copied help prose.

Large-file acceptance begins at exactly 1,000,000,000 bytes of valid UTF-8. Saves are intended to use a temporary sibling file and atomic replacement so failures leave the original intact.

## Reporting a problem

Include the OxEditor build, operating system, exact reproduction steps, expected and actual behavior, fixture details, and whether data loss occurred. Remove secrets and private content from logs and attachments. Use the repository's bug or feature issue form when issue intake is enabled.
