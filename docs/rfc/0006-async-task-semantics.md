# RFC 0006 (RFC-D): Supported Asynchronous Task Semantics

## Status

Review-Ready Draft (`SYLLOG-FD-004` + `SYLLOG-FD-005 MCQ 05`; 14-day formal review + Runtime Owner approval required before Stage E4 admission).

## Decision

Lower `async fn` and `.await` into stackless MIR `AsyncFrame` state machines executed via explicit `block_on(future)` on a single-threaded deterministic FIFO cooperative scheduler (`MAX_TASKS = 64`) under `syllog-0.2-ext` (`required_features = ["e4-async"]`), governed normatively by [SYLLOG_M2_EXT_ASYNC_SEMANTICS.md](../engineering/SYLLOG_M2_EXT_ASYNC_SEMANTICS.md) and [SYLLOG_M2_EXT_RESOURCE_MODEL.md](../engineering/SYLLOG_M2_EXT_RESOURCE_MODEL.md).

### Explicit Exclusions
- Implicit `async fn main`; OS threads; work-stealing executors; self-referential borrowed futures across `.await` (`SYL3201`/`SYL2604`).

### Acceptance & Dependencies
- **Stage:** `E4` (`ASYX-01`..`ASYX-20` in `SYLLOG_M2_EXT_ACCEPTANCE_MATRIX.md`). **Dependencies:** Qualified Stage `E1` (`RFC 0003`) (plus `E2`/`E3` for collection/virtual-stream wake integration).

## Security impact

Shared logical execution budget (`SYL9104`) prevents unmetered polling or budget resets; bounded `MAX_TASKS = 64` prevents task exhaustion; double-poll and deadlock fail closed (`SYL9103`); cancellation drops captured locals in reverse order.

## Compatibility

Additive under `syllog-0.2-ext`; `syllog-0.1-core` continues to reject `async fn` / `await` with `SYL3003`.
