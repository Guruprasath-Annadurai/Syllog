# Syllog M2-EXT Staged Implementation Plan

**Status:** Draft Plan (Implementation Locked Pending RFC Ratification — `SYLLOG-FD-004`)

1. **Stage E1 (RFC 0003):** Add `syllog-0.2-ext` opt-in profile, `MirProgram::layouts`, `PlaceProjection::{Field, Downcast}`, projected MIR verifier (`SYL8001`–`SYL8005`), `RuntimeValue::{Struct, Enum}`, Wasm linear-memory stack frames; qualify `AGX-01`..`AGX-22` + differential parity + IQ.
2. **Stage E2 (RFC 0004):** Add `ByteBuffer` / `BoundedVec<T>` arena allocator and unified `max_memory_bytes` accounting across Interpreter & Wasm; qualify `COL-01`..`COL-20` + IQ.
3. **Stage E3 (RFC 0005):** Add runtime `CapabilityTable` and virtual bounded `syllog_host::io_read` / `io_write` with pointer/quota/revocation checks; qualify `IOX-01`..`IOX-20` + security IQ.
4. **Stage E4 (RFC 0006):** Add `AsyncFrame` MIR lowering, single-threaded FIFO scheduler (`MAX_TASKS = 64`), shared fuel/step metering, and cooperative cancellation drops; qualify `ASYX-01`..`ASYX-20` + IQ.
5. **Stage E5 (M2 Closure):** Populate `library/alloc`, `library/io`, `library/async`, build `APP-EXT-01`..`04`, run full M0/M1/M2 regressions, 3-OS CI, and final independent qualification.
