# Syllog M1 MIR Verifier Audit (`SYLLOG-M1-FINAL-CORRECTION-01`)

**Directive:** `SYLLOG-M1-FINAL-CORRECTION-01` — Section 05 (MIR Operator Validation)  
**Branch:** `antigravity/syllog-m1-convergence-mega02`  
**Date:** 2026-12-05

---

## 1. Audit Findings

Inspection of `crates/syllog-ir/src/verify.rs` (`verify_rvalue` on `Rvalue::Binary`) on historical candidate `0959d2d104d2a9d2d0aa5cc01525b532a382b776` identified that the MIR verifier previously checked only `left == right` and `And`/`Or` operand `Bool`ness, while accepting:
- Arithmetic (`Add`, `Subtract`, `Multiply`, `Divide`) on `Bool`, `Unit`, `Aggregate`, `String`, and `Reference`;
- Ordering (`Less`) on `Bool`, `Unit`, `Aggregate`, `String`, and `Reference`;
- Equality (`Equal`) on `String` and `Reference` (outside the 0.1 executable scalar/enum domain).

## 2. Normative Operator Contract Enforced in `syllog-ir::verify`

| Operator | Allowed Operand Types (`left == right`) | Result Type | Rejected Types |
| --- | --- | --- | --- |
| `Add`, `Subtract`, `Multiply`, `Divide` | `I64`, `U64` | Same as operand (`I64` or `U64`) | `Bool`, `Unit`, `Aggregate`, `String`, `Reference`, mixed `I64`/`U64` |
| `Less` | `I64`, `U64` | `Bool` | `Bool`, `Unit`, `Aggregate`, `String`, `Reference`, mixed `I64`/`U64` |
| `Equal` | `Unit`, `Bool`, `I64`, `U64`, `Aggregate` | `Bool` | `String`, `Reference`, mismatched operand types |
| `And`, `Or` | `Bool` | `Bool` | `I64`, `U64`, `Unit`, `Aggregate`, `String`, `Reference` |

Additionally, `verify_function` enforces `locals[0] == return_type` and `verify_block` enforces `destination_type == value_type`.

## 3. Malformed MIR Rejection Verification

Both `crates/syllog-ir/tests/verification.rs` (`rejects_invalid_binary_operator_operand_and_result_combinations`) and `crates/syllog-codegen-wasm/tests/differential_conformance.rs` (`diff_malformed_binary_mir_rejected_by_both_backends`) verify that:
- Arithmetic on `Bool`, `Unit`, and `enum` (`Aggregate`),
- Ordering (`<`) on `Bool`,
- Mixed `I64` + `U64` operands,
- Invalid logical (`I64 && I64`) operands,
- Incorrect result type (`I64 + I64 -> Bool`), and
- Corrupted return local types (`locals[0] != return_type`)

are all rejected by `syllog_ir::verify`, `syllog_interpreter::execute` (`Err(RuntimeError::InvalidMir(_))`), and `syllog_codegen_wasm::emit` (`Err(CodegenError::InvalidMir(_))`) before execution.
