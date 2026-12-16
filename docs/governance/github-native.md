# GitHub-native governance

## Authority and scope

GitHub Issues are the authoritative record for OxEditor scope, acceptance criteria, priority, lifecycle, evidence, and delivery decisions. A GitHub issue number is the durable reference used in branches, pull requests, commits, compatibility records, and milestone reports.

This file supersedes older statements that Markdown files in `issues/` are a parallel live source of truth. Those files are historical local records only. Local Markdown, chat, notes, Project cards, and pull requests may link to or summarize an issue, but must not silently change its scope or acceptance criteria. Update the issue first, then update dependent records.

These files define GitHub-native behavior. The public repository, labels, milestones, and initial issues are active; Project views, branch protection, required reviews, and hosted workflows still require bootstrap verification.

中文摘要：GitHub Issues是唯一权威交付记录；本地issues/仅作历史归档。Project和PR不能替代Issue，文件存在不代表远程保护已启用。

## Intake and required metadata

Use the issue forms under `.github/ISSUE_TEMPLATE/`. Blank issues are disabled to keep intake structured. Every active issue has exactly:

- One `type: *` label.
- At least one `area: *` label.
- One `status: *` label.
- One `priority: *` label.
- One primary named GitHub milestone from `M0 — Foundation & Governance` through `M5 — Compatibility Certification & 1.0`.

The milestone is a field on the issue, not merely an `M*` label or a Project field. The matching milestone label is retained for search and manifest compatibility. If scope moves, a maintainer updates the primary milestone, milestone label, Project mirror, and milestone report together. Epics may link child issues with different milestones; an epic still has exactly one primary milestone representing its own outcome.

Additional metadata is evidence-based:

- `compatibility: planned`, `compatibility: verified`, and `compatibility: deviation` describe capability evidence, not workflow progress.
- `automation: candidate` permits policy evaluation only; it never grants approval.
- Sensitive work carries `automation: human-review` and `risk: high` when risk is elevated.
- `good first issue` requires bounded scope, clear acceptance, and a maintainer's readiness check.

Identifiers are never zero-padded. Preserve assigned numeric identity when renaming files or records. Every issue body follows the [canonical issue template](issue-template.md), and triage validates the required section headings.

## Implementation intake manifests

[`issues/native/m2-m5-implementation.json`](../../issues/native/m2-m5-implementation.json) is an idempotent, marker-owned intake for 30 planned M2–M5 child issues. [The M2–M5 intake record](m2-m5-intake.md) documents the audit boundary, stable keys, dependencies, and sensitive-area policy. It does not create hosted issues, assign GitHub issue numbers, approve work, or certify a milestone. Existing responsibilities in #2, #4, #10, #31, #32, #42, and REVIEW-1 through REVIEW-31 remain authoritative and are not duplicated.

A future synchronization must be separately authorized, use the canonical importer, validate hosted labels and named milestones first, and regenerate the GitHub issue map. Until then, the manifest and intake record remain non-authoritative planning material; all implementation evidence stays `not run`/`pending`.

## Lifecycle labels and Project status

Issue status labels are the canonical evidence-based lifecycle. Only one status label may be present:

| Issue status | Meaning | Project status mirror |
| --- | --- | --- |
| `status: backlog` | Captured but not fully scoped | Todo |
| `status: ready` | Acceptance, sources, dependencies, and risk are clear | Todo |
| `status: in-progress` | An assignee is actively working | In Progress |
| `status: review` | Implementation and evidence await independent review | In Progress or a dedicated In Review view |
| `status: verified` | Required checks and acceptance criteria pass | In Progress until integration |
| `status: blocked` | A reason and unblock condition are recorded | Todo or In Progress, preserving prior work stage |
| `status: done` | Reviewed, verified, and included in an authorized integration state | Done |

Project status is a scheduling and portfolio view, not a second approval system. Moving a card to Done does not close an issue or satisfy acceptance. Project priority and milestone fields should mirror the issue and GitHub milestone rather than introduce conflicting values. A maintainer reconciles any divergence during triage; evidence comments and acceptance checks on the issue remain authoritative.

Transitions are `backlog → ready → in-progress → review → verified → done`, with `blocked` available from any unfinished state. Record the evidence supporting each transition. Documentation alone cannot move implementation work to `done`.

## Pull requests and review

Every pull request links its issue and states scope, acceptance evidence, compatibility impact, sensitive areas, test results, and rollback/recovery. A pull request may cover one issue unless a maintainer explicitly records a multi-issue plan. PR merge status does not replace issue verification.

`CODEOWNERS` uses `@janssenkm` as the required primary fallback because `@OxEditor/maintainers` could not be verified. After the team is confirmed and granted appropriate access, a maintainer may add it while retaining a primary fallback. Require code-owner review through branch protection; the file alone does not enforce review.

Authors and authoring agents cannot approve their own work. Plugins, file I/O, security, packaging, public APIs, benchmark regressions, dependency/toolchain supply-chain changes, and releases require human approval. Automation must not change its own protections.

## Labels and synchronization

`.github/labels.yml` is the complete declarative manifest for [the label taxonomy](labels.md), including platform areas, automation, risk, compatibility, and onboarding labels. [The issue-driven policy](issue-driven.md) and [automation policy](automation.md) remain applicable.

Synchronization must be additive and deliberate: compare hosted labels with the manifest, review renames and deletions, and preserve issue associations. Do not delete or rename a label merely to make automation pass. Any taxonomy change updates the manifest, policy, forms, templates, automation, and affected records together. Record the synchronization run and unresolved differences; do not claim hosted parity from local YAML alone.

## Milestones

Each issue has one primary milestone. Milestone specifications live in `docs/milestones/` and define measurable gates, not completion claims. A milestone passes only after its acceptance evidence is linked from issues, required checks and independent reviews are complete, known limitations are explicit, and a human approves the gate. Platform results distinguish passed, failed, skipped, and not run; partial results are never all-platform green.

## Local archive rules

The `issues/native/` directory contains idempotent import manifests. The `issues/archive/` directory preserves historical local records. Neither is a parallel live source of truth.

Archiving is optional and requires explicit authorization. To create a local snapshot:

1. Export the authoritative GitHub issue, including number, title, URL, author, timestamps, primary milestone, labels, assignees, acceptance criteria, links, and relevant review/evidence history.
2. Store it under `issues/archive/` using the unpadded issue number and a short kebab-case title, for example `issues/archive/42-safe-save.md`.
3. Mark the snapshot with its export date and sanitized source references. State clearly that it is non-authoritative and link back to GitHub for current state.
4. Redact secrets, tokens, private email, personal data, and unsafe vulnerability details. Never archive credentials or signing material.
5. Validate links, identifier spelling, and preservation of capability IDs. Do not fabricate missing fields; mark them unavailable.
6. Preserve historical root-level records during migration; corrections belong on GitHub, and new snapshots require authorization.

Archive snapshots are immutable evidence. Corrections belong on GitHub; create a new snapshot only when authorized.

## Hosted activation checklist

Before declaring this governance active, verify:

- Issue forms and private security reporting render correctly.
- Hosted labels match `.github/labels.yml`.
- The primary milestone and milestone label agree on every active issue.
- Project views mirror issue metadata without creating a second source of truth.
- `CODEOWNERS` resolves to an account or team with repository write access.
- Branch protection requires checks and independent code-owner review.
- Security advisories are private and access is limited to appropriate maintainers.
- Any synchronization or archive operation has explicit authorization and an audit record.

This document does not authorize push, commit, hosted activation, or archive operations by itself; use the current approved delivery batch.
