# Syllog M2-EXT Cross-RFC Consistency Matrix

| Shared Concept | RFC 0003 (`E1`) | RFC 0004 (`E2`) | RFC 0005 (`E3`) | RFC 0006 (`E4`) | Status |
|---|---|---|---|---|---|
| **Profile & Gating** | `syllog-0.2-ext`, `e1-aggregates` | `syllog-0.2-ext`, `e2-collections` | `syllog-0.2-ext`, `e3-bounded-io` | `syllog-0.2-ext`, `e4-async` | `CONSISTENT` |
| **Aggregate Layout & ABI** | Declaration-order, aligned `u32` tag, uniform memory ABI | `BoundedVec<T>`/`ByteBuffer` structs use `E1` layout | `IoCapability` opaque handle + `ByteBuffer` | `AsyncFrame` uses `E1` layout | `CONSISTENT` |
| **Ownership & Drop** | 5 separated MIR domains, explicit `Statement::Drop` | Reverse-order drop of `0..len` on scope/cancel/trap | Affine `IoCapability`, no retained guest ptrs | No borrow across `.await`, reverse drop on cancel | `CONSISTENT` |
| **Memory Accounting** | Stack frames `[0, stack_limit)` | Disjoint arena `[arena_base, mem_limit)`, `AllocError` | Staging buffer inside `max_memory_bytes` | `AsyncFrame` inside `max_memory_bytes` | `CONSISTENT` |
| **Error & Diagnostic Codes** | `SYL8101`–`8105`, `SYL3102` | `AllocError`, `SYL9101` | `IoError`, `SYL9102` | `SYL9103`–`9104`, `SYL3201` | `CONSISTENT` |
| **Metering & Quotas** | Checked layout/mono bounds | Capacity & ZST count caps | Op & byte quotas (charged on fail) | Shared logical ticks + engine fuel/steps | `CONSISTENT` |
