# Syllog M2-EXT Master Architecture

**Status:** Draft Architecture Specification (`SYLLOG-FD-004` — Refinement Authorized; Implementation Requires RFC Ratification)
**Controlling Roadmap:** `SYLLOG-MR-02 v2.0` (M0/M1 Closed; M2 Active; M3 Locked; S0–S5 & SYS-01–10 Preserved)

---

## 1. Architectural Scope
`M2-EXT-01` establishes the complete architectural foundation for M2's executable standard library across four staged RFCs while preserving the frozen `syllog-0.1-core` profile:

1. **Stage E1 (`RFC 0003`):** Fixed-layout structs, tagged-union enums (`Option<T>`, `Result<T, E>`), monomorphization, linear-memory stack frames, and projected MIR ownership/partial-drop verification.
2. **Stage E2 (`RFC 0004`):** Bounded typed collections (`ByteBuffer`, `BoundedVec<T>`) with explicit capacity, unified cumulative memory accounting, and fail-closed allocation.
3. **Stage E3 (`RFC 0005`):** Default-deny capability-safe bounded host I/O with unforgeable runtime-issued `IoCapability` handles, guest pointer/length validation, and per-op/cumulative quotas.
4. **Stage E4 (`RFC 0006`):** Deterministic bounded cooperative `Future` state machines (`async fn`, `.await`) with fuel/step accounting, cooperative cancellation checkpoints, and frame cleanup.
5. **Stage E5:** Integration into `library/alloc`, `library/io`, `library/async`, `library/core`, `library/scalar`, four practical reference applications (`APP-EXT-01`..`04`), 3-OS CI, and independent qualification.

## 2. Companion Specifications
- [SYLLOG_M2_EXT_COMPATIBILITY_PROFILE.md](file:///Users/ag/syllog-m2-mac-qualification/docs/engineering/SYLLOG_M2_EXT_COMPATIBILITY_PROFILE.md)
- [SYLLOG_M2_EXT_IR_CONTRACT.md](file:///Users/ag/syllog-m2-mac-qualification/docs/engineering/SYLLOG_M2_EXT_IR_CONTRACT.md)
- [SYLLOG_M2_EXT_LAYOUT_SPECIFICATION.md](file:///Users/ag/syllog-m2-mac-qualification/docs/engineering/SYLLOG_M2_EXT_LAYOUT_SPECIFICATION.md)
- [SYLLOG_M2_EXT_OWNERSHIP_SPECIFICATION.md](file:///Users/ag/syllog-m2-mac-qualification/docs/engineering/SYLLOG_M2_EXT_OWNERSHIP_SPECIFICATION.md)
- [SYLLOG_M2_EXT_RESOURCE_MODEL.md](file:///Users/ag/syllog-m2-mac-qualification/docs/engineering/SYLLOG_M2_EXT_RESOURCE_MODEL.md)
- [SYLLOG_M2_EXT_CAPABILITY_AUTHORITY.md](file:///Users/ag/syllog-m2-mac-qualification/docs/engineering/SYLLOG_M2_EXT_CAPABILITY_AUTHORITY.md)
- [SYLLOG_M2_EXT_ASYNC_SEMANTICS.md](file:///Users/ag/syllog-m2-mac-qualification/docs/engineering/SYLLOG_M2_EXT_ASYNC_SEMANTICS.md)
- [SYLLOG_M2_EXT_DEPENDENCY_GRAPH.md](file:///Users/ag/syllog-m2-mac-qualification/docs/engineering/SYLLOG_M2_EXT_DEPENDENCY_GRAPH.md)
- [SYLLOG_M2_EXT_THREAT_MODEL.md](file:///Users/ag/syllog-m2-mac-qualification/docs/engineering/SYLLOG_M2_EXT_THREAT_MODEL.md)
- [SYLLOG_M2_EXT_ACCEPTANCE_MATRIX.md](file:///Users/ag/syllog-m2-mac-qualification/docs/engineering/SYLLOG_M2_EXT_ACCEPTANCE_MATRIX.md)
