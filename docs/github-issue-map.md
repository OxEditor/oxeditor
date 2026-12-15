# GitHub Issue map

Generated from `issues/native/*.json`. GitHub Issues are authoritative; local IDs are stable migration keys.

| Local ID | GitHub Issue | Milestone | Title |
| --- | --- | --- | --- |
| ISSUE-1 | [#1](https://github.com/OxEditor/oxeditor/issues/1) | M0 — Foundation & Governance | M0 foundation and evidence baseline |
| ISSUE-2 | [#2](https://github.com/OxEditor/oxeditor/issues/2) | M1 — Large-File Core | M1 document core and 1 GB vertical slice |
| ISSUE-3 | [#3](https://github.com/OxEditor/oxeditor/issues/3) | M0 — Foundation & Governance | Compatibility research and evidence baseline |
| ISSUE-4 | [#4](https://github.com/OxEditor/oxeditor/issues/4) | M0 — Foundation & Governance | Host-native UI conformance across Windows, Linux, and macOS |
| GOV-1 | [#5](https://github.com/OxEditor/oxeditor/issues/5) | M0 — Foundation & Governance | Register and install the OxEditor organization GitHub App |
| GOV-2 | [#6](https://github.com/OxEditor/oxeditor/issues/6) | M0 — Foundation & Governance | Migrate local governance to GitHub-native Issues, labels, milestones, and Project |
| GOV-3 | [#7](https://github.com/OxEditor/oxeditor/issues/7) | M0 — Foundation & Governance | Complete full-workspace CI/CD and platform-isolated quality gates |
| GOV-4 | [#8](https://github.com/OxEditor/oxeditor/issues/8) | M0 — Foundation & Governance | Enforce context-isolated local Author and Reviewer agents |
| GOV-5 | [#9](https://github.com/OxEditor/oxeditor/issues/9) | M0 — Foundation & Governance | Configure main ruleset, CODEOWNERS, required checks, and controlled auto-merge |
| GOV-6 | [#10](https://github.com/OxEditor/oxeditor/issues/10) | M4 — Cross-Platform Distribution | Automate per-platform release artifacts and manifests |
| GOV-7 | [#11](https://github.com/OxEditor/oxeditor/issues/11) | M0 — Foundation & Governance | Import existing implementation in buildable issue-linked batches |
| REVIEW-1 | [#12](https://github.com/OxEditor/oxeditor/issues/12) | M1 — Large-File Core | Prevent same-length external edits with restored mtime from bypassing conflict detection |
| REVIEW-2 | [#13](https://github.com/OxEditor/oxeditor/issues/13) | M1 — Large-File Core | Eliminate metadata-check to read TOCTOU in FileSource |
| REVIEW-3 | [#14](https://github.com/OxEditor/oxeditor/issues/14) | M1 — Large-File Core | Close final preflight-to-replacement race |
| REVIEW-4 | [#15](https://github.com/OxEditor/oxeditor/issues/15) | M1 — Large-File Core | Reject non-regular input paths before blocking open |
| REVIEW-5 | [#16](https://github.com/OxEditor/oxeditor/issues/16) | M1 — Large-File Core | Compare structured OS file identity instead of path strings |
| REVIEW-6 | [#17](https://github.com/OxEditor/oxeditor/issues/17) | M1 — Large-File Core | Refresh document origin after low-level save APIs |
| REVIEW-7 | [#18](https://github.com/OxEditor/oxeditor/issues/18) | M1 — Large-File Core | Return typed committed-but-not-durable save outcome |
| REVIEW-8 | [#19](https://github.com/OxEditor/oxeditor/issues/19) | M1 — Large-File Core | Apply permissions before the final file sync |
| REVIEW-9 | [#20](https://github.com/OxEditor/oxeditor/issues/20) | M1 — Large-File Core | Preserve persist error kind and source chain |
| REVIEW-10 | [#21](https://github.com/OxEditor/oxeditor/issues/21) | M1 — Large-File Core | Correct cross-chunk invalid UTF-8 byte offsets |
| REVIEW-11 | [#22](https://github.com/OxEditor/oxeditor/issues/22) | M1 — Large-File Core | Bound undo metadata, redo storage, and no-op transactions |
| REVIEW-12 | [#23](https://github.com/OxEditor/oxeditor/issues/23) | M1 — Large-File Core | Replace quadratic undo trimming with a deque |
| REVIEW-13 | [#24](https://github.com/OxEditor/oxeditor/issues/24) | M1 — Large-File Core | Remove quadratic piece-table edit and read paths |
| REVIEW-14 | [#25](https://github.com/OxEditor/oxeditor/issues/25) | M1 — Large-File Core | Use checked arithmetic for document offsets and lengths |
| REVIEW-15 | [#26](https://github.com/OxEditor/oxeditor/issues/26) | M1 — Large-File Core | Guarantee valid UTF-8 in generated fixtures for every byte count |
| REVIEW-16 | [#27](https://github.com/OxEditor/oxeditor/issues/27) | M1 — Large-File Core | Reject stale line indexes inside line_col |
| REVIEW-17 | [#28](https://github.com/OxEditor/oxeditor/issues/28) | M1 — Large-File Core | Propagate newline detection read failures |
| REVIEW-18 | [#29](https://github.com/OxEditor/oxeditor/issues/29) | M1 — Large-File Core | Add cooperative cancellation to open, index, stream, and save |
| REVIEW-19 | [#30](https://github.com/OxEditor/oxeditor/issues/30) | M1 — Large-File Core | Bound public document materialization APIs |
| REVIEW-20 | [#31](https://github.com/OxEditor/oxeditor/issues/31) | M2 — Professional Workflows | Make keybinding grammar unambiguous |
| REVIEW-21 | [#32](https://github.com/OxEditor/oxeditor/issues/32) | M2 — Professional Workflows | Define deterministic keymap precedence and chord conflict handling |
| REVIEW-22 | [#33](https://github.com/OxEditor/oxeditor/issues/33) | M0 — Foundation & Governance | Align CI with the documented full quality and governance gate |
| REVIEW-23 | [#34](https://github.com/OxEditor/oxeditor/issues/34) | M0 — Foundation & Governance | Make GUI smoke test prove readiness instead of timeout |
| REVIEW-24 | [#35](https://github.com/OxEditor/oxeditor/issues/35) | M0 — Foundation & Governance | Resolve UI-PLATFORM capability ID collision |
| REVIEW-25 | [#36](https://github.com/OxEditor/oxeditor/issues/36) | M1 — Large-File Core | Define Save As overwrite and conflict policy |
| REVIEW-26 | [#37](https://github.com/OxEditor/oxeditor/issues/37) | M1 — Large-File Core | Cover every atomic-save failure stage |
| REVIEW-27 | [#38](https://github.com/OxEditor/oxeditor/issues/38) | M1 — Large-File Core | Add Windows save-semantics and edited 1 GB benchmark coverage |
| REVIEW-28 | [#39](https://github.com/OxEditor/oxeditor/issues/39) | M1 — Large-File Core | Handle non-UTF-8 Unix paths in xtask |
| REVIEW-29 | [#40](https://github.com/OxEditor/oxeditor/issues/40) | M0 — Foundation & Governance | Update ADR 1 implementation status |
| REVIEW-30 | [#41](https://github.com/OxEditor/oxeditor/issues/41) | M1 — Large-File Core | Add incremental or cancellable line-index maintenance |
| REVIEW-31 | [#42](https://github.com/OxEditor/oxeditor/issues/42) | M2 — Professional Workflows | Add asynchronous command dispatch and panic containment |
