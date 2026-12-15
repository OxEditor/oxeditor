# Local Author/Reviewer isolation

`scripts/agents/` runs Author and Reviewer as independent local processes. It is an orchestration harness, not a hosted workflow or an approval authority. It does not modify workflows, GitHub settings, branch protections, or repository policy.

## Trust boundaries

| Concern | Author | Reviewer |
| --- | --- | --- |
| Process | Own runner process under its own bubblewrap sandbox | Different runner process under a different bubblewrap sandbox |
| Worktree | Temporary detached git worktree, mounted read-write | Different temporary detached worktree, mounted read-only |
| Prompt | `author/prompt.md`, rendered from the Author template and issue context | `reviewer/prompt.md`, rendered from the Reviewer template and issue/PR/diff/CI context |
| Transcript | `author/transcript.txt` | `reviewer/transcript.txt`; never mounted with Author |
| Model environment | `AGENT_AUTHOR_MODEL_KEY` is copied to `ANTHROPIC_API_KEY` in the child only | `AGENT_REVIEWER_MODEL_KEY` is copied to `ANTHROPIC_API_KEY` in the child only |
| GitHub credential | Held only by the Author broker process | Held only by the Reviewer broker process |
| Filesystem changes | Host validates and applies a unified diff | No model-driven writes; host may apply the PR diff to its temporary worktree |
| GitHub operations | Read issue; create PR | Read PR/diff/CI; submit `COMMENT` or `REQUEST_CHANGES` |
| Forbidden operations | Review, approve, merge, push from the model, change protections | Edit, approve, merge, push, change protections |

Both runners use an explicit environment allowlist from `policy.json`. `GH_TOKEN`, `GITHUB_TOKEN`, and the role-specific credential source variables are not passed to either runner. The host replaces environment contents rather than inheriting the caller's environment.

The default model runner is the local Claude Code CLI in tool-free print mode: no Bash, Edit, Write, Read, MCP, plugins, user/project settings, hooks, or session persistence. The Author returns a patch; the host alone applies it. The Reviewer returns JSON; the host alone submits it. `policy.json` defaults to `claude-opus-5-5` with `high` effort.

## GitHub broker

A separate `broker.py` process listens on a mode-0600 Unix socket in the role's private run directory. It checks the peer UID and accepts only fixed operations:

- Author: `issue_view`, `pr_create`.
- Reviewer: `pr_view`, `pr_diff`, `checks_view`, `review_submit`.

Arguments are constructed by the broker, not accepted as arbitrary `gh` commands. There is no generic `gh api` operation. Review submission accepts only `COMMENT` or `REQUEST_CHANGES`; automated approval is intentionally unavailable. The broker redacts recognized credential patterns and exact token values from responses. The socket never carries a token.

In live mode the caller must provide `GH_TOKEN` or `GITHUB_TOKEN` to the host. Use separate short-lived, least-privilege credentials for Author and Reviewer invocations where possible. A GitHub token with pull-request write permission may itself be capable of reviewing, so the broker allowlist, not token scope alone, enforces the role boundary. The model environment never receives that token.

## Filesystem and patch policy

Each run creates a mode-0700 directory under the system temporary directory, outside the checkout. It contains separate role directories, scratch space, prompt, transcript, broker socket, review result when applicable, and `audit.jsonl`. Temporary worktrees are removed on success and failure. Run artifacts are retained for inspection and should be deleted according to local data-retention practice.

Bubblewrap mounts only system runtime paths, the harness directory, the current role directory, and that role's worktree. It drops capabilities and uses user/PID/IPC/UTS namespaces. The primary checkout and the other role's run directory are not mounted. Reviewer's worktree bind is read-only; its scratch directory remains writable for test observations. Author's worktree bind is read-write.

Before applying an Author patch, the host rejects binary and symlink patches, malformed paths, `.git` paths, traversal, and protected paths. Defaults protect workflow files, GitHub scripts/CODEOWNERS, this harness's policy, and governance policy. Review diffs are applied only to the disposable Reviewer worktree after the same path-safety checks.

Publication is opt-in with `author.sh --publish`. The host, not the model, commits the validated worktree, pushes only to an `agent/...` branch, and asks the broker to create the PR. Without `--publish`, changes remain in the disposable worktree long enough to be inspected and are then removed with that worktree. Reviewer submission is likewise opt-in with `reviewer.sh --post`.

## Credentials and audit records

Model credentials are read from the caller's environment and used only in the child process environment. They are never placed in policy files, prompts, transcripts, audit records, commits, PR bodies, or GitHub comments. Role-specific source variables must be distinct. The strict `--bare` runner configuration requires API-key authentication and does not read OAuth profiles or keychain credentials.

Audit records contain timestamps, role, run ID, process IDs, operation names, allow/deny decisions, exit codes, paths, and transcript hashes. They do not contain environment values, prompt bodies, diffs, model output, or token values. Transcripts redact exact model/GitHub credential values and common token patterns before being written. Raw runner stdout/stderr captures are deleted after redaction. As with any model output, retained transcripts can still contain sensitive repository content and must be treated as private.

## Fail-closed behavior

The harness exits nonzero before running a model when policy validation, required commands, bubblewrap, a valid git base, a model credential, or live GitHub authentication is absent. It also fails on runner errors/timeouts, oversized context or output, invalid patch/review schemas, denied paths, or failed mock isolation probes. GitHub failures block publication/submission. Worktree cleanup is attempted in `finally`; a cleanup failure is audited.

## Local use

From the repository root, with role credentials already exported locally:

```bash
scripts/agents/author.sh \
  --checkout "$PWD" --github-repo OWNER/REPO \
  --issue 1 --base main --head agent/issue-1 --publish

scripts/agents/reviewer.sh \
  --checkout "$PWD" --github-repo OWNER/REPO \
  --pr 1 --post
```

`--publish` and `--post` are the only remote-changing options. Running the scripts without them performs local work only. The repository currently has no configured remote; these live commands are unverified until an authorized remote and credentials exist.

## Mock verification

```bash
scripts/agents/test-isolation.sh
```

The mock test creates and destroys its own temporary git repository. It uses no network, real model, GitHub token, or project commit. It proves distinct runner PIDs, worktrees, prompts, transcripts, and environment allowlists; Author-only context exclusion; read-only Reviewer worktree; inaccessible sibling transcripts; denied cross-role broker operations; credential redaction; fail-closed policy/credential handling; and worktree cleanup.

## Limitations

This is a local same-user isolation boundary, not a hostile-code sandbox or a replacement for GitHub branch protection. Bubblewrap and the host share the caller's UID. The trusted model runner retains network access for the model API, although it has no tools and no GitHub credential; network-level egress filtering is not implemented. Do not substitute an untrusted or tool-enabled runner. Repository source in each worktree is necessarily visible to that role, and the Reviewer receives the PR diff. Human review and repository protections remain mandatory for sensitive changes.
