# Syllog M2-EXT Asynchronous Execution Semantics

**Status:** Draft Specification (Companion to `RFC 0006` — Pending Ratification)

## 1. Deterministic Cooperative State Machine
- Each `async fn` lowers to a stackless MIR state enum (`AsyncFrame { state: u32, captured_locals..., await_subframe }`) implementing `poll(frame_ptr, fuel_ctx) -> PollResult { Ready(T) | Pending | Cancelled }`.
- **Single-Threaded FIFO Scheduler:** Bounded `TaskQueue` (`MAX_TASKS = 64`), deterministic FIFO ready-queue ordering, zero OS threads spawned by guest async tasks.
- **Ownership Across `.await`:** `syllog-semantic::ownership` (`SYL2604` / `RFC 0001`) rejects any borrow held across an `.await` suspension point; captured owned values move into `AsyncFrame` and are dropped if cancelled while suspended.
- **Cancellation & Cleanup:**
  - Pre-execution cancellation: task never enters `poll()`, drops captured args immediately.
  - Suspended/active cancellation: sets `cancelled` flag; checked at every `poll()` entry and `.await` checkpoint; drops initialized frame locals in reverse declaration order.
  - Repeated `poll()` after `Ready` or `Cancelled`: traps deterministically (`SYL9004` / Wasm trap) — no double-poll or use-after-completion.
- **Determinism:** Logical scheduling order, step counts, and outputs are 100% deterministic across Interpreter and Wasm; wall-clock deadlines are host-enforced fail-closed boundaries, not promised as deterministic wall time.
