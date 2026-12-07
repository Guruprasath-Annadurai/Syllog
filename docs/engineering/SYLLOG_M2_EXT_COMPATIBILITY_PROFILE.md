# Syllog M2-EXT Versioned Compatibility Profile & Diagnostic Registry

**Status:** Review-Ready Normative Companion (`SYLLOG-FD-004`, `SYLLOG-FD-005 MCQ 01`)
**Authority:** [docs/governance/versioning.md](../governance/versioning.md), [docs/syllog-0.1-executable-profile.md](../syllog-0.1-executable-profile.md)

---

## 1. Profile Selection & Stage Admission (`MUST` / `MUST NOT`)
1. `syllog-0.1-core` **MUST** remain the default executable profile when `[package] profile` is omitted in `Syllog.toml`. All parsed-but-unsupported constructs under `syllog-0.1-core` **MUST** continue to fail closed with `SYL3003`.
2. `syllog-0.2-ext` **MUST** be selected via explicit opt-in in `Syllog.toml`:
   ```toml
   [package]
   profile = "syllog-0.2-ext"
   required_features = ["e1-aggregates"] # subset of ["e1-aggregates", "e2-collections", "e3-bounded-io", "e4-async"]
   ```
3. **Incremental Stage Admission:** A compiler/runtime supporting only Stage `E1` **MUST** reject any package or artifact declaring `e2-collections`, `e3-bounded-io`, or `e4-async` before execution (fail closed). Unknown profile names or unknown `required_features` **MUST** be rejected fail closed.
4. **Transitive Compatibility:** A `syllog-0.1-core` package **MUST NOT** depend on a `syllog-0.2-ext` package, even if the dependency's public interface uses only scalar types. Mixed-profile dependencies are rejected until cross-profile verification is explicitly ratified.
5. **Artifacts & Lockfiles:** Wasm artifacts **MUST** record `(edition, profile_id, abi_version, required_features)` in capability metadata; `syllog-runtime` **MUST** reject unsupported versions before instantiation. Semantic compatibility does **not** imply unchanged artifact bytes.

## 2. Authoritative Diagnostic Registry (Zero Collisions)
- **Preserved Existing Codes:** `SYL0001`–`SYL0002` (lex/parse), `SYL1001`–`SYL1202` (manifest/pkg), `SYL2001`–`SYL2702` (semantic/ownership), `SYL3001`–`SYL3004` (`SYL3003` = frozen `0.1` executable rejection), `SYL3101` (MIR lowering), `SYL3102` (MIR verification), `SYL3201` (borrow-across-await), `SYL9001`–`SYL9003` (CLI/dev-server/runtime).
- **Proposed M2-EXT Codes (Reserved `SYL8101`–`SYL8105`, `SYL9101`–`SYL9104`):**
  - `SYL8101`: Invalid `AggregateLayout` or size/alignment overflow.
  - `SYL8102`: Invalid `PlaceProjection` (`Field` / `Downcast` out-of-bounds or unrefined variant).
  - `SYL8103`: `CopyPlace` applied to affine (non-`Copy`) aggregate.
  - `SYL8104`: Uninitialized read, use-after-move, or double-drop in projected MIR.
  - `SYL8105`: Unsupported `profile` or `required_features` mismatch.
  - `SYL9101`: Collection capacity/budget exhaustion (`AllocError`).
  - `SYL9102`: Capability authentication/quota/bounds failure (`IoError`).
  - `SYL9103`: Async double-poll or task-limit exhaustion.
  - `SYL9104`: Common logical execution budget exhausted.
