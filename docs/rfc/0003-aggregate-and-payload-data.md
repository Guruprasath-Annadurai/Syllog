# RFC 0003 (RFC-A): Aggregate and Payload-Bearing Data Representation

## Status

Review-Ready Draft (`SYLLOG-FD-004` Direction Approved; 14-day formal RFC review required before Stage E1 admission).

## Decision

Adopt fixed-layout, non-recursive product types (`struct`) and tagged-union sum types (`enum` with fixed-size payloads, including `Option<T>` and `Result<T, E>`) with monomorphization, zero-initialized padding, checked layout arithmetic (`MAX_AGGREGATE_BYTES = 4096`, `MAX_TYPE_DEPTH = 16`, `MAX_MONO_INSTANTIATIONS = 1024`), linear-memory stack frames in Wasm32, and mandatory projected MIR ownership/partial-drop verification (`SYLLOG_M2_EXT_LAYOUT_SPECIFICATION.md`, `SYLLOG_M2_EXT_OWNERSHIP_SPECIFICATION.md`).

### Explicit Exclusions
- Recursive by-value types without indirection; stable C FFI ABI guarantees; heap-allocated `Box<T>`.

### Acceptance & Dependencies
- **Stage:** E1 (`AGX-01`..`AGX-22`). **Dependencies:** `syllog-0.1-core` frozen baseline + `RFC 0001`.
- **Unresolved Decisions:** (1) Declaration-order vs. size-sorted field packing; (2) Multi-value Wasm returns for `<= 8`-byte aggregates.

## 1. Problem Definition
Syllog 0.1's executable profile (`docs/syllog-0.1-executable-profile.md`) only lowers scalar primitives (`I64`, `U64`, `Bool`) and unit enums (`enum Ordering { less, equal, greater }`) to MIR, the interpreter, and Wasm32. Structs (`struct ByteBuffer`, `struct IoCapability`) and payload-bearing enums (`Result<T, E>`, `Option<T>`) are accepted by the parser and semantic front-end (`library/alloc`, `library/io`, `library/provider`) but rejected by `compile_executable`.

## 2. Why the Change Is Required
Executable standard-library collections, `Result<T, E>` error handling, capability tokens (`IoCapability`, `TaskCapability`), and bounded buffers cannot execute in Wasm or the interpreter without aggregate value representation.

## 3. Minimum Semantic Extension
Fixed-layout, non-recursive product types (`struct`) and tagged-union sum types (`enum` with fixed-size payloads, including `Result<T, E>`) with deterministic value/affine move semantics.

## 4. Syntax Implications
No new syntax required; `struct` and payload `enum` / `match` syntax already exists in `syllog-parser` (`docs/grammar.ebnf`).

## 5. Type-System Implications
Monomorphic layout calculation (`size`, `align`, discriminant tag size) for structs and payload enums; generic `Result<T, E>` instantiated via monomorphization over concrete scalar/aggregate types.

## 6. Ownership Implications
Requires field-sensitive move tracking (see RFC 0001) and deterministic partial-drop/initialization tracking in MIR so moved fields cannot be reused while sibling fields remain accessible.

## 7. HIR and MIR Representation
- HIR: Retain `StructInit`, `FieldAccess`, `EnumVariantConstruct`, and `MatchPatternPayload`.
- MIR: Add `Aggregate` / `PlaceProjection::Field` / `Discriminant` / `Downcast` / `StorageLive`/`StorageDead` instructions with explicit byte offsets.

## 8. Interpreter Implementation
Extend `RuntimeValue` with `Struct(Vec<RuntimeValue>)` and `Enum { tag: u32, payload: Vec<RuntimeValue> }` with bounded nesting depth and deterministic equality/pattern matching.

## 9. Wasm Implementation
Lower small/fixed aggregates either via multi-value returns or deterministic linear-memory stack frames (`__stack_ptr` in Wasm linear memory bounded by `capabilities.max_memory_bytes`).

## 10. Future Native Compatibility
C-ABI-like deterministic field ordering (aligned natural layout, explicit tag + payload) maps directly to S1/S2 native codegen without ABI breaks.

## 11. Security Model & Resource Limits
Bounded aggregate size (`MAX_AGGREGATE_BYTES = 4096`), bounded nesting depth (`MAX_TYPE_DEPTH = 16`), and strict `max_memory_bytes` enforcement in linear memory.

## Security impact

Bounded aggregate size (`MAX_AGGREGATE_BYTES = 4096`), bounded nesting depth (`MAX_TYPE_DEPTH = 16`), and strict `max_memory_bytes` enforcement in linear memory; no uninitialized memory reads.

## 12. Failure Semantics
Stack/linear-memory exhaustion traps deterministically (`SYL9002` / Wasm trap) before out-of-bounds memory access.

## Compatibility

Additive to Syllog 2026 edition; all existing 0.1 scalar/unit-enum programs remain unchanged and byte-compatible.

## 14. Conformance Requirements
Interpreter/Wasm differential parity (`AGG-01`..`AGG-10`, `DISC-01`..`DISC-13`) extended to struct construction, field projection, payload enum matching, and partial moves.

## 15. Alternatives & Rejected Alternatives
- *Alternative A (Recommended):* Fixed-layout linear-memory stack frames + monomorphized `Result<T, E>`.
- *Alternative B:* Heap-only boxed aggregates — rejected for 0.1/M2 due to requiring GC/allocator before `alloc` exists.
- *Rejected:* Dynamic/unbounded reflection or untagged unions (violates memory safety).

## 16. Open Architecture Questions
1. Should `struct` fields use declaration order or size-sorted packing?
2. Should multi-value Wasm returns be used for <= 2-word aggregates?

## 17. Implementation Dependency Graph
`RFC-A (Aggregates)` -> unlocks `RFC-B (Bounded Collections)` and `RFC-C (Capability-Safe I/O)` and `RFC-D (Async Task State)`.
