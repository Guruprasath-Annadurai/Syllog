# Syllog M2-EXT Capability Authority & Host ABI Specification

**Status:** Draft Specification (Companion to `RFC 0005` — Pending Security & Runtime Review)

## 1. Unforgeable Capability Model
- `Syllog.toml` `[capabilities]` is a **policy request**, NEVER an ambient grant.
- Guest code **cannot** construct `IoCapability` via struct literal syntax (private/opaque `token` + runtime-only constructor).
- At instance startup, `syllog-runtime` (or `syllog-interpreter`) validates requested policy against host-authorized grants and issues an opaque `u64` handle registered in a per-instance `CapabilityTable { instance_id, handle, scope, remaining_bytes, remaining_ops, revoked: bool, expires_at_step }`.
- Passing a forged handle, expired/revoked handle, or handle from another instance fails closed with `IoError::denied` (or traps on protocol tamper).

## 2. Host-Call ABI Signatures & Validation
- `syllog_host::io_read(cap_handle: u64, dst_ptr: u32, len: u32) -> i64` (returns `>= 0` bytes read, or negative `IoError` code)
- `syllog_host::io_write(cap_handle: u64, src_ptr: u32, len: u32) -> i64`
- **Mandatory Host Checks (Fail-Closed):**
  1. Verify `cap_handle` belongs to current `instance_id`, is not revoked/expired, and permits the operation.
  2. Reject `len == 0` (`IoError::invalid_size`) or `len > per_op_limit` / `len > remaining_bytes_quota` (`IoError::quota_exceeded`).
  3. Compute `end = dst_ptr.checked_add(len)` — reject overflow and verify `end <= linear_memory.len()`.
  4. Copy bytes through a bounded host staging buffer (never retain guest pointer across call; no reentrancy).
  5. Virtual in-memory streams (`virtual_stdin`/`virtual_stdout`) are strictly separated from real OS filesystem/network (which remain **denied** in M2).
