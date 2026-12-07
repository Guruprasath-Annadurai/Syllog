# Syllog M2-EXT Unified Resource & Arena Memory Model

**Status:** Review-Ready Normative Companion (`RFC 0004` & `RFC 0006`)

---

## 1. Non-Overlapping Wasm Linear Memory & Scoped Arenas (`MUST`)
- **Partitioning:** Wasm linear memory (`[0, mem_limit)`) is partitioned into disjoint regions: `[0, stack_limit)` (descending call stack frames) and `[arena_base, mem_limit)` (ascending scoped arena cursor), where `stack_limit <= arena_base` is enforced at startup and on every bump allocation. Stack and arena storage **MUST NOT** overlap.
- **Scoped Arena Lifecycle:** Each arena scope records a saved `cursor`. Allocations align up with `checked_align_up` and `checked_add`. On scope exit, early return, cancellation, or trap, initialized elements are dropped in reverse allocation order and the logical cursor resets to the saved `cursor`.
- **Reclamation Distinction:** Logical arena reset reclaims guest-visible capacity for subsequent scopes; it does **not** shrink OS virtual memory pages on every collection drop.
- **Zero-Sized Element Protection:** Even when `size_of::<T>() == 0`, capacity is capped at `MAX_COLLECTION_CAPACITY = 65536` to prevent count/index exhaustion.

## 2. Cumulative Budget & Backend Distinction (`MUST`)
- **Cumulative Formula (no double-counting):**
  `logical_used = stack_frames + active_arena_bytes + async_frames + io_staging <= max_memory_bytes` (default `65536`).
- **Page Rounding:** If `max_memory_bytes < 65536` (1 Wasm page), Wasmtime allocates 1 physical page (`65536` bytes) while the guest runtime enforces the stricter `max_memory_bytes` logical limit fail-closed (`SYL9101`).
- **Logical vs. Physical Memory:** Logical byte budgets bound guest-visible allocations; host Rust metadata is separately bounded by `MAX_TASKS = 64`, `MAX_SOURCE_FILES = 1024`, and Wasmtime `StoreLimits`.
- **Common Logical Execution Budget (`E4`):** Both backends enforce a shared logical budget `(max_polls, max_scheduler_ticks)` plus backend-specific execution limits (`SandboxPolicy::max_fuel` in Wasm, `InterpreterLimits::max_steps` in Interpreter). Wasm fuel and interpreter steps are **not** claimed to be 1:1 identical; both fail closed with `SYL9104` on exhaustion.
