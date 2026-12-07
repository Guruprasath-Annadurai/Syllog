# RFC 0003 (RFC-A): Aggregate and Payload-Bearing Data Representation

## Status

Review-Ready Draft (`SYLLOG-FD-004` + `SYLLOG-FD-005 MCQ 02`; 14-day formal review required before Stage E1 admission).

## Decision

Adopt fixed-layout, non-recursive product types (`struct`) and tagged-union sum types (`enum` with fixed-size payloads, including `Option<T>` and `Result<T, E>`) under the opt-in `syllog-0.2-ext` profile (`SYLLOG_M2_EXT_COMPATIBILITY_PROFILE.md`). Per `FD-005 MCQ 02`, fields **MUST** use declaration-order layout, tagged unions **MUST** use the aligned payload-offset formula (`payload_offset = checked_align_up(4, payload_align)`), and Stage `E1` **MUST** use one uniform memory-based aggregate calling convention (`SYLLOG_M2_EXT_LAYOUT_SPECIFICATION.md`). Ownership and initialization **MUST** be verified by the mandatory MIR verifier across separated `InitState`, `MoveState`, `LoanState`, `VariantState`, and `DropObligation` domains (`SYLLOG_M2_EXT_OWNERSHIP_SPECIFICATION.md`, `SYLLOG_M2_EXT_IR_CONTRACT.md`).

### Explicit Exclusions & Deferred Optimizations
- Small-aggregate `i64` register/multi-value return optimizations (explicitly deferred post-E1).
- Recursive by-value types without indirection; stable C FFI ABI guarantees; heap-allocated `Box<T>`.

### Generic Instantiation Bounds (`Option<T>`, `Result<T, E>`, `BoundedVec<T>`)
- Concrete type arguments only (no traits, HKT, or dynamic dispatch); monomorphization identity keyed by `(pkg, ver, module, name, args)`; `MAX_MONO_INSTANTIATIONS = 1024`, `MAX_TYPE_DEPTH = 16`.

### Acceptance & Dependencies
- **Stage:** `E1` (`AGX-01`..`AGX-22` in `SYLLOG_M2_EXT_ACCEPTANCE_MATRIX.md`). **Dependencies:** Frozen `syllog-0.1-core` + `RFC 0001`.

## Security impact

All layout/offset arithmetic uses `checked_add`/`checked_align_up` (`SYL8101`); padding bytes are zero-initialized and unreadable; malformed MIR is rejected fail closed (`SYL3102`/`SYL8102`–`SYL8104`) before Interpreter or Wasm execution.

## Compatibility

Additive under opt-in `syllog-0.2-ext`; `syllog-0.1-core` remains default and continues to reject structs/payload enums with `SYL3003`.
