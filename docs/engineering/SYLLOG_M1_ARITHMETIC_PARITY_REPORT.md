# Syllog M1 Arithmetic Parity Report (`SYLLOG-M1-FINAL-CORRECTION-01`)

**Directive:** `SYLLOG-M1-FINAL-CORRECTION-01` — CTO Finding `D01` (Arithmetic Divergence)  
**Branch:** `antigravity/syllog-m1-convergence-mega02`  
**Prior Historical Candidate:** `0959d2d104d2a9d2d0aa5cc01525b532a382b776` (tree `54a70bb74a4ffc744afc81bcbb68ee723ac17802`, Hosted CI `47553454945` 3/3 `SUCCESS`)  
**Date:** 2026-12-05

---

## 1. Original Defect Reproduction (Before Fix)

On historical candidate `0959d2d104d2a9d2d0aa5cc01525b532a382b776`:
- `crates/syllog-interpreter/src/lib.rs` (`Interpreter::binary`) executed `I64` and `U64` `+`, `-`, `*`, `/` using `checked_add`, `checked_sub`, `checked_mul`, and `checked_div`, returning `RuntimeError::Trap` on overflow, underflow, or division by zero.
- `crates/syllog-codegen-wasm/src/lib.rs` (`encode_rvalue`) emitted raw `Instruction::I64Add`, `Instruction::I64Sub`, and `Instruction::I64Mul`, which wrap modulo $2^{64}$ on overflow/underflow.

Running `cargo test -p syllog-codegen-wasm --test differential_conformance` with `ARITH-01`–`ARITH-18` prior to the Wasm backend fix produced:
- `ARITH-01 (source)`: Interpreter trapped (`I64 addition overflow`), Wasm returned `-9223372036854775808` (`i64::MIN`).
- `ARITH-16 (nested I64 overflow)`: Interpreter trapped, Wasm returned `-9223372036854775806` (`i64::MIN + 2`).
- `ARITH-18 I64 Add(1, 9223372036854775807)`: Interpreter trapped, Wasm returned `-9223372036854775808`.

## 2. Root-Cause Correction

Preserved the checked arithmetic semantics of `syllog-interpreter` and implemented equivalent overflow/underflow trapping (`Instruction::Unreachable`, surfaced as `SandboxError::Execution`) in `crates/syllog-codegen-wasm/src/lib.rs`:
- Allocated 3 scratch `ValType::I64` locals (`lhs`, `rhs`, `res`) per function (`ScratchLocals`).
- **`encode_checked_add`:**
  - `U64`: traps iff `(lhs + rhs) <u lhs`.
  - `I64`: traps iff `((lhs ^ res) & (rhs ^ res)) <s 0`.
- **`encode_checked_sub`:**
  - `U64`: traps iff `lhs <u rhs`.
  - `I64`: traps iff `((lhs ^ rhs) & (lhs ^ res)) <s 0`.
- **`encode_checked_mul`:**
  - `U64`: for `rhs != 0`, traps iff `(res /u rhs) != lhs`.
  - `I64`: for `rhs == -1`, traps iff `lhs == i64::MIN`; for `rhs != 0 && rhs != -1`, traps iff `(res /s rhs) != lhs`.
- **`Divide`:** `I64DivS` and `I64DivU` already trap in WebAssembly on division by zero and `i64::MIN / -1`.

## 3. Source-Level Literal Limitations (Recorded Separately)

1. `syllog-parser` parses unsuffixed integer literals into `i64` (`SYL0002` `"integer literal is outside the signed 64-bit range"` for literals `> 9223372036854775807`). Therefore `u64::MAX` (`18446744073709551615`) cannot be written as a single source literal and is constructed legally in source via `(9223372036854775807 + 9223372036854775807) + 1` as well as tested directly via verified MIR (`Constant::U64(u64::MAX)`).
2. Unary `-` is `FRONTEND_ONLY` (`SYL3003`) in Syllog 0.1, so negative `I64` values (`-1`, `i64::MIN`) are constructed legally in source via `0 - 1` and `(0 - 9223372036854775807) - 1`, as well as tested directly via verified MIR (`Constant::I64(i64::MIN)`).

## 4. `ARITH-01` through `ARITH-18` Verification Results

All 18 cases execute in both `syllog-interpreter` and `syllog-codegen-wasm` + `syllog-runtime` (`crates/syllog-codegen-wasm/tests/differential_conformance.rs`):

| ID | Case | Interpreter | Wasm Sandbox | Status |
| --- | --- | --- | --- | --- |
| `ARITH-01` | `i64::MAX + 1` (source & MIR) | `RuntimeError::Trap` | `SandboxError::Execution` | `LOCAL_TEST_PASS` |
| `ARITH-02` | `i64::MIN + (-1)` (source & MIR) | `RuntimeError::Trap` | `SandboxError::Execution` | `LOCAL_TEST_PASS` |
| `ARITH-03` | `i64::MIN - 1` | `RuntimeError::Trap` | `SandboxError::Execution` | `LOCAL_TEST_PASS` |
| `ARITH-04` | `i64::MAX - (-1)` | `RuntimeError::Trap` | `SandboxError::Execution` | `LOCAL_TEST_PASS` |
| `ARITH-05` | `i64::MAX * 2` | `RuntimeError::Trap` | `SandboxError::Execution` | `LOCAL_TEST_PASS` |
| `ARITH-06` | `i64::MIN * 2`, `i64::MAX * (-2)` | `RuntimeError::Trap` | `SandboxError::Execution` | `LOCAL_TEST_PASS` |
| `ARITH-07` | `i64::MIN * (-1)` (source & MIR) | `RuntimeError::Trap` | `SandboxError::Execution` | `LOCAL_TEST_PASS` |
| `ARITH-08` | `i64::MIN / (-1)` | `RuntimeError::Trap` | `SandboxError::Execution` | `LOCAL_TEST_PASS` |
| `ARITH-09` | `42 / 0` (`I64`) | `RuntimeError::Trap` | `SandboxError::Execution` | `LOCAL_TEST_PASS` |
| `ARITH-10` | `u64::MAX + 1` (source & MIR) | `RuntimeError::Trap` | `SandboxError::Execution` | `LOCAL_TEST_PASS` |
| `ARITH-11` | `0 - 1` (`U64`) | `RuntimeError::Trap` | `SandboxError::Execution` | `LOCAL_TEST_PASS` |
| `ARITH-12` | `u64::MAX * 2`, `2^32 * 2^32` | `RuntimeError::Trap` | `SandboxError::Execution` | `LOCAL_TEST_PASS` |
| `ARITH-13` | `u64::MAX / 0` | `RuntimeError::Trap` | `SandboxError::Execution` | `LOCAL_TEST_PASS` |
| `ARITH-14` | Non-overflowing `I64` boundaries | Exact `I64` match | Exact `I64` match | `LOCAL_TEST_PASS` |
| `ARITH-15` | Non-overflowing `U64` boundaries | Exact `U64` match | Exact `U64` match | `LOCAL_TEST_PASS` |
| `ARITH-16` | Nested function call overflow/underflow | `RuntimeError::Trap` | `SandboxError::Execution` | `LOCAL_TEST_PASS` |
| `ARITH-17` | Cross-module call overflow propagation | `RuntimeError::Trap` | `SandboxError::Execution` | `LOCAL_TEST_PASS` |
| `ARITH-18` | Exhaustive boundary corpus (`I64` $9\times9\times4$ + `U64` $6\times6\times4 = 468$ cases) | Exact value or `Trap` | Identical value or `Execution` trap | `LOCAL_TEST_PASS` |
