# ADR 2: Process-isolated plugins

- **Status:** accepted for planned M3 architecture; implementation pending
- **Date:** 2026-12-15
- **Scope:** plugin execution, capabilities, and host trust boundary

## Context

Reference Editor native plugins are Windows C++ DLLs with exported interfaces; its scriptable macros use JavaScript/VBScript. OxEditor will not copy or load proprietary plugin binaries and will not claim binary compatibility.

An in-process native plugin model would let a failing or malicious extension corrupt documents, access process memory, or hang the UI. OxEditor needs an original extension ecosystem with explicit permissions and containment.

Sources:

- SRC-REF-20
- SRC-REF-21
- SRC-REF-08

## Decision

Use an original, **versioned Rust SDK and process-isolated host protocol**.

- Each plugin runs in a separate process with a versioned manifest and protocol handshake.
- Manifests request narrowly scoped capabilities; the host grants only approved permissions.
- Plugins submit proposed document transactions; the host validates revisions, ranges, and invariants before applying them.
- The host enforces startup, request, and shutdown timeouts.
- Crashes, panics, malformed messages, and resource abuse are contained and reported.
- Plugin UI is limited to host-mediated surfaces; plugins cannot directly own the document model.
- Record/replay macros and broader host APIs are separate deliverables, not implied by plugin compatibility.

## Consequences

### Benefits

- A failing plugin cannot directly corrupt host documents or hang the event loop.
- Capability grants make permissions visible and reviewable.
- Version negotiation and transaction validation provide a stable extension boundary.
- The design can be cross-platform without emulating Windows DLL loading.

### Costs and risks

- IPC serialization, lifecycle management, and resource accounting add complexity.
- Some synchronous or low-level extensions cannot be supported.
- Sandboxing does not replace filesystem permissions or OS-level containment.
- Protocol compatibility requires deliberate versioning and migration policy.

## Security and testing gates

- Malicious plugin cannot read unauthorized files, alter host protections, or corrupt document state.
- Crashing, hung, and malformed plugins are terminated without losing the original file.
- Timeouts, capability denial, stale revisions, invalid UTF-8/ranges, and oversized messages have tests.
- Host survives repeated plugin failure; diagnostics contain no secrets.
- API tests, sample plugins, author documentation, and lifecycle/error handling are required for M3.
- Security, plugin, public API, and packaging changes always require human approval.

## Alternatives rejected

- **Load Reference Editor DLLs:** violates clean-room boundaries and cross-platform goals.
- **In-process Rust plugins with `unsafe`:** weaker containment and crash isolation.
- **Unrestricted scripting:** excessive authority and unclear compatibility semantics.
- **No plugins:** simpler initially but fails the long-term extensibility vision.

## Revisit triggers

Revisit after M3 security testing, or if OS-supported sandboxing and IPC benchmarks show a better containment model. Any relaxation of isolation or capability checks requires human security review and a superseding ADR.
