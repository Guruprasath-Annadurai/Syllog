# Syllog M2-EXT Proposed Stage Acceptance Matrices

**Status:** Draft Acceptance Contracts (Zero implementation claimed; each stage requires independent qualification before dependent work).

## Stage E1 (`RFC 0003` — Aggregates & Projected Ownership)
- `AGX-01`..`AGX-22`: Deterministic aggregate layout (`AGX-01`), struct construction (`AGX-02`), field access (`AGX-03`), nested aggregates (`AGX-04`), payload enum construction (`AGX-05`), discriminant correctness (`AGX-06`), payload pattern matching (`AGX-07`), `Option` (`AGX-08`), `Result` (`AGX-09`), cross-module (`AGX-10`), cross-package (`AGX-11`), arg/return parity (`AGX-12`), move (`AGX-13`), partial move (`AGX-14`), borrow validity (`AGX-15`), partial init (`AGX-16`), deterministic cleanup (`AGX-17`), malformed MIR rejection (`AGX-18`), layout/memory overflow rejection (`AGX-19`), Interpreter/Wasm differential conformance (`AGX-20`), frozen `0.1` compatibility (`AGX-21`), independent stage qualification (`AGX-22`).

## Stage E2 (`RFC 0004` — Bounded Collections & Unified Resource Accounting)
- `COL-01`..`COL-20`: Zero-cap (`COL-01`), single-elem (`COL-02`), multi-elem (`COL-03`), capacity exhaustion (`COL-04`), valid index (`COL-05`), OOB rejection (`COL-06`), mutation (`COL-07`), move-out (`COL-08`), borrowed lifetime (`COL-09`), invalid alias rejection (`COL-10`), alloc arithmetic overflow (`COL-11`), aggregate memory accounting (`COL-12`), memory exhaustion (`COL-13`), reclamation/cleanup (`COL-14`), cross-package (`COL-15`), real data processing (`COL-16`), Interpreter/Wasm parity (`COL-17`), negative security corpus (`COL-18`), frozen-profile regression (`COL-19`), independent stage qualification (`COL-20`).

## Stage E3 (`RFC 0005` — Capability-Safe Bounded Host I/O)
- `IOX-01`..`IOX-20`: Default-deny (`IOX-01`), explicit issuance (`IOX-02`), forged cap rejection (`IOX-03`), cross-instance rejection (`IOX-04`), bounded read (`IOX-05`), bounded write (`IOX-06`), invalid ptr (`IOX-07`), ptr+len overflow (`IOX-08`), invalid len (`IOX-09`), per-op quota (`IOX-10`), cumulative quota (`IOX-11`), revocation/expiration (`IOX-12`), deadline (`IOX-13`), cancellation (`IOX-14`), host failure containment (`IOX-15`), cleanup (`IOX-16`), diagnostic confidentiality (`IOX-17`), Interpreter/Wasm normalized parity (`IOX-18`), capability escalation rejection (`IOX-19`), independent security qualification (`IOX-20`).

## Stage E4 (`RFC 0006` — Bounded Cooperative Async Execution)
- `ASYX-01`..`ASYX-20`: Immediate future (`ASYX-01`), suspension/resumption (`ASYX-02`), async chaining (`ASYX-03`), captured-value preservation (`ASYX-04`), ownership across suspension (`ASYX-05`), invalid borrow rejection (`ASYX-06`), deterministic scheduling (`ASYX-07`), bounded task creation (`ASYX-08`), bounded frame storage (`ASYX-09`), fuel exhaustion (`ASYX-10`), pre-exec cancel (`ASYX-11`), suspended cancel (`ASYX-12`), active poll checkpoint cancel (`ASYX-13`), deterministic cleanup (`ASYX-14`), repeated poll after completion (`ASYX-15`), failure propagation (`ASYX-16`), no budget reset/escape (`ASYX-17`), Interpreter/Wasm parity (`ASYX-18`), frozen sync regression (`ASYX-19`), independent stage qualification (`ASYX-20`).

## Stage E5 Practical Reference Fixtures (Planned)
- `APP-EXT-01`: Structured multi-module data processing.
- `APP-EXT-02`: Bounded typed collection workload.
- `APP-EXT-03`: Capability-authorized bounded stream processing.
- `APP-EXT-04`: Deterministic async workflow with cancellation.
