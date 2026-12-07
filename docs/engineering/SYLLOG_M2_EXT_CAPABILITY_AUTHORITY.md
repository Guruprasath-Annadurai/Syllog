# Syllog M2-EXT Capability Authority & Unified Host ABI

**Status:** Review-Ready Normative Companion (`RFC 0005`, `SYLLOG-FD-005 MCQ 04`)

---

## 1. Runtime-Authenticated Capability Model (`MUST`)
- **Policy vs. Authority:** `Syllog.toml` `[capabilities]` is a **request**, never a runtime grant.
- **Authenticity & Instance Isolation:** At instance creation, `syllog-runtime` / `syllog-interpreter` generates an instance-scoped `CapabilityTable` keyed by `(instance_id, slot_index, generation, random_64bit_nonce)` where the guest receives an opaque `u64` handle validated via constant-time lookup + `instance_id` match + `nonce` match (`IoCapability` has no public literal constructor). Guessing, reusing stale/revoked handles, or passing a handle across instances fails closed (`IoError::Denied`).
- **Scope (`FD-005 MCQ 04`):** Stage `E3` admits **virtual in-memory `stdin`/`stdout` streams** only; OS filesystem, network, env, and process access remain **denied**, and zero ambient WASI imports are exposed.

## 2. Unified Normative Host ABI (`MUST`)
- `syllog_host::io_read(cap_handle: u64, dst_ptr: u32, len: u32) -> i64`
- `syllog_host::io_write(cap_handle: u64, src_ptr: u32, len: u32) -> i64`
- Return `>= 0` = bytes transferred; negative codes map normatively to `IoError { Denied = -1, InvalidSize = -2, InvalidPointer = -3, QuotaExceeded = -4, Revoked = -5, Expired = -6, Cancelled = -7, HostFailure = -8 }`.
- **Mandatory Validation Order (no host side effect before all checks pass):**
  1. Authenticate `cap_handle` against `instance_id`, `nonce`, `revoked == false`, `expired == false`.
  2. Verify operation (`Read` vs `Write`) is in capability allowlist.
  3. Charge 1 operation-count quota (prevents unlimited failing-call loops).
  4. Validate `0 < len <= per_op_limit` (`InvalidSize` / `QuotaExceeded`).
  5. Compute `end = dst_ptr.checked_add(len)` and verify `end <= linear_memory.len()` (`InvalidPointer`).
  6. Verify `remaining_bytes_quota >= len` and staging buffer fits within `max_memory_bytes` (`QuotaExceeded`).
  7. Perform bounded copy via temporary host staging buffer (never retain guest pointer across call; no reentrancy); deduct actual transferred bytes from `remaining_bytes_quota`.
