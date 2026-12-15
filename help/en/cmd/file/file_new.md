# File > New

**Command ID:** `file.new`  
**Default shortcuts:** Ctrl+N; platform-adapted binding on macOS  
**Status:** planned; implementation pending

## Purpose

Create a new untitled document. The command should use the configured default encoding and newline style without modifying any existing document.

中文摘要：新建一个未命名文档，默认编码和换行来自设置；不影响已经打开的文档。

## Intended behavior

1. Choose **File > New**, or press the configured shortcut.
2. A new untitled tab becomes active. Existing tabs keep their content, selection, and undo history.
3. Type text using the new document's encoding and newline settings.
4. Choose **File > Save** or **File > Save As** to name the document.
5. Closing an untitled document with unsaved changes prompts for **Save**, **Don't Save**, or **Cancel**.

## Settings and validation

- Show the active encoding and newline style in the status area.
- A save failure must leave existing files unchanged and keep the document available for retry.
- Canceling a dialog must not create or replace a file.
- New-document defaults and per-document overrides must be distinguishable.

## Related topics

- [Help home](../../index.md)
- [Customize > Menus](../../dlg/customize/menus/index.md)

## Acceptance reference

`CORE-1-open-edit-save-reopen` and `ENC-2-bom-newline` in the compatibility matrix cover the surrounding document workflow. This page does not assert that those tests have passed.
