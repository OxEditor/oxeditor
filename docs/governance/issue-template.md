# Issue template

GitHub Issues are authoritative. Every new issue must use the following structure and keep section headings even when a section says `None`.

```markdown
<!-- oxeditor-issue: STABLE-ID -->

## Summary

One paragraph describing the problem, decision, or deliverable.

## Context

- Source references: `SRC-REF-*`, `SRC-TECH-*`, code paths, or `None`
- Verification status: `documented`, `observed`, `unverified`, or `not applicable`
- Related issues/capabilities: links or stable IDs

## Scope

### In scope

- 

### Out of scope

- 

## Acceptance Criteria

- [ ] Deterministic, testable condition with a stable test ID where applicable.
- [ ] Platform, performance, safety, or documentation evidence required for closure.

## Test Evidence

Record commands, platform, fixture/hash, result, and exclusions. Use `Not run` when evidence does not exist.

## Risks / Rollback

Describe data safety, security, compatibility, platform, and recovery impact. Use `None known` only after review.

## References

- Issue:
- Capability ID:
- ADR/design/spike:
- Sanitized source reference:
```

## Rules

- Do not zero-pad identifiers: use `ISSUE-1`, `REVIEW-1`, `adr-1`, `CORE-1`.
- Do not include reference-vendor names, domains, private credentials, personal email, or proprietary text.
- Use exactly one type, one primary milestone, one priority, one status, and at least one area label.
- `Spike` issues must be time-boxed and produce a decision or evidence artifact.
- `Design` issues must record alternatives, trade-offs, and an acceptance decision.
- `Test Evidence` must distinguish `passed`, `failed`, `skipped`, and `not run`.
- An issue is not `done` until acceptance evidence and independent review are recorded.

中文摘要：Issue 必须使用固定章节、稳定编号和脱敏来源；验收条件可测试，证据如实记录，未运行不得写成通过。
