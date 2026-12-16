# Issue-driven delivery

## Source of truth

GitHub Issues in `OxEditor/oxeditor` are authoritative. Markdown records under `issues/native/` are idempotent import manifests; `issues/archive/` preserves historical local records. `docs/github-issue-map.md` maps stable local IDs to GitHub issue numbers. Do not create parallel local issue state after migration.

中文摘要：Issue是交付依据；远程创建、提交和同步都必须另行授权，不能为了流程擅自操作Git。

## Identifier numbering

Do not zero-pad document identifiers. Use `ISSUE-1`, `adr-1`, `CORE-1`, `UI-PLATFORM-1`, and corresponding files such as `issues/archive/1-m0-foundation.md` and `docs/architecture/adr/adr-1.md`. Preserve the numeric identity when renaming; do not reuse retired numbers.

中文摘要：文档编号不补0，例如 ISSUE-1、adr-1、CORE-1；重命名时保留数字身份，不回收废弃编号。

## Required issue content

Every issue includes:

- Type and area labels.
- Priority (`P0`–`P3`) and milestone.
- Problem, scope, and non-goals.
- Linked capability IDs and sanitized source references where compatibility is involved.
- Acceptance criteria with deterministic test IDs.
- Test evidence, or an explicit `not run`/`pending` state.
- Compatibility status and edition/version uncertainty.
- Risks, sensitive areas, and rollback/recovery notes.
- Dependencies and completion checklist.

A documentation-only change may not need code tests, but links, routes, and factual claims still require validation.

## Taxonomy

**Types:** `epic`, `feature`, `spike`, `design`, `bug`, `research`, `docs`, `chore`, `security`.

**Areas:** `core`, `large-file`, `ui`, `csv`, `search`, `encoding`, `plugins`, `a11y`, `platform`, `store`, `automation`.

**Priority:**

- `P0`: blocks a milestone gate or threatens data integrity/security.
- `P1`: required for the current milestone's core workflow.
- `P2`: important follow-up within the planned scope.
- `P3`: useful but deferrable.

See [labels.md](labels.md) for exact names.

## Workflow

```text
backlog → ready → in-progress → review → verified → done
              ↘ blocked
```

- **backlog:** captured but not fully scoped.
- **ready:** acceptance, sources, dependencies, and risk are clear.
- **in-progress:** an assignee is actively working.
- **review:** implementation and evidence await independent review.
- **verified:** required checks and acceptance criteria pass.
- **done:** reviewed, verified, and included in the authorized integration state.
- **blocked:** reason and unblock condition are recorded.

State changes must be supported by evidence. Creating documentation does not move an implementation issue to `done`.

## Branches, PRs, and commits

- Suggested branch: `<type>/<issue-number>-<short-kebab-summary>`.
- Suggested commit subject: `<type>(<area>): <imperative summary>`.
- Every behavior change links an issue and includes tests plus original docs updates.
- PRs state risk, compatibility impact, test evidence, docs, rollout/rollback, and sensitive areas.
- Do not commit unless the user explicitly requests it in the current task. This documentation batch authorizes no commits.
- The public remote is connected and SHA-256 push/clone was verified on 2026-12-15. Push only within an explicitly authorized batch.
- Resolve commits with the configured GitHub privacy/noreply identity; never guess or expose a private email.

## Definition of ready

- Scope and non-goals are explicit.
- Acceptance tests are deterministic and tied to capability IDs.
- Sources include retrieval date, edition, and uncertainty.
- Platform deviations and sensitive areas are identified.
- No unresolved dependency prevents a safe first increment.

## Definition of done

- Acceptance criteria pass with recorded commands and results.
- Required independent review and checks are complete.
- Docs/help and compatibility matrix match the implemented behavior.
- Failure, cancellation, and rollback paths are tested where relevant.
- No fabricated benchmark, version, approval, or platform result.
- Human approval exists for sensitive changes and releases.

## Compatibility changes

Keep matrix IDs stable. If a capability is split or renamed, record the migration in the issue and update dependent tests. Do not silently turn a vendor claim into an OxEditor guarantee. Deliberate cross-platform differences belong in `platform_deviation`.
