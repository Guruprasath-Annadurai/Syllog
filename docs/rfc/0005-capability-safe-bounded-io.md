# RFC 0005 (RFC-C): Capability-Safe Bounded Host I/O

## Status

Review-Ready Draft (`SYLLOG-FD-004` Direction Approved; 14-day formal RFC review + Security Owner approval required before Stage E3 admission).

## Decision

Enforce default-deny host I/O with unforgeable runtime-issued `IoCapability` handles (`u64` instance-scoped tokens in `CapabilityTable`), explicit `syllog_host::io_read` / `io_write` signatures, checked guest pointer+length validation, per-operation and cumulative byte/op quotas, and strict separation of virtual streams from OS filesystem/network (`SYLLOG_M2_EXT_CAPABILITY_AUTHORITY.md`).

### Explicit Exclusions
- Ambient filesystem, network, env, or process access; WASI ambient imports; guest-constructed capability literals.

### Acceptance & Dependencies
- **Stage:** E3 (`IOX-01`..`IOX-20`). **Dependencies:** Qualified Stage E1 (`RFC 0003`) + Stage E2 (`RFC 0004`).
- **Unresolved Decisions:** (1) Virtual stdio streams only vs. read-only preopened virtual blob handles in E3.

## 1. Problem Definition
`library/io` is currently frontend-only (`IoCapability`, `IoError`, `validate_read`). The Wasm runtime (`syllog-runtime`) intentionally provides zero host I/O imports in M0/M1/M2 (`SEC-01`..`SEC-10`).

## 2. Why the Change Is Required
Bounded I/O in `library/io` requires a capability-checked host ABI so Wasm guests can perform only explicitly granted, size-bounded I/O operations.

## 3. Minimum Semantic Extension
Explicit capability token (`IoCapability`) passed to bounded host-call intrinsics (`io_read_bounded`, `io_write_bounded`) returning `Result<U64, IoError>`.

## 4. Syntax Implications
No new syntax; uses existing `pub struct IoCapability` and `fn` declarations.

## 5. Type-System Implications
`IoCapability` is non-`Copy` / affine and cannot be forged in guest code (constructed only by runtime entry or capability-gated host).

## 6. Ownership Implications
Affine capability token prevents duplication; borrowing `&IoCapability` allows multiple bounded calls within a scope.

## 7. HIR and MIR Representation
MIR `HostCall { symbol: HostIntrinsic::IoRead, args, cap }` checked by effect-check pass against `Syllog.toml` `[capabilities]`.

## 8. Interpreter Implementation
Deterministic in-memory mock/virtual I/O buffer attached to `InterpreterLimits` so interpreter and Wasm produce identical results without touching the host filesystem unless explicitly configured.

## 9. Wasm Implementation
Wasmtime `Linker` exposes `syllog_host::io_read(ptr, len) -> i64` ONLY when `Syllog.toml` `[capabilities]` permits it; otherwise `Sandbox` denies linking (`SEC-01`).

## 10. Future Native Compatibility
Capability-gated syscalls/adapters in S1/S2 preserve the exact same `IoCapability` signature.

## 11. Security Model & Resource Limits
Default-deny (`profile = "none"` grants zero I/O); max bytes per read/write capped (`MAX_IO_BYTES = 65536`); no arbitrary path traversal; Wasm pointer/length validated against linear memory bounds.

## Security impact

Default-deny (`profile = "none"` grants zero I/O); max bytes per read/write capped (`MAX_IO_BYTES = 65536`); no arbitrary path traversal; Wasm pointer/length validated against linear memory bounds.

## 12. Failure Semantics
Missing capability returns `IoError::denied`; invalid size returns `IoError::invalid_size`; invalid guest pointer traps Wasm execution.

## Compatibility

Additive; existing `profile = "none"` Wasm modules continue to import zero host functions.

## 14. Conformance Requirements
`SEC-01`..`SEC-10` preserved; negative tests proving `profile = "none"` rejects `io` host imports.

## 15. Alternatives & Rejected Alternatives
- *Alternative A (Recommended):* Capability-gated Wasm host functions with explicit byte caps.
- *Rejected:* WASI ambient filesystem access (violates `SEC-01` capability isolation).

## 16. Open Architecture Questions
1. Standardize virtual stdio streams first before bounded file descriptors?

## 17. Implementation Dependency Graph
Depends on `RFC-A (Aggregates & Result<T, E>)` and `RFC-B (ByteBuffer)`.
