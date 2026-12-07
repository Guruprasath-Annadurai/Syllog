# RFC 0006 (RFC-D): Supported Asynchronous Task Semantics

## Status

Review-Ready Draft (`SYLLOG-FD-004` Direction Approved; 14-day formal RFC review required before Stage E4 admission).

## Decision

Lower `async fn` into stackless MIR state-machine frames (`AsyncFrame`) executed by a single-threaded, deterministic FIFO cooperative scheduler (`MAX_TASKS = 64`), consuming the enclosing execution's fuel/step budget, enforcing no-borrow-across-await (`SYL2604`), trapping on double-poll, and dropping captured locals cleanly at cancellation checkpoints (`SYLLOG_M2_EXT_ASYNC_SEMANTICS.md`).

### Explicit Exclusions
- Unbounded OS threads; work-stealing multi-threaded executors; unmetered polling; full structured concurrency beyond M2 scope.

### Acceptance & Dependencies
- **Stage:** E4 (`ASYX-01`..`ASYX-20`). **Dependencies:** Qualified Stage E1 (`RFC 0003`).
- **Unresolved Decisions:** (1) `async fn main` auto-`block_on` vs. explicit `block_on` entrypoint.

## 1. Problem Definition
`library/async` declares `pub async fn ready(capability: TaskCapability, value: U64) -> U64`, and `syllog-compiler` lowers `async fn` into `AsyncFrame` metadata, but `compile_executable` rejects `async fn` with `SYL9001` because neither the interpreter nor Wasm32 executes state-machine poll loops.

## 2. Why the Change Is Required
Supported asynchronous abstractions in the standard library require an executable state-machine lowering and bounded cooperative executor.

## 3. Minimum Semantic Extension
Single-threaded, deterministic cooperative `Future` state-machine lowering (`Poll::Ready(T) | Poll::Pending`) with bounded task queue and fuel-metered `block_on` / `poll`.

## 4. Syntax Implications
Uses existing `async fn` and `await` syntax already parsed by `syllog-parser`.

## 5. Type-System Implications
`async fn(...) -> T` desugars to an anonymous state-machine `Future` type parameterized by captured locals and yield points.

## 6. Ownership Implications
Locals live across `.await` points are stored in the generated `AsyncFrame` struct and follow RFC 0001 affine move rules across suspension states.

## 7. HIR and MIR Representation
Lower `async fn` into a MIR state enum (`State0`, `State1`, ..., `Done`) + `poll(frame_ptr) -> PollTag`.

## 8. Interpreter Implementation
Deterministic cooperative loop polling the state-machine MIR function under `InterpreterLimits::max_steps`.

## 9. Wasm Implementation
Wasm state-machine function `poll` driven by bounded fuel (`SandboxPolicy::max_fuel`) and linear-memory frame storage.

## 10. Future Native Compatibility
Zero-allocation stackless state machines map directly to S1/S2 native targets.

## 11. Security Model & Resource Limits
Bounded concurrent tasks (`MAX_TASKS = 64`), bounded frame size, and strict fuel metering prevent infinite poll loops.

## Security impact

Bounded concurrent tasks (`MAX_TASKS = 64`), bounded frame size, and strict fuel metering prevent infinite poll loops.

## 12. Failure Semantics
Exhausting fuel or task capacity traps deterministically; cancelled tasks drop frame locals cleanly.

## Compatibility

Additive; synchronous `fn` compilation and `async_frames` metadata remain compatible.

## 14. Conformance Requirements
Interpreter/Wasm parity on `async fn` chaining, `.await` suspension, fuel exhaustion, and task cancellation.

## 15. Alternatives & Rejected Alternatives
- *Alternative A (Recommended):* Stackless MIR state-machine lowering with deterministic cooperative polling.
- *Rejected:* OS threads or stackful coroutines in Wasm32 (unsupported/unbounded in sandboxed Wasm).

## 16. Open Architecture Questions
1. Allow `async fn main` or require explicit `block_on` in `fn main`?

## 17. Implementation Dependency Graph
Depends on `RFC-A (Aggregates for AsyncFrame state)`.
