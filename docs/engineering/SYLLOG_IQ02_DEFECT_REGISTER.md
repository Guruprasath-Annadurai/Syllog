# Syllog IQ-02 Defect & Limitation Register (`SYLLOG-M0-M1-IQ-02`)

**Reviewed Candidate Commit:** `337a2431275a18f20e4234aacd93ddd000ae5952`  
**Reviewed Candidate Tree:** `490134c2e9325b94a8815fe28b2c5b749d3b8195`  
**Date:** 2026-12-06

---

## 1. Historical `IQ-01` Defects (Now Resolved)

- **`IQ-DEF-01` (`RESOLVED` in `e10f26e` / `337a243`):** `crates/syllog-codegen-wasm/src/lib.rs` now rejects payload-bearing `Rvalue::Aggregate` (`!fields.is_empty()`) with `CodegenError::UnsupportedOperation("payload-bearing aggregate")`.
- **`IQ-DEF-02` (`RESOLVED` in `e10f26e` / `337a243`):** `crates/syllog-ir/src/verify.rs` now restricts `Rvalue::Discriminant` to `MirType::Aggregate(_) | MirType::Bool`.

## 2. Open Observations & Non-Blocking Limitations

- **`IQ02-OBS-01` (Documentation — Renumbered `AGG`/`DISC` Labels):** `SYLLOG_M1_IQ_CORRECTION_02_REPORT.md` renumbered `AGG-02`/`03`/`07`/`08` and `DISC-06`–`13` relative to the CTO's original contract IDs. All original contracts are independently verified and reconciled in `SYLLOG_IQ02_AGG_DISC_CONTRACT_MATRIX.md` and `docs/engineering/iq02_challenge/`.
- **`IQ02-OBS-02` (Public MIR Reference ABI):** Direct MIR `MirType::Reference` / `Rvalue::Borrow { place: Place::Local(local), .. }` uses the documented scalar-copy model in Wasm (`i64(42)`) vs `Value::Reference(Box(I64(42)))` in `syllog-interpreter`. References are excluded from the Syllog 0.1 source profile (`SYL3003`).
- **`IQ02-OBS-03` (Inaccessible Mac Candidate `15bf4dae`):** Remains absent from GitHub (`HTTP 422`) and `NO_GO`.
- **`IQ02-OBS-04` (Reviewer Independence Limit):** Separate AI review session (`SYLLOG-M0-M1-IQ-02`), not external human security certification.
