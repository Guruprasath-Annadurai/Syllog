# RFC 0006 (RFC-D): Supported Asynchronous Task Semantics

## Status

Draft — Pending Founder Decision (`SYLLOG-FD-003` / M2-G13).

## Decision

Lower `async fn` into a single-threaded, deterministic cooperative `Future` state-machine (`Poll::Ready(T) | Poll::Pending`) with bounded task queue and fuel-metered `block_on` / `poll`.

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
