# Syllog M1 Language Core Audit

**Programme:** `SYLLOG-M0-M1-CONVERGENCE-MEGA-02` | **Branch:** `antigravity/syllog-m1-convergence-mega02`

**Date:** 2026-12-05

---

## 1. Ancestry & Reconciled Commits

`antigravity/syllog-m1-convergence-mega02` starts from the locked governance and
security baseline (`239a231c4dea9141cb2e5727882962d6554dc66c`, which descends
from `76e84143f077750f9ea3cc968cd498a3b2d5a330`), updates `wasmtime` to
`36.0.24` (`4f0c1eb`) to clear `RUSTSEC-2026-0646` and `RUSTSEC-2026-0648`,
and cleanly reconciles all three commits from `origin/layer-1-language-core`:

1. `aebc3df6a2454773cf0daec8f4be69fe14db1df4` -> cherry-picked as `0d046bb` (*Freeze the Syllog 0.1 executable profile*)
2. `a928e548a1b25e9964f64dcd9a131b4d4ed1a8b6` -> cherry-picked as `211e3d8` (*Add field-sensitive ownership paths*, RFC 0001)
3. `196c2d535350bd370d809c18f60c36d2c6ac8bcd` -> cherry-picked as `65fea5c` (*Track affine match payloads and await borrows*)

## 2. Audit of Layer 1 Changes

| Area | Audited Component | Verdict | Notes |
| --- | --- | --- | --- |
| Executable profile gate | `crates/syllog-compiler/src/executable.rs`, `ADR 0003`, `docs/syllog-0.1-executable-profile.md` | `INTEGRATED` | Fail-closed `SYL3003` gate prevents non-executable syntax (async, borrows, structs, strings, loops, etc.) from silently lowering. |
| Package executable gate | `crates/syllog-compiler/src/package.rs` (`compile_package_executable`) | `INTEGRATED` | Applies `lower_async_state_machines`, `validate_executable_subset`, and `lower_to_mir` to linked package HIR. |
| Field-sensitive ownership | `crates/syllog-semantic/src/ownership.rs`, `RFC 0001` | `INTEGRATED` | Prefix-overlap place model (`a.b` vs `a.c` independent; ancestor/descendant overlap rejected with `SYL2602`/`SYL2603`/`SYL2605`). Front-end only; excluded from 0.1 execution via `SYL3003`. |
| Affine match payloads & await borrows | `crates/syllog-semantic/src/ownership.rs` | `INTEGRATED` | Arm-local payload bindings and direct field borrows across `await` (`SYL2606`) enforced in front-end analysis. |
| Conformance harness | `crates/syllog-spec-tests/src/lib.rs`, `spec/cases/manifest.json` | `INTEGRATED` | Separates `frontend` and `executable` profiles; adds `docs/rfc` to `validate_governance`. |
| Canonical CI gate | `scripts/ci.sh` | `INTEGRATED` | Checks `spec/cases/executable/scalar_pass.syl` (replacing `examples/hello_agent.syl`, which is front-end only and rightly rejected by `compile_executable` with `SYL3003`). |

## 3. Root-Cause Defects Discovered & Corrected in Phase F/G

During Phase F reproduction and Phase G differential testing, four root-cause
defects were reproduced and fixed in commit `124aca6`:

1. **Left-hand unsuffixed literal typing (`crates/syllog-semantic/src/lib.rs`):**
   `infer_binary` passed `(IntegerLiteral, I64)` to `require_compatible`
   asymmetrically, rejecting valid expressions such as `0 < x`, `42 == x`,
   `0 - x`, and `42 / x` with `SYL2101`. Fixed to resolve concrete numeric types
   from either operand.
2. **Comparison operand & call argument MIR typing (`crates/syllog-compiler/src/mir_lower.rs`):**
   - `lower_binary_expression` previously passed the comparison's `Bool` result
     expectation into `left_expr` lowering, mis-typing unsuffixed literals in
     comparisons against `I64` locals. Fixed by separating result type (`Bool`)
     from operand type inference.
   - `lower_call` previously lowered call arguments with `expected = None`
     instead of the callee's parameter `MirType`s, causing `I64` arguments such
     as `lt_signed(0 - 5, 3)` to lower as `U64` and fail MIR verification
     (`SYL3102`). Fixed by indexing function signatures in `ProgramIndex`.
3. **Wasm comparison result ABI (`crates/syllog-codegen-wasm/src/lib.rs`):**
   `Instruction::I64Eq`, `Instruction::I64LtS`, and `Instruction::I64LtU` push
   `i32` onto the Wasm operand stack while Syllog locals and returns use
   `ValType::I64`. Added `Instruction::I64ExtendI32U` after each comparison
   instruction so Boolean values conform to the `i64` ABI (`0` or `1`).
4. **Interpreter `Bool` match discriminant (`crates/syllog-interpreter/src/lib.rs`):**
   `Rvalue::Discriminant` previously accepted only `Value::Aggregate`, trapping
   on `match flag { true => ..., false => ... }` while Wasm executed it. Added
   `Value::Bool(v) => Ok(Value::U64(u64::from(v)))`.
5. **Bool-returning & cross-module `syllog test` (`crates/syllog-cli/src/commands/test.rs`):**
   Upgraded `discover_target_tests` to use `compile_executable` /
   `compile_package_executable` so multi-module `#[test]` functions returning
   `Bool` via comparisons execute deterministically in Wasm.
