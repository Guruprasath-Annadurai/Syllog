# Syllog M2-EXT RFC Review Findings & Change Control

**Review Policy:** [docs/governance/rfc-process.md](../governance/rfc-process.md) (14-day formal review; no emergency waiver).

| Finding ID | Severity | Affected Spec | Summary of Correction Applied in E0 Closure | Disposition |
|---|---|---|---|---|
| `RFC-F01` | Normative | `RFC 0003` / `LAYOUT` | Corrected tagged-union size to include `payload_offset = checked_align_up(4, payload_align)`; removed `<=8`-byte register optimization; bound to `FD-005 MCQ 02`. | `RESOLVED_IN_CANDIDATE` |
| `RFC-F02` | Normative | `OWNERSHIP` | Separated `InitState`, `MoveState`, `LoanState`, `VariantState`, `DropObligation`; clarified verifier does not silently insert drops. | `RESOLVED_IN_CANDIDATE` |
| `RFC-F03` | Normative | `RFC 0004` / `RESOURCE` | Unified `BoundedVec<T>` + `ByteBuffer` and `AllocError`; enforced disjoint stack vs arena memory; distinguished logical vs physical RSS. | `RESOLVED_IN_CANDIDATE` |
| `RFC-F04` | Security | `RFC 0005` / `CAPABILITY` | Unified `syllog_host::io_read`/`io_write` signatures with `cap_handle: u64`; added instance-scoped nonce authenticity and op-quota charging on failures. | `RESOLVED_IN_CANDIDATE` |
| `RFC-F05` | Normative | `RFC 0006` / `ASYNC` | Added explicit `block_on` (`FD-005 MCQ 05`), full state-transition rules, wake coalescing, deadlock trap, and common logical budget distinct from engine fuel/steps. | `RESOLVED_IN_CANDIDATE` |
| `RFC-F06` | Compatibility | `COMPATIBILITY_PROFILE` | Corrected frozen-profile rejection to `SYL3003`, eliminated `SYL9001`–`9003` collisions, enforced transitive profile isolation. | `RESOLVED_IN_CANDIDATE` |
