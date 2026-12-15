## Summary

<!-- What changes, and which authoritative GitHub issue does it implement? -->

Closes #

Primary milestone: <!-- M0, M1, M2, M3, M4, or M5; must match the issue. -->

## Scope and compatibility

<!-- List capability IDs, source URLs, edition/version uncertainty, and deliberate platform deviations. Explain non-goals. -->

## Acceptance and issue evidence

<!-- Link the issue's acceptance criteria and show how each is satisfied. Do not replace issue evidence with this checklist. -->

- [ ] Issue scope, primary milestone, and acceptance criteria are unchanged, or an approved issue update is linked.
- [ ] Required status is `status: review`; Project status is only a mirror.

## Risk and sensitive areas

<!-- Mark plugins, file I/O, security, packaging, public APIs, benchmarks, dependencies, or release impact. These require human approval. -->

- Risk level: <!-- low / elevated / high -->
- Human approval required: <!-- yes/no with reason -->
- Sensitive labels applied: <!-- automation: human-review, risk: high, as applicable -->

## Test evidence

<!-- Record exact commands and pass/fail/skipped/not-run results. Never invent results or mark unrun checks as passed. -->

- [ ] `cargo +1.100.1 fmt --all -- --check`
- [ ] `cargo +1.100.1 clippy --workspace --all-targets --all-features -- -D warnings`
- [ ] `cargo +1.100.1 test --locked --workspace`
- [ ] `cargo +1.100.1 build --release --locked --workspace`
- [ ] GUI/platform tests, or explicit skip reason
- [ ] Large-file fixture/hash and performance conditions, if applicable
- [ ] Failure/cancellation and original-file preservation, if applicable
- [ ] Installed-artifact/update tests, if packaging changes

## Documentation

- [ ] Original docs/help updated as needed.
- [ ] Compatibility matrix updated with evidence, not assumptions.
- [ ] No proprietary code, prose, screenshots, icons, binaries, or headers included.
- [ ] No secrets, private email, credentials, or signing material included.

## Rollout and rollback

<!-- Describe recovery and data-safety implications. Rollback must not delete user documents. -->

## Review and automation

- [ ] Required independent review and checks are complete.
- [ ] Author has not self-approved.
- [ ] Human approval obtained for all sensitive areas.
- [ ] No unexplained generated files, dependency surprises, or lockfile changes.

`automation: candidate` is not merge approval. Auto-merge requires a separate low-risk policy evaluation, required checks/reviews, and an audit trail. CODEOWNERS review must be required by hosted branch rules; the file alone is not enforcement. This template does not authorize commits, pushes, publication, or archive operations.
