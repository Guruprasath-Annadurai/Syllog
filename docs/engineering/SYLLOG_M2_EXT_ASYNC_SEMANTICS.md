# Syllog M2-EXT Asynchronous Execution Semantics

**Status:** Review-Ready Normative Companion (`RFC 0006`, `SYLLOG-FD-005 MCQ 05`)

---

## 1. Entrypoint & Task Lifecycle (`MUST`)
- **Explicit `block_on`:** Per `FD-005 MCQ 05`, async execution enters only via explicit `block_on(future)` in synchronous `fn main`. Implicit `async fn main` is **excluded** in `0.2-ext`.
- **Task States:** `Created -> Ready -> Running -> {Suspended | Completed | Cancelled | Failed}`.
- **Legal Transitions:**
  - `Created -> Ready` (when scheduled by `block_on` / `spawn_local`, subject to `MAX_TASKS = 64`).
  - `Ready -> Running` (popped from FIFO ready queue).
  - `Running -> Suspended` (returns `Poll::Pending` with registered deterministic wake source).
  - `Suspended -> Ready` (when wake source fires; coalesced so at most 1 entry per `TaskId` is queued).
  - `{Created | Ready | Suspended | Running} -> Cancelled` (checked at `poll()` entry and `.await` checkpoints; drops live captured locals in reverse order).
  - `Running -> Completed | Failed` (returns `Poll::Ready` or traps).
- **Invalid Transitions:** Polling `Completed`, `Cancelled`, or `Failed` traps deterministically (`SYL9103`). Wakes for `Completed`/`Cancelled`/`Failed` are ignored. If all tasks are `Suspended` and zero active wake sources remain, the scheduler fails closed (`SYL9103` deadlock) rather than busy-looping.

## 2. Fairness, Wake Sources, & Borrowing (`MUST`)
- **Deterministic FIFO Queue:** Single-threaded FIFO ready queue, wake coalescing, 1 poll per dequeue quantum; deterministic across Interpreter and Wasm.
- **Initial Wake Sources:** Only deterministic virtual stream readiness (`E3`) and explicit yield/sub-future completion (`await` on child `async fn`).
- **Borrowing Across Suspension:** `SYL3201` / `SYL2604` forbids any live loan across `.await` (no self-referential frames or pinning in `0.2-ext`).
