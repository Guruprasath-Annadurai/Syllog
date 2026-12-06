# Syllog Independent Qualification Defect Register (`SYLLOG-M0-M1-IQ-01`)

**Reviewed Candidate Commit:** `d631453497dd5b8946ad2afe17c5bc229c337aa9`  
**Reviewed Candidate Tree:** `de2fc4ef8e36d55bbdb1ad6b9d57ff04baa390ec`  
**Date:** 2026-12-06

---

## `IQ-DEF-01` — Payload-Bearing `Aggregate` Equality Silently Diverges Between Interpreter and Wasm

- **Severity:** `HIGH`
- **Affected Source:**
  - `crates/syllog-codegen-wasm/src/lib.rs` (`encode_rvalue` for `Rvalue::Aggregate`, line 440)
  - `crates/syllog-ir/src/verify.rs` (`verify_rvalue` for `BinaryOp::Equal`)
- **Reproduction (Direct Public MIR API):**
  Construct a `MirProgram` with two `MirType::Aggregate(DefId { module: 0, index: 99 })` locals initialized via `Rvalue::Aggregate { discriminant: 0, fields: vec![Operand::Constant(Constant::I64(1))] }` and `fields: vec![Operand::Constant(Constant::I64(2))]`, moved into `Rvalue::Binary { operator: BinaryOp::Equal, .. }`.
- **Expected Behavior:** Either both backends evaluate field-sensitive equality (`Bool(false)`), or `syllog_codegen_wasm::emit` explicitly rejects payload-bearing `Rvalue::Aggregate` (`!fields.is_empty()`) with `CodegenError::UnsupportedOperation` (matching `Place::Field` rejection).
- **Actual Behavior (Preserved Output):**
  `CHALLENGE_PAYLOAD_AGG_EQ: verify=true interp=Ok(ExecutionResult { value: Bool(false), stdout: [], drops_executed: 0 }) emit_ok=true wasm=Some(Ok(1))`
- **Milestone Impact:** Blocks unconditional `M1-G08` (`PASS`) on the direct public MIR/Wasm boundary. (Note: Syllog 0.1 source programs via `compile_executable` are unaffected because `validate_expression` rejects payload-bearing enums/structs with `SYL3003`.)
- **Recommended Minimum Correction:** Reject `Rvalue::Aggregate { fields, .. }` when `!fields.is_empty()` in `syllog-codegen-wasm::emit` with `CodegenError::UnsupportedOperation("payload-bearing aggregate".into())`, and add a differential rejection test.

---

## `IQ-DEF-02` — `Rvalue::Discriminant` Operand Type Not Validated by `syllog_ir::verify`

- **Severity:** `MEDIUM`
- **Affected Source:** `crates/syllog-ir/src/verify.rs` (`verify_rvalue` for `Rvalue::Discriminant`, line 745)
- **Reproduction (Direct Public MIR API):**
  Construct a `MirProgram` assigning `Rvalue::Discriminant(Operand::Constant(Constant::I64(42)))` to a `MirType::U64` return local.
- **Expected Behavior:** `syllog_ir::verify` rejects `Rvalue::Discriminant` when the operand is not `MirType::Aggregate(_)` or `MirType::Bool`.
- **Actual Behavior (Preserved Output):**
  `CHALLENGE_DISCRIMINANT_ON_I64: verify=true interp=Err(Trap { message: "discriminant read requires an aggregate or boolean" }) emit_ok=true wasm=Some(Ok(42))`
- **Milestone Impact:** Blocks unconditional `M1-G07` (`PASS`) for non-binary MIR rvalue contracts.
- **Recommended Minimum Correction:** Validate in `verify_rvalue` that `Rvalue::Discriminant` operand has type `MirType::Aggregate(_) | MirType::Bool`, returning `VerificationError::TypeMismatch` otherwise.
