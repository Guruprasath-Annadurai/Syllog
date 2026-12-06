# Syllog M1 IQ-Correction-02 Report (`SYLLOG-M1-IQ-CORRECTION-02-FINALIZATION`)

**Programme:** `SYLLOG-M1-IQ-CORRECTION-02-FINALIZATION`  
**Branch:** `antigravity/syllog-m1-convergence-mega02` (Draft PR #7)  
**Prior Baseline:** `e10f26ef75150c7acb0a81c1572fdb50cb048cd7` (tree `fb08a43081b1f0969b32111333f05356638d97dc`, Hosted CI `47633311539` 3/3 `SUCCESS`)  
**IQ-01 Reference:** `review/syllog-m0-m1-iq-01` (`72a679100548b681f11fb48e0f527de90a29ffd2`, Draft PR #8 — preserved unchanged)  
**Date:** 2026-12-06

---

## 1. Defect Reconciliation

### `IQ-DEF-01` (HIGH) — Payload-Bearing `Aggregate` Equality Silent Divergence
- **Root Cause:** `crates/syllog-codegen-wasm/src/lib.rs` (`encode_rvalue` for `Rvalue::Aggregate`) previously emitted `I64Const(i64_bits(*discriminant))` without checking `fields.is_empty()`.
- **Fix (`e10f26e`):** Added explicit `!fields.is_empty()` guard returning `Err(CodegenError::UnsupportedOperation("payload-bearing aggregate".into()))`. Payload-free enums (`fields.is_empty()`) continue to execute identically across both backends.
- **Reconciled Tests (`AGG-01`–`AGG-10`):**
  - `AGG-01`: Single payload-bearing `Aggregate` rejected by `emit()`.
  - `AGG-02`: `IQ-DEF-01` regression — same discriminant (`0`), different fields (`[I64(1)]` vs `[I64(2)]`) equality returns `Bool(false)` in `syllog-interpreter` and is rejected (`UnsupportedOperation`) by `syllog-codegen-wasm::emit`.
  - `AGG-03`: `String`-field `Aggregate` rejected by `emit()`.
  - `AGG-04`: Nested `Aggregate`-field `Aggregate` rejected by `emit()`.
  - `AGG-05`: `Place::Field` in `Statement::Drop` rejected by `emit()`.
  - `AGG-06`: `Place::Field` in `Rvalue::Borrow` rejected by `emit()`.
  - `AGG-07`–`AGG-08`: Payload-free `Aggregate` construction and equality match in both backends.
  - `AGG-09`: Payload-free `enum` returned from helper and dispatched via `SwitchInt` matches in both backends.
  - `AGG-10`: Source-level payload-bearing `enum` rejected by `compile_executable` (`SYL3003`).

### `IQ-DEF-02` (MEDIUM) — `Rvalue::Discriminant` Operand Type Unvalidated
- **Root Cause:** `crates/syllog-ir/src/verify.rs` (`verify_rvalue` for `Rvalue::Discriminant`) did not validate the operand's `MirType`.
- **Fix (`e10f26e`):** Restricted `Rvalue::Discriminant` operand types to `MirType::Aggregate(_) | MirType::Bool`, returning `VerificationError::TypeMismatch` otherwise.
- **Reconciled Tests (`DISC-01`–`DISC-13`):**
  - `DISC-01`–`DISC-05`: `I64`, `U64`, `Unit`, `String`, and `Reference` operands rejected by `syllog_ir::verify`.
  - `DISC-06`–`DISC-07`: Valid `Aggregate` / `Bool` discriminant assigned to wrong destination type (`I64` / `Bool` instead of `U64`) rejected by `syllog_ir::verify`.
  - `DISC-08`–`DISC-10`: `I64`, `U64`, `Unit` discriminant fixtures rejected with `InvalidMir` by both `syllog_interpreter::execute` and `syllog_codegen_wasm::emit` before execution.
  - `DISC-11`: `Discriminant(Bool(false/true))` -> `U64(0/1)` matches in both backends.
  - `DISC-12`: `Discriminant(Aggregate { discriminant: 3, fields: [] })` -> `U64(3)` matches in both backends.
  - `DISC-13`: `Discriminant(Aggregate)` feeding `Terminator::SwitchInt` dispatches identically in both backends.

## 2. Arithmetic & Conformance Preservation
- Preserved `ARITH-01`–`ARITH-18` (including the 468-case boundary matrix) and the 256-case SplitMix64 arithmetic oracle (`diff_independent_splitmix64_256_case_oracle`).
