# M2–M5 implementation intake

## Authority and status

This document explains the idempotent implementation intake in [`issues/native/m2-m5-implementation.json`](../../issues/native/m2-m5-implementation.json). It is planning and governance material, not a second issue tracker and not evidence that any capability is implemented.

GitHub Issues remain authoritative under [GitHub-native governance](github-native.md). The manifest contains **30 planned child issues**: 13 for M2, 6 for M3, 6 for M4, and 5 for M5. No hosted issues were created, updated, closed, approved, or merged for this intake. The generated GitHub issue map is intentionally unchanged until an authorized synchronization assigns hosted issue numbers.

中文摘要：本文件只说明30个M2至M5计划子Issue的导入清单、去重边界和依赖顺序；GitHub Issues仍是权威记录，未创建远程Issue，也未声称实现、验证或审批。

All implementation `Test Evidence` sections are marked `Not run (pending)`. Local validation of this document and manifest proves only structure, metadata, and links; it does not satisfy implementation acceptance criteria.

## Audit basis and duplicate boundary

The audit used the compatibility matrix, the M2–M5 milestone specifications, all existing native manifests, and the hosted OxEditor issue/PR inventory retrieved on 2026-12-15. The hosted inventory contained issues #1 through #45; #45 was a closed triage-workflow validation issue. Open PRs #43, #44, and #46 did not introduce additional M2–M5 implementation issues.

The intake deliberately does **not** duplicate these existing responsibilities:

| Existing issue | Preserved responsibility |
| --- | --- |
| #2 | M1 document core, large-file safety, and the 1 GB vertical slice |
| #4 | Host-native UI profiles, high contrast, DPI, input, and accessibility baseline |
| #10 / GOV-6 | Generation of per-platform release artifacts, checksums, license inventories, manifests, and release automation |
| #31 | Unambiguous keybinding grammar |
| #32 | Deterministic keymap precedence and chord conflict handling |
| #42 | Asynchronous command dispatch and panic containment |
| REVIEW-1 through REVIEW-31 / #12 through #42 | Existing review findings and their assigned milestones |

The new issues consume those contracts. `M2-KEYMAPS` depends on #31 and #32 rather than redefining parsing or precedence. `M2-COMMAND-UI` and `M2-WORKSPACE` depend on #4 and add workflow-specific host-native, high-contrast, DPI, and accessibility acceptance without redefining the platform baseline. #10/GOV-6 owns artifact/checksum/license/manifest generation and release workflow implementation; `M4-ARTIFACT-EVIDENCE` owns independent validation of those generated outputs and their evidence.

## Stable keys and milestone allocation

Keys are stable import markers, not GitHub issue numbers. Numeric suffixes are not zero-padded. Each record has exactly one type, at least one area, one priority, one status, one named primary milestone, canonical body sections, explicit dependencies, capability IDs where applicable, and sensitive-area metadata.

| Milestone | Stable key | Implementable outcome |
| --- | --- | --- |
| M2 | `M2-CSV-CORE` | Streaming delimited detection and protected headings (`CSV-1`, `CSV-2`) |
| M2 | `M2-CSV-OPS` | Cell selection, sort/filter, and row/column operations (`CSV-3`) |
| M2 | `M2-CSV-TRANSFORM` | Conversion, join, pivot, AutoFill, and Flash Fill (`CSV-4`, `CSV-5`) |
| M2 | `M2-ENCODING` | Explicit normalization and encoded-text conversion (`ENC-3`) |
| M2 | `M2-FIND-MODES` | Find modes and Unicode regex replacement (`FIND-1`, `FIND-2`) |
| M2 | `M2-FIND-FILES` | Confined cross-file replacement and failure isolation (`FIND-3`) |
| M2 | `M2-COMPARE` | Comparison, synchronized scroll, rescan, and report (`COMPARE-1`) |
| M2 | `M2-WORKSPACE` | Workspace restore, tabs/groups/splits/projects/symbols (`WORKSPACE-1`, `WORKSPACE-2`) |
| M2 | `M2-COMMAND-UI` | Shared command taxonomy, menus, and toolbars (`UI-1`, `UI-2`) |
| M2 | `M2-CUSTOMIZATION` | Menu, layout, and status customization (`UI-3` through `UI-5`) |
| M2 | `M2-KEYMAPS` | Default/context/custom shortcut coverage (`KEY-1` through `KEY-3`) |
| M2 | `M2-MACROS` | Original command record/replay (`MACRO-1`) |
| M2 | `M2-GATE` | Human M2 evidence and milestone decision |
| M3 | `M3-PLUGIN-DESIGN` | Accepted manifest, capability, transaction, and IPC design |
| M3 | `M3-PLUGIN-SDK` | Versioned Rust SDK and manifest validation (`PLUGIN-1`) |
| M3 | `M3-PLUGIN-HOST` | Out-of-process discovery and lifecycle (`PLUGIN-1`) |
| M3 | `M3-PLUGIN-SANDBOX` | Capability enforcement, isolation, and resource limits (`PLUGIN-2`) |
| M3 | `M3-PLUGIN-TESTKIT` | Deterministic kit, fuzz corpus, examples, and author docs |
| M3 | `M3-GATE` | Independent security review and human M3 decision |
| M4 | `M4-ARTIFACT-EVIDENCE` | Independent validation of #10/GOV-6-generated provenance, SBOM/licenses, checksums, and release evidence |
| M4 | `M4-WINDOWS-CHANNEL` | MSIX package and installed-artifact acceptance (`PLATFORM-1`) |
| M4 | `M4-LINUX-APPIMAGE` | AppImage package and installed-artifact acceptance (`PLATFORM-2`) |
| M4 | `M4-LINUX-SNAP` | Strict Snap confinement and channel recovery (`PLATFORM-2`) |
| M4 | `M4-MACOS-CHANNEL` | Sandboxed app bundle, scoped access, signing/notarization evidence (`PLATFORM-3`) |
| M4 | `M4-GATE` | Human supported-channel and release-evidence decision |
| M5 | `M5-RELEASE-CANDIDATE` | Immutable exact-candidate and evidence manifest |
| M5 | `M5-BEHAVIOR-PERFORMANCE` | Candidate-specific M1–M3 behavior, codec/BOM preservation, and benchmarks |
| M5 | `M5-SECURITY-SUPPLY-CHAIN` | Candidate security, privacy, licensing, and supply-chain audit |
| M5 | `M5-DOCS-CLEANROOM` | Candidate docs, accessibility, matrix, and clean-room audit |
| M5 | `M5-RELEASE-DECISION` | Human certification decision and operations handoff |

## Dependency and readiness rules

- All M2 implementation issues begin as `status: backlog` while substantive predecessor #2 is unfinished. A maintainer moves an issue to `ready` only after its own dependencies and the definition of ready are satisfied; all milestone gates also begin as `backlog`.
- M2 depends on reviewed M1 evidence from #2. `M2-FIND-FILES`, `M2-COMPARE`, `M2-WORKSPACE`, `M2-COMMAND-UI`, and `M2-MACROS` consume #42 rather than implementing dispatch again. `M2-COMMAND-UI` and `M2-WORKSPACE` also consume #4 for host-native/high-contrast/DPI/accessibility acceptance.
- M3 starts only after M2 evidence is reviewed. Design precedes SDK, host, and sandbox work. The test kit integrates all three, and the M3 gate requires independent security review.
- M4 consumes #10 and M3 evidence. #10/GOV-6 generates artifacts, checksums, license inventories, manifests, and release automation; `M4-ARTIFACT-EVIDENCE` independently validates those outputs. Channel issues own platform-specific package definitions and installed-artifact acceptance. AppImage and Snap remain separate because confinement and recovery evidence differ.
- M5 freezes one exact authorized candidate after M1–M4 evidence is reviewed. Behavior, security, and documentation audits must all reference that same commit and artifact hashes. The final decision requires a human release owner and does not authorize publication, Store submission, signing, or announcement.

## Sensitive work and evidence policy

Plugin protocol/API/sandbox work, file I/O, document-integrity changes, packaging, supply-chain changes, benchmark thresholds, and release decisions carry `automation: human-review`; elevated-risk records also carry `risk: high`. These labels do not constitute approval.

Every issue retains the canonical sections from [the issue template](issue-template.md). Closure requires deterministic acceptance evidence, platform-specific passed/failed/skipped/not-run results, original documentation updates, compatibility-matrix reconciliation, and independent review. Unavailable GUI, accessibility, platform, signing, or Store checks remain skipped or not run and block any claim that requires them.

## Authorized future synchronization

A future authorized maintainer may validate the manifest with:

```sh
python3 -I - <<'PY'
import runpy
from pathlib import Path
module = runpy.run_path('scripts/github/github_app.py')
loader = module['load_issue_files']
records = loader(Path('issues/native').resolve())
print(f'validated {len(records)} native issue records')
PY
```

A dry-run synchronization additionally requires authorized credentials and hosted label/milestone access. This intake did not run a hosted synchronization. After synchronization, regenerate `docs/github-issue-map.md` with the repository synchronizer rather than editing it manually.
