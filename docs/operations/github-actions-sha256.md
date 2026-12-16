# GitHub Actions with a SHA-256 repository

## Verified scope

The public repository uses SHA-256 Git object IDs. An authorized push and a fresh clone were verified on 2026-12-15. Hosted CI is a separate compatibility surface and must not be inferred from those results.

The first hosted pull-request run failed before compilation because the default pull-request checkout tried to fetch `refs/pull/<number>/merge`, which GitHub did not expose for this repository. A second attempt supplied the 64-character head ID directly, but `actions/checkout` v4 treated it as a branch name because it only recognizes 40-character commit IDs. A third branch-based attempt reached Git but failed with `mismatched algorithms: client sha1; server sha256` because checkout's `git init` defaulted to SHA-1. No Rust test or build ran in these attempts.

## Current CI behavior

Both CI and Release set `GIT_CONFIG_COUNT=1`, `GIT_CONFIG_KEY_0=init.defaultObjectFormat`, and `GIT_CONFIG_VALUE_0=sha256` so checkout initializes a compatible repository even with its temporary HOME.

`.github/workflows/ci.yml` checks out the proposed head branch (including the fork repository when applicable) with persisted credentials disabled. Every job then verifies that `git rev-parse HEAD` exactly equals the SHA from the triggering event. A branch race therefore fails closed instead of testing an unexpected commit. Push and manual runs use their triggering ref with the same exact-commit assertion.

Consequences:

- A green PR run proves the proposed head passed the listed checks.
- It does not prove the head passes when combined with a newer base.
- `merge_group` is not enabled until a real merge-queue run is verified.
- Release checkout of an exact tag remains subject to a real release run; tag support is not claimed in advance.

Do not describe this workaround as full GitHub Actions SHA-256 support. Preserve the failed run and this limitation until GitHub exposes and validates the missing merge refs.

## Acceptance evidence to collect

1. Open a PR and confirm every CI job initializes a SHA-256 checkout, selects the proposed branch, and verifies the exact event SHA before running tools.
2. Record required-check success or failure from the hosted run, not from local tests.
3. Verify Linux, Windows, and macOS results independently.
4. Test a tagged release only after explicit release authorization.
5. Revisit merge-ref and merge-queue support with a controlled test before enabling either.
