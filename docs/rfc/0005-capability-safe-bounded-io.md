# RFC 0005 (RFC-C): Capability-Safe Bounded Host I/O

## Status

Review-Ready Draft (`SYLLOG-FD-004` + `SYLLOG-FD-005 MCQ 04`; 14-day formal review + Runtime & Security Owner approvals required before Stage E3 admission).

## Decision

Enforce default-deny host I/O with runtime-authenticated, instance-scoped `IoCapability` handles and bounded virtual `stdin`/`stdout` streams under `syllog-0.2-ext` (`required_features = ["e3-bounded-io"]`), governed normatively by [SYLLOG_M2_EXT_CAPABILITY_AUTHORITY.md](../engineering/SYLLOG_M2_EXT_CAPABILITY_AUTHORITY.md).

### Unified Host ABI & Quotas (`MUST`)
- Normative imports: `syllog_host::io_read(cap_handle: u64, dst_ptr: u32, len: u32) -> i64` and `syllog_host::io_write(cap_handle: u64, src_ptr: u32, len: u32) -> i64`.
- Source wrappers: `io::read(cap: &IoCapability, buf: &mut ByteBuffer, max_bytes: U64) -> Result<U64, IoError>` and `io::write(cap: &IoCapability, buf: &ByteBuffer) -> Result<U64, IoError>`.
- OS filesystem, network, environment variables, process spawning, and ambient WASI imports remain **denied**.

### Acceptance & Dependencies
- **Stage:** `E3` (`IOX-01`..`IOX-20` in `SYLLOG_M2_EXT_ACCEPTANCE_MATRIX.md`). **Dependencies:** Qualified Stage `E1` (`RFC 0003`) + Stage `E2` (`RFC 0004`).

## Security impact

`Syllog.toml` requests policy only; runtime `CapabilityTable` authenticates `(instance_id, generation, nonce)`, charges op quotas on failed calls, validates `checked_add(ptr, len)`, and isolates virtual streams from host OS resources.

## Compatibility

Additive under `syllog-0.2-ext`; `profile = "none"` Wasm modules continue to import zero host functions.
