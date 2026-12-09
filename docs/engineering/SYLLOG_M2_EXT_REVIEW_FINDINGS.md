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
| `RFC-F07` | Editorial | `REVIEW_MANIFEST` | Corrected malformed SHA-256 digest for `SYLLOG_M2_EXT_RESOURCE_MODEL.md` (54→64 hex chars). Frozen document content unchanged; clerical metadata error only. Recorded in `SYLLOG_KILO03_MANIFEST_INTEGRITY.md`. Review clock not reset per governance policy. | `CLERICAL_CORRECTION` |
| `RFC-F08` | Normative | `RFC 0003` / `LAYOUT` | Tag-to-payload padding bytes (between tag_size and payload_offset) are zero-initialized on construction but MIR verifier invariant for SYL8102 does not explicitly cover "tag padding" vs "payload padding" distinction. Requires verifier clarification. | `UNDER_REVIEW` |
| `RFC-F09` | Normative | `RFC 0003` / `LAYOUT` | Uniform memory ABI: `ret_ptr` trap cleanup semantics unspecified. If callee traps mid-write, caller slot may be partially initialized. Requires trap-time cleanup rule. | `UNDER_REVIEW` |
| `RFC-F10` | Normative | `RFC 0003` | `MAX_MONO_INSTANTIATIONS = 1024` scope ambiguous: per-package vs global. Monomorphization identity includes `(pkg, ver, module, name, args)` but limit scope not specified. | `UNDER_REVIEW` |
| `RFC-F11` | Normative | `RFC 0004` | `set(&mut self, idx: U64, val: T)` sparse vs dense semantics unclear. Spec says "Only indices 0..len are initialized" implying dense, but `set` could allow `idx >= len`. Requires explicit restriction. | `UNDER_REVIEW` |
| `RFC-F12` | Normative | `RFC 0004` | `BoundedVec<T>` / `ByteBuffer` are structs requiring E1 layout but E2 `required_features = ["e2-collections"]` does not declare E1 dependency. Must declare transitive feature dependency. | `UNDER_REVIEW` |
| `RFC-F13` | Normative | `RFC 0005` / `CAPABILITY` | Capability acquisition API unspecified. Guest receives `u64` handle but no source-level mechanism (e.g., `std::io::stdin()`) defined for obtaining capabilities. | `UNDER_REVIEW` |
| `RFC-F14` | Normative | `RFC 0005` | Virtual stream semantics (blocking vs non-blocking, EOF, flow control) not specified. `io::read`/`io::write` wrappers use `ByteBuffer` but stream model undefined. | `UNDER_REVIEW` |
| `RFC-F15` | Normative | `CAPABILITY_AUTHORITY` | Host ABI charges op quota (step 3) BEFORE validating operation allowlist (step 2). Documented as intentional (anti-enumeration) but quota charged on invalid ops. | `UNDER_REVIEW` |
| `RFC-F16` | Normative | `CAPABILITY_AUTHORITY` | Quota accounting: step 6 verifies `remaining_bytes_quota >= len` then deducts actual bytes transferred. Short read/write charges for `len` but deducts actual, potentially exhausting quota without data transfer. | `UNDER_REVIEW` |
| `RFC-F17` | Normative | `RFC 0006` | Nested `block_on` calls not forbidden. `block_on` inside async fn would nest schedulers. Must explicitly forbid or specify semantics. | `UNDER_REVIEW` |
| `RFC-F18` | Normative | `RFC 0006` / `ASYNC_SEMANTICS` | Wake registration mechanism unspecified. `Terminator::Poll` has `ready_bb`/`pending_bb` but wake source registration and coalescing logic not detailed. | `UNDER_REVIEW` |
| `RFC-F19` | Normative | `RFC 0006` / `ASYNC_SEMANTICS` | "Zero active wake sources" deadlock condition undefined. What counts as wake source? Virtual stream? Timer? Child task? Requires explicit enumeration. | `UNDER_REVIEW` |
| `RFC-F20` | Normative | `RFC 0006` | `spawn_local` referenced but not defined. Is it user-facing API? Must define or remove. | `UNDER_REVIEW` |
| `RFC-F21` | Normative | `COMPATIBILITY_PROFILE` | Feature dependency validation missing: `e2-collections` requires `e1-aggregates` but spec only rejects unknown features, not missing dependencies. | `UNDER_REVIEW` |
| `RFC-F22` | Security | `RFC 0003` | `MAX_MONO_INSTANTIATIONS = 1024` per-package limit allows malicious package to consume significant compile-time CPU. Needs global limit or per-compilation-unit cap. | `UNDER_REVIEW` |
