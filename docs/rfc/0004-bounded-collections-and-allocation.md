# RFC 0004 (RFC-B): Bounded Collections and Allocation

## Status

Review-Ready Draft (`SYLLOG-FD-004` + `SYLLOG-FD-005 MCQ 03`; 14-day formal review required before Stage E2 admission).

## Decision

Adopt arena-backed `BoundedVec<T>` and `ByteBuffer` (with `ByteBuffer` as the byte-specialized collection sharing the same arena and error model; `BoundedBuf` naming is retired) under `syllog-0.2-ext` (`required_features = ["e2-collections"]`). All allocation, bounds, and reclamation semantics are governed normatively by [SYLLOG_M2_EXT_RESOURCE_MODEL.md](../engineering/SYLLOG_M2_EXT_RESOURCE_MODEL.md).

### Unified Source Interface & Error Model (`MUST`)
- **Operations:** `with_capacity(cap: U64) -> Result<BoundedVec<T>, AllocError>`, `capacity(&self) -> U64`, `len(&self) -> U64`, `push(&mut self, val: T) -> Result<(), AllocError>`, `get(&self, idx: U64) -> Option<&T>`, `set(&mut self, idx: U64, val: T) -> Result<(), AllocError>`, `pop(&mut self) -> Option<T>`.
- **Unified `AllocError`:** `enum AllocError { capacity_exceeded, out_of_bounds, arithmetic_overflow, budget_exhausted, empty }` (replaces `ReserveError`).
- **Initialized-Element Tracking:** Only indices `0..len` are initialized; `push` initializes `len` before incrementing `len`; failed `push` leaves `len` unchanged; `pop` moves out `len - 1` and decrements `len`; `Drop` drops `0..len` in reverse order.

### Acceptance & Dependencies
- **Stage:** `E2` (`COL-01`..`COL-20` in `SYLLOG_M2_EXT_ACCEPTANCE_MATRIX.md`). **Dependencies:** Qualified Stage `E1` (`RFC 0003`).

## Security impact

Checked capacity/size multiplication, disjoint stack/arena bounds, zero-sized capacity cap (`MAX_COLLECTION_CAPACITY = 65536`), and cumulative `max_memory_bytes` enforcement prevent overflow, OOB reads, and unbounded allocation.

## Compatibility

Additive under `syllog-0.2-ext`; `syllog-0.1-core` remains unchanged (`SYL3003`).
