# Syllog M1 Public MIR Boundary Audit (`SYLLOG-M1-IQ-CORRECTION-02-FINALIZATION`)

**Scope:** Direct public MIR API (`syllog_ir::verify`, `syllog_interpreter::execute`, `syllog_codegen_wasm::emit`)  
**Branch:** `antigravity/syllog-m1-convergence-mega02`  
**Date:** 2026-12-06

---

## 1. Admission & Rejection Contract Matrix

Every `MirProgram` passed to `syllog_interpreter::execute` or `syllog_codegen_wasm::emit` MUST first pass `syllog_ir::verify`. Any construct outside the Wasm 0.1 ABI subset is explicitly rejected by `syllog_codegen_wasm::emit` rather than silently miscompiled:

| MIR Construct | `syllog_ir::verify` | `syllog_interpreter::execute` | `syllog_codegen_wasm::emit` | Status |
| --- | --- | --- | --- | --- |
| `MirType::{Unit, Bool, I64, U64}` | Accepted | Executed | `ValType::I64` ABI | `VERIFIED` |
| `MirType::Aggregate` (`fields: []`) | Accepted | Executed (`Value::Aggregate`) | Discriminant `I64Const` | `VERIFIED` |
| `Rvalue::Aggregate` (`!fields.is_empty()`) | Accepted (design IR) | Executed (`Value::Aggregate`) | **Rejected** (`UnsupportedOperation("payload-bearing aggregate")`) | `VERIFIED` (`AGG-01`–`AGG-04`) |
| `Place::Field` (borrow / assign / drop) | Accepted (design IR) | Field access / trap | **Rejected** (`UnsupportedOperation`) | `VERIFIED` (`AGG-05`–`AGG-06`) |
| `MirType::String` / `Constant::String` | Accepted (design IR) | Executed (`Value::String`) | **Rejected** (`UnsupportedType(MirType::String)`) | `VERIFIED` |
| `Rvalue::Discriminant` on `Aggregate \| Bool` | Accepted (`-> U64`) | `U64(discriminant)` | `I64` discriminant | `VERIFIED` (`DISC-11`–`DISC-13`) |
| `Rvalue::Discriminant` on `I64 \| U64 \| Unit \| String \| Ref` | **Rejected** (`TypeMismatch`) | **Rejected** (`InvalidMir`) | **Rejected** (`InvalidMir`) | `VERIFIED` (`DISC-01`–`DISC-10`) |
| `BinaryOp::{Add, Sub, Mul, Div}` on `I64 \| U64` | Accepted | Checked trap on overflow/div0 | Checked trap (`Unreachable`) | `VERIFIED` (`ARITH-01`–`ARITH-18`) |
| `BinaryOp::Less` on `I64 \| U64` | Accepted (`-> Bool`) | `I64`/`U64` `<` | `I64LtS`/`I64LtU` + `I64ExtendI32U` | `VERIFIED` |
| `BinaryOp::Equal` on `Unit \| Bool \| I64 \| U64 \| Aggregate` | Accepted (`-> Bool`) | Structural `==` | `I64Eq` + `I64ExtendI32U` (payload-bearing rejected at `Rvalue::Aggregate`) | `VERIFIED` |
| `BinaryOp::{Add, Sub, Mul, Div, Less}` on `Bool \| Unit \| Agg \| String \| Ref` | **Rejected** (`TypeMismatch`) | **Rejected** (`InvalidMir`) | **Rejected** (`InvalidMir`) | `VERIFIED` |
| `BinaryOp::{And, Or}` on non-`Bool` | **Rejected** (`TypeMismatch`) | **Rejected** (`InvalidMir`) | **Rejected** (`InvalidMir`) | `VERIFIED` |
| `Terminator::SwitchInt` on `Bool \| I64 \| U64` | Accepted | Exact branch | `I64Eq` dispatch (`> u64::MAX` rejected) | `VERIFIED` (`DISC-13`) |
| `Terminator::SwitchInt` on non-scalar | **Rejected** (`InvalidSwitchType`) | **Rejected** (`InvalidMir`) | **Rejected** (`InvalidMir`) | `VERIFIED` |
