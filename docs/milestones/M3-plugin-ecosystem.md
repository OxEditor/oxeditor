# M3 — Plugin Ecosystem & Hardening

## Purpose

M3 delivers an original, versioned Rust plugin SDK with explicit capabilities and process isolation. The safety promise is containment: failing or malicious plugins must not corrupt host documents, hang the interface, or gain undeclared access. This is an acceptance specification, not a completion report. Current status: **planned**.

中文摘要：M3提供原创Rust插件SDK与进程隔离；崩溃、超时、越权和恶意交易必须被遏制，不能损害宿主文档或界面。

## Entry conditions and authority

- M1 document integrity and M2 command/workflow contracts have reviewed evidence.
- Plugin work has exactly one primary milestone, normally `M3`, and links `PLUGIN-1`, `PLUGIN-2`, or a new stable capability ID.
- GitHub Issues hold scope, acceptance, and evidence. Project status does not certify safety.
- Plugin protocol, sandbox, file I/O, security, and public API changes require human approval.

## Scope

- Versioned plugin manifest and SDK with declared metadata, entry points, and minimum host version.
- Explicit capabilities for document access, commands, UI contributions, settings, and other approved resources.
- Out-of-process plugin host with lifecycle management, discovery, load, enable, disable, and unload.
- Validated document transactions and bounded message sizes, queues, memory, and execution time.
- Deterministic test kit, malicious-input fixtures, SDK examples, and original author documentation.
- Safe failure, upgrade, removal, and recovery behavior without privileged installation by default.

M3 does not load vendor Windows C++ DLL plugins, SDK headers, binaries, or proprietary modules, and does not claim Reference Editor binary compatibility or JavaScript/VBScript runtime parity.

## Measurable acceptance gates

### Manifest, permissions, and lifecycle

- Manifest tests accept valid versioned manifests and reject malformed metadata, unsupported versions, duplicate identities, and invalid entry points with actionable errors.
- Every declared capability has an allow test and a deny test when permission is absent or revoked. Denied operations have no side effects.
- `PLUGIN-1` tests load, enable, disable, and unload while verifying host document bytes and editor state remain unchanged except for explicitly accepted transactions.
- Upgrade and removal tests cover incompatible versions, stale processes, repeated install, cancelled install, and cleanup. Failed updates preserve the last working plugin or disable it safely.
- SDK public API review records semantic-versioning and deprecation rules. The pinned example plugins compile and run against the released SDK surface.

### Isolation and resource limits

- `PLUGIN-2` tests process crash, panic, exit, malformed message, oversized message, unexpected file access, and permission escalation attempts.
- An unresponsive plugin is terminated by a watchdog within a documented default bound of 5 seconds after timeout detection, and the host remains usable. Any threshold change requires human review.
- Plugin memory and IPC queue limits are documented and tested. Exceeding a limit rejects or terminates the plugin without terminating the editor or losing accepted host edits.
- No plugin receives unrestricted host document or filesystem access. Document edits arrive as validated transactions; stale revisions, invalid UTF-8 boundaries, oversized batches, and conflicting edits are rejected atomically.
- Malicious fixtures demonstrate that a compromised plugin cannot modify files outside granted capabilities, read secrets, alter host protections, or execute undeclared native operations.
- Host UI input and scrolling remain responsive during plugin failure. Automated timing tests use a documented fixture and threshold; manual smoke evidence supplements rather than replaces them.

### Developer experience and operations

- A clean checkout can build the SDK, test kit, host, and at least two original example plugins using pinned dependencies.
- Examples cover a safe command, a document transformation, a denied capability, a crash, and a timeout.
- Author docs explain manifest fields, capabilities, lifecycle, timeout/error reporting, testing, compatibility policy, and removal.
- Diagnostics identify the plugin and failure without leaking secrets, private paths, or document contents.
- Plugin disable/recovery instructions work from a supported host interface even when the plugin UI is unresponsive.

## Verification and platform evidence

Run the repository's required formatting, lint, locked workspace tests, and locked release build. Add deterministic host/plugin integration tests and fuzz or property tests for manifest and IPC parsing. Repeat lifecycle, denial, crash, timeout, and document-integrity tests on Windows, Linux, and macOS. Record platform-specific process and sandbox mechanisms; skipped or not-run platforms are not passes.

Fuzz/property runs record seed corpus, tool version, iteration count, duration, and failures. Every crash or timeout failure is linked to a regression test. Performance claims include hardware, build profile, fixture identity, cache state, and sample counts.

## Exit gate

M3 passes only when all of the following are evidenced:

1. Every in-scope capability ID has reviewed, passing acceptance evidence on Windows, Linux, and macOS.
2. All declared capabilities pass both allow and deny tests, and no unresolved isolation or privilege-escalation finding remains.
3. Crash, panic, timeout, malformed IPC, resource exhaustion, stale transaction, upgrade, and removal tests pass with no host document corruption.
4. At least two original example plugins build and run from a clean checkout, and author/test-kit documentation validates.
5. No open P0 issue remains, and every required P1 plugin workflow is done. Scope changes require human approval and explicit deviation records.
6. Required checks, independent security review, and human approval for plugin/API/sandbox changes are complete.
7. A human milestone review links evidence, residual risks, supported platforms, and recovery procedures.
