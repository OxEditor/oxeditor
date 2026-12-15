# Compatibility research and evidence baseline

- **Local ID:** ISSUE-3
- **Type:** research
- **Area:** core, ui, csv, search, encoding, plugins, platform
- **Priority:** P1
- **Milestone:** M0
- **State:** in-progress
- **Compatibility:** planned
- **Automation:** candidate

## Problem

Compatibility claims need official sources, edition/version context, stable capability IDs, and testable acceptance criteria. Documentation research is underway, but several facts remain unverified.

This `in-progress` state describes research only; it does not mean capabilities are implemented.

中文摘要：研究已建立文档基线，但默认菜单树、版本与版本间功能差异仍需验证；不能把资料当作实现结果。

## Scope

- Maintain the source register, feature/UI findings, and compatibility matrix.
- Verify complete released-build menu/toolbar defaults and edition boundaries using documented observations only.
- Expand shortcut/context mappings and help route metadata.
- Record platform deviations and clean-room boundaries.

## Non-goals

- Copying proprietary text, screenshots, icons, binaries, plugins, or SDK headers.
- Claiming exact current Reference Editor version without confirmation.
- Reverse-engineering or importing proprietary implementation.
- Creating a remote or publishing research assets.

## Acceptance criteria

- [ ] `RES-001`: every matrix row has a stable ID, official URL, edition/uncertainty, `planned` status, acceptance test, milestone, and retrieval date.
- [ ] `RES-002`: 2026-12-15 baseline and an unconfirmed reference release/an older professional build version uncertainty are stated consistently.
- [ ] `RES-003`: large-file claims and benchmark conditions are cited without becoming OxEditor guarantees.
- [ ] `RES-004`: menu taxonomy, default toolbars, special toolbars, customization, and layout findings are sourced.
- [ ] `RES-005`: verified shortcut examples and CSV context sensitivity are mapped to future registry tests.
- [ ] `RES-006`: plugin/macro limitations and original process-isolated SDK decision are documented.
- [ ] `RES-007`: help routes follow official structure with original prose and no proprietary assets.
- [ ] `RES-008`: unresolved menu-tree and Free/Professional questions have owners or explicit follow-up notes.
- [ ] `RES-009`: matrix structure, IDs, URLs, statuses, and internal links validate.

## Current evidence

Initial source register, feature/UI research, compatibility matrix, and original help examples are created. Complete menu-tree verification and edition-specific confirmation remain gaps. No licensed-build observation or executable test is claimed.

## Sources

Primary indexes:

- SRC-REF-02
- SRC-REF-10
- SRC-REF-13
- SRC-REF-11
- SRC-REF-20

See [the source register](../../docs/research/sources.md) for the full URL inventory.

## Risks and rollback

- Documentation may change: retain retrieval dates and paraphrase carefully.
- Edition boundaries may be unclear: mark unverified rather than guessing.
- Route alignment may be mistaken for copied content: review originality and assets.
- Rollback is a documentation revert only; preserve source history and capability IDs.

## Completion checklist

- [ ] All acceptance evidence reviewed.
- [ ] Remaining uncertainties are explicit and linked to follow-up work.
- [ ] No proprietary assets or unsupported parity claims introduced.
