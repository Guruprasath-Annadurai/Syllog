# Syllog M1 Executable Profile Matrix

**Edition:** `2026` | **Profile:** Syllog `0.1` (`compile_executable` / `compile_package_executable`)

**Date:** 2026-12-05

Every construct accepted by the Pest parser is classified strictly as one of:

- `SUPPORTED_AND_EXECUTABLE` — accepted by front end, lowered to verified MIR, and executed identically by `syllog-interpreter` and `syllog-codegen-wasm` + `syllog-runtime`.
- `FRONTEND_ONLY` — parsed and/or type/ownership-checked for tooling, but explicitly rejected by `validate_executable_subset` with `SYL3003` before MIR/execution.
- `PARTIALLY_SUPPORTED` — limited subset works in front end or prototype runtime; rejected from 0.1 executable profile.
- `UNSUPPORTED` — rejected by parser (`SYL0001`) or semantic/executable gates.
- `PLANNED` — post-0.1 / post-1.0 roadmap item.

---

| Construct / Feature | Classification | Diagnostic / Evidence |
| --- | --- | --- |
| `let` bindings & local variables | `SUPPORTED_AND_EXECUTABLE` | `mir_lowering.rs`, `differential_conformance.rs` |
| `()`, `Bool`, `I64`, `U64` primitives | `SUPPORTED_AND_EXECUTABLE` | `executable.rs`, `differential_conformance.rs` |
| `I8`..`I32`, `I128`, `U8`..`U32`, `U128`, `Isize`, `Usize`, `F16`..`F64`, `Decimal128`, `Char` | `FRONTEND_ONLY` | Rejected with `SYL3003` in `executable.rs` |
| `String`, `Str`, `Bytes`, `Duration`, `Size` | `FRONTEND_ONLY` | Rejected with `SYL3003` in `executable.rs` |
| Arithmetic (`+`, `-`, `*`, `/`) on `I64` / `U64` | `SUPPORTED_AND_EXECUTABLE` | Checked overflow/underflow/div-by-zero in interpreter and Wasm (`differential_conformance.rs` `ARITH-01`–`ARITH-18`) |
| Equality (`==`) on `I64`, `U64`, `Bool`, `()`, payload-free `enum`s | `SUPPORTED_AND_EXECUTABLE` | `differential_conformance.rs` (`diff_comparisons_and_boolean_expressions`, `diff_unit_and_enum_equality_and_unit_return`) |
| Ordering (`<`) on `I64`, `U64` | `SUPPORTED_AND_EXECUTABLE` | `differential_conformance.rs`; rejected on `Bool`/`()`/`enum` by MIR verifier (`SYL3102`) |
| Comparisons (`!=`, `<=`, `>`, `>=`) | `FRONTEND_ONLY` | Parsed/typed; rejected at MIR lowering (`SYL3101`) |
| Boolean operators (`&&`, `||`) | `SUPPORTED_AND_EXECUTABLE` | `differential_conformance.rs` |
| Unary operators (`-`, `!`) | `FRONTEND_ONLY` | Rejected with `SYL3003` in `executable.rs` |
| Functions, parameters, calls, returns | `SUPPORTED_AND_EXECUTABLE` | `differential_conformance.rs`, `executable_basics.syl` |
| Modules, `use` imports, `pub` visibility, aliases | `SUPPORTED_AND_EXECUTABLE` | `compile_package_executable`, `diff_cross_module_boolean_comparisons`, `ARITH-17` |
| Payload-free `enum` declarations & constructors | `SUPPORTED_AND_EXECUTABLE` | `differential_conformance.rs` |
| Closed `match` over `Bool` and payload-free `enum` | `SUPPORTED_AND_EXECUTABLE` | Exhaustiveness (`SYL2301`) + `differential_conformance.rs` |
| Guarded `match`, binding patterns, enum payloads, `Option`, `Result` | `FRONTEND_ONLY` | Rejected with `SYL3003` in `executable.rs` |
| `if` / `else`, `while`, `for`, `loop`, `break`, `continue` | `UNSUPPORTED` | Not in `grammar.pest` (recursion + `match` supported in 0.1) |
| `struct` & `state` declarations, field access | `FRONTEND_ONLY` | Rejected with `SYL3003` (`state` / `Field`) |
| Affine ownership, field-sensitive places (`RFC 0001`), `&` / `&mut` borrows | `PARTIALLY_SUPPORTED` | Front-end `SYL2602`–`SYL2606` (`ownership.rs`); references rejected with `SYL3003` at execution |
| Effect declarations (`!{pure, alloc, async, ...}`) | `PARTIALLY_SUPPORTED` | Front-end `SYL2701`–`SYL2702` + capability manifest enforcement (`RT-06`) |
| `async fn` / `await` | `FRONTEND_ONLY` | Experimental frame verifier (`SYL3201`); rejected with `SYL3003` |
| `agent`, `pipeline`, `safety_bound` | `FRONTEND_ONLY` | Domain validation (`SYL1xxx`/`SYL2201`); rejected with `SYL3003` |
| `mesh`, `probe`, `zk_verify`, `component`, `trait`, `impl`, `extern`, `unsafe` | `UNSUPPORTED` / `PLANNED` | Rejected by `grammar.pest` (`SYL0001`) |
| `evo`, `asi_loop` | `PLANNED` | Post-1.0 research only |

---

## Granular Traceability Matrix (`SUPPORTED_AND_EXECUTABLE`)

| Construct | Normative Semantics | Positive Fixture | Negative Fixture | Interpreter Result | Wasm Result | Diagnostic / Trap Behavior | Evidence Status |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `let` & locals | Immutable local binding; definite init | `diff_arithmetic_and_signed_boundaries` | `rejects_use_before_definition` | Exact local value | Identical `ValType::I64` local | `InvalidMir` (`SYL3102`) on uninit | `LOCAL_TEST_PASS` |
| `()`, `Bool`, `I64`, `U64` | Scalar value ABI (`0`, `0/1`, signed/unsigned 64-bit) | `diff_unit_and_enum_equality_and_unit_return`, `ARITH-14`, `ARITH-15` | `diff_malformed_binary_mir_rejected_by_both_backends` | Exact `RuntimeValue` | Identical `i64` bit pattern | `SYL0002` (> `i64::MAX` literal), `SYL3102` | `LOCAL_TEST_PASS` |
| Arithmetic `+`, `-`, `*`, `/` | Checked `I64` / `U64` arithmetic; trap on overflow/underflow/div0 | `ARITH-14`, `ARITH-15`, `ARITH-18` | `ARITH-01`–`ARITH-13`, `ARITH-16`, `ARITH-17` | Value or `RuntimeError::Trap` | Identical value or `SandboxError::Execution` | `SYL3102` on non-int; trap at runtime | `LOCAL_TEST_PASS` |
| Equality `==` | Structural equality on `I64`, `U64`, `Bool`, `()`, enums | `diff_comparisons_and_boolean_expressions`, `diff_unit_and_enum_equality_and_unit_return` | `SYL2101` / `rejects_invalid_binary_operator_operand_and_result_combinations` | `RuntimeValue::Bool` | `0` or `1` (`I64Eq` + `I64ExtendI32U`) | `SYL2101` on type mismatch; `SYL3102` on `String`/`Ref` | `LOCAL_TEST_PASS` |
| Ordering `<` | Strict `<` on `I64` (signed) and `U64` (unsigned) | `diff_comparisons_and_boolean_expressions` (`-5 < 3`, `10 < x`) | `rejects_invalid_binary_operator_operand_and_result_combinations` (`Bool < Bool`) | `RuntimeValue::Bool` | `0` or `1` (`I64LtS`/`I64LtU` + `I64ExtendI32U`) | `SYL3102` on `Bool`/`Unit`/`Enum` | `LOCAL_TEST_PASS` |
| Logical `&&`, `\|\|` | `Bool`-only conjunction/disjunction | `diff_comparisons_and_boolean_expressions` | `diff_malformed_binary_mir_rejected_by_both_backends` (`I64 && I64`) | `RuntimeValue::Bool` | `0` or `1` (`I64And`/`I64Or`) | `SYL2101` / `SYL3102` on non-`Bool` | `LOCAL_TEST_PASS` |
| Functions & calls | Direct calls, recursion, bounded fuel/steps | `executable_basics.syl`, `diff_resource_exhaustion_stops_both_backends` | `ARITH-16`, `diff_resource_exhaustion_stops_both_backends` | Return value or `InstructionLimitExceeded` | Identical value or `FuelExhausted` | `SYL2101` arity/type; fuel/step limit | `LOCAL_TEST_PASS` |
| Modules / `use` / `pub` | Linked multi-file compilation | `diff_cross_module_boolean_comparisons`, `ARITH-17` | Visibility/cycle tests (`syllog-semantic`) | Linked execution | Linked Wasm module execution | `SYL200x` resolution/visibility errors | `LOCAL_TEST_PASS` |
| Payload-free `enum` | Discriminant-encoded tag | `diff_nested_control_flow_and_enums`, `diff_unit_and_enum_equality_and_unit_return` | `rejects_invalid_binary_operator_operand_and_result_combinations` (`enum * enum`) | `Value::Aggregate` | Discriminant `i64` | `SYL3003` on payloads; `SYL3102` on arithmetic | `LOCAL_TEST_PASS` |
| Closed `match` | Exhaustive `Bool` / payload-free `enum` dispatch | `diff_nested_control_flow_and_enums` | Non-exhaustive (`SYL2301`), guarded (`SYL3003`) | Matching arm result | Identical arm result (`SwitchInt`) | `SYL2301` non-exhaustive; `SYL3003` guards/bindings | `LOCAL_TEST_PASS` |

