# Syllog M2-EXT Founder Ratification Brief

**Authority:** `SYLLOG-FD-004` (`f2331aec75bfd850c790cafbb026d428550301ad` — MCQ 01–06 all approved Option A).
**Purpose:** Request formal RFC review admission and resolve the remaining open design questions (do NOT re-ask MCQ 01–06).

## 1. Revised RFC Candidates for Ratification
- `RFC 0003` (`c2ca458a506facbae35104eaf36405fb5fa816e13edd1503227dd7c542afc4c7`) -> Stage E1
- `RFC 0004` (`1178c2bdafb1513812710e9e6c7ed62876a14067c6efea78ed115ad929719452`) -> Stage E2
- `RFC 0005` (`abdc64111be8b4f94acdcc34017f3b25bef84c7457eb3893448026ed27e8362d`) -> Stage E3 (Security + Runtime sign-off)
- `RFC 0006` (`aca0e992ad7710d9737f9064d912ba6a742bc0f29f8abf12dd4d041aedc6939b`) -> Stage E4

## 2. Specific Open Architecture Decisions Requiring Sign-Off
1. **Compatibility Profile Name:** Approve `syllog-0.2-ext` opt-in profile in `Syllog.toml` while keeping `syllog-0.1-core` frozen as default.
2. **RFC 0003 Layout & Calling Convention:** Confirm declaration-order field layout (vs. size-sorted packing) and whether `<= 8`-byte aggregates use multi-value Wasm returns.
3. **RFC 0004 Collection Priority:** Confirm arena-backed `BoundedVec<T>` / `ByteBuffer` first vs. fixed-size `[T; N]` stack arrays first.
4. **RFC 0005 Virtual Stream Scope:** Confirm virtual in-memory `stdin`/`stdout` streams only in Stage E3 (OS filesystem/network remain denied).
5. **RFC 0006 Entrypoint:** Confirm explicit `block_on` vs. `async fn main` auto-`block_on`.
6. **Review Period:** Confirm 14-calendar-day formal RFC review schedule per `docs/governance/rfc-process.md`.
