# RFC 0004 (RFC-B): Bounded Collections and Allocation

## Status

Review-Ready Draft (`SYLLOG-FD-004` Direction Approved; 14-day formal RFC review required before Stage E2 admission).

## Decision

Adopt a bounded, fixed-capacity typed collection family (`ByteBuffer`, `BoundedVec<T>`) backed by a manifest-capped linear-memory arena (`SYLLOG_M2_EXT_RESOURCE_MODEL.md`) with explicit capacity/length representation, checked size/offset multiplication, initialized-element tracking, and `Result<T, ReserveError>` fail-closed allocation.

### Explicit Exclusions
- Unbounded heap growth; panicking OOM; ambient global `malloc`; unvalidated raw pointers.

### Acceptance & Dependencies
- **Stage:** E2 (`COL-01`..`COL-20`). **Dependencies:** Qualified Stage E1 (`RFC 0003`).
- **Unresolved Decisions:** (1) Fixed stack `[T; N]` vs. arena-backed `BoundedVec<T>` first; (2) Arena free-list reuse vs. scoped bump reclamation.

## 1. Problem Definition
`library/alloc` defines `ByteBuffer` and `checked_capacity` as frontend-only declarations. M2 standard-library requirements include collections and data processing, which cannot be implemented in pure 0.1 scalar Syllog without fixed-capacity arrays/slices or bounded linear-memory allocation.

## 2. Why the Change Is Required
Real-world data processing and standard-library collections (`Vec<T>` / `ByteBuffer` / fixed-capacity buffers) require indexed storage and explicit capacity bounds.

## 3. Minimum Semantic Extension
A bounded, non-growing fixed-capacity buffer (`BoundedBuf<T, N>` or `ByteBuffer` backed by a manifest-capped linear-memory arena) with explicit bounds-checked `push`/`get`/`len` returning `Result<T, AllocError>`.

## 4. Syntax Implications
Slice/index syntax `[T; N]` or generic `BoundedBuf<T>` methods; no ambient `malloc` syntax.

## 5. Type-System Implications
Length-indexed or capacity-tracked collection types; bounds-checked indexing returning `Option<T>` / `Result<T, AllocError>`.

## 6. Ownership Implications
Collections own their elements; `get` borrows (`&T`), `pop` moves out, and dropping a collection drops remaining initialized elements.

## 7. HIR and MIR Representation
MIR intrinsics for `BufAlloc(cap)`, `BufLen`, `BufRead(idx)`, `BufWrite(idx, val)` verified against `capabilities.max_memory_bytes`.

## 8. Interpreter Implementation
`RuntimeValue::Buffer { capacity: usize, items: Vec<RuntimeValue> }` with strict capacity and `InterpreterLimits` memory accounting.

## 9. Wasm Implementation
Bump/region allocator within Wasm linear memory (`memory 1`), capped by `SandboxPolicy::max_memory_bytes` (default 65536 bytes).

## 10. Future Native Compatibility
Arena-backed bounded buffers map cleanly to S1/S2 stack/arena regions without requiring a global allocator.

## 11. Security Model & Resource Limits
Zero ambient allocation; every allocation checks `used_bytes + size <= max_memory_bytes` and `len <= MAX_COLLECTION_LEN`.

## Security impact

Zero ambient allocation; every allocation checks `used_bytes + size <= max_memory_bytes` and `len <= MAX_COLLECTION_LEN`.

## 12. Failure Semantics
Capacity exhaustion returns `Result::err(ReserveError::capacity_exceeded)` rather than panicking; OOB internal invariant traps deterministically.

## Compatibility

Additive; existing scalar-only `syllog-core` and `syllog-scalar` remain unchanged.

## 14. Conformance Requirements
Interpreter/Wasm parity on boundary capacities (`0`, `1`, `max`, `max + 1`), OOM error return, and zero-leak drop.

## 15. Alternatives & Rejected Alternatives
- *Alternative A (Recommended):* Fixed-capacity arena-backed `ByteBuffer` / `BoundedBuf` with `Result` errors.
- *Rejected:* Unbounded `Vec` with panicking OOM or implicit GC (violates deterministic resource bounds).

## 16. Open Architecture Questions
1. Fixed stack-allocated `[T; N]` first vs. arena-backed `ByteBuffer`?

## 17. Implementation Dependency Graph
Depends on `RFC-A (Aggregates & Result<T, E>)`.
