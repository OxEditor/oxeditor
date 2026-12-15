# Label taxonomy

Labels support issue-driven delivery. `.github/labels.yml` is the canonical local manifest and the labels are synchronized to the public GitHub repository.

中文摘要：标签体系统一管理类型、领域、状态和优先级；已同步到公开 GitHub 仓库。

## Types

| Label | Meaning |
| --- | --- |
| `type: epic` | Multi-issue outcome or milestone |
| `type: feature` | User-visible capability |
| `type: spike` | Time-boxed technical investigation or proof of concept |
| `type: design` | Architecture, API, UX, or interface design proposal |
| `type: bug` | Incorrect behavior or regression |
| `type: research` | Sourced investigation or verification |
| `type: docs` | Original documentation/help |
| `type: chore` | Maintenance without direct behavior change |
| `type: security` | Security/privacy/trust-boundary work |

## Areas

| Label | Meaning |
| --- | --- |
| `area: core` | Document model, selections, undo, commands |
| `area: large-file` | Disk-backed performance and memory |
| `area: ui` | GPUI views, menus, toolbars, layouts |
| `area: csv` | Delimited parsing and data workflows |
| `area: search` | Find/replace, regex, results |
| `area: encoding` | Codecs, BOM, newlines, normalization |
| `area: plugins` | SDK, manifests, isolation, lifecycle |
| `area: a11y` | Accessibility and assistive technology |
| `area: platform` | Windows/Linux/macOS behavior |
| `area: store` | MSIX/Store/AppImage/Snap delivery |
| `area: automation` | CI, policy, review and merge automation |

## Workflow states

Use one state label at a time: `status: backlog`, `status: ready`, `status: in-progress`, `status: review`, `status: verified`, `status: done`, or `status: blocked`.

## Priority and milestones

- `priority: P0`: milestone blocker or data-integrity/security threat.
- `priority: P1`: required core workflow for the milestone.
- `priority: P2`: important planned follow-up.
- `priority: P3`: deferrable improvement.
- Milestones: `M0` through `M5`, matching `docs/milestones/`.

## Automation and risk markers

| Label | Meaning |
| --- | --- |
| `automation: candidate` | Potentially low-risk; not merge approval |
| `automation: human-review` | Human approval required |
| `risk: high` | Elevated data/security/platform risk |
| `compatibility: planned` | Capability planned; no implementation claim |
| `compatibility: verified` | Acceptance evidence reviewed and passing |
| `compatibility: deviation` | Deliberate difference requiring documentation |
| `good first issue` | Bounded onboarding work with clear acceptance |

`automation: candidate` never bypasses required checks, independent review, or policy evaluation. Plugin, file-I/O, security, packaging, public-API, benchmark-regression, and release changes must carry `automation: human-review`.

## Rules

- Use kebab-case values after the namespace.
- Do not encode version numbers, people, or temporary branches in labels.
- Apply one type, at least one area, one state, one priority, and one milestone to active work.
- Keep state and compatibility labels evidence-based.
- Renames require updating issue forms, templates, automation policy, and existing records together.
