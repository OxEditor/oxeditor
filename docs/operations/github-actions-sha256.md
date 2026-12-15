# GitHub Actions with a SHA-256 repository

## Verified scope

The public repository uses SHA-256 Git object IDs. An authorized push and a fresh clone were verified on 2026-12-15. Hosted CI is a separate compatibility surface and must not be inferred from those results.

The first hosted pull-request run failed before compilation because the default pull-request checkout tried to fetch `refs/pull/<number>/merge`, which GitHub did not expose for this repository. No Rust test or build ran in that attempt.

## Current CI behavior

`.github/workflows/ci.yml` explicitly checks out `github.event.pull_request.head.sha` for pull requests. This tests the exact proposed head commit without executing the synthetic merge ref. Push and manual runs use `github.sha`.

Consequences:

- A green PR run proves the proposed head passed the listed checks.
- It does not prove the head passes when combined with a newer base.
- `merge_group` is not enabled until a real merge-queue run is verified.
- Release checkout of an exact tag remains subject to a real release run; tag support is not claimed in advance.

Do not describe this workaround as full GitHub Actions SHA-256 support. Preserve the failed run and this limitation until GitHub exposes and validates the missing merge refs.

## Acceptance evidence to collect

1. Open a PR and confirm every CI job checks out the requested head SHA.
2. Record required-check success or failure from the hosted run, not from local tests.
3. Verify Linux, Windows, and macOS results independently.
4. Test a tagged release only after explicit release authorization.
5. Revisit merge-ref and merge-queue support with a controlled test before enabling either.
