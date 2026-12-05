# Syllog M1 Conformance Report

**Programme:** `SYLLOG-M0-M1-CONVERGENCE-MEGA-02` | **Branch:** `antigravity/syllog-m1-convergence-mega02`

**Date:** 2026-12-05

---

## 1. Spec Conformance Corpus (`crates/syllog-spec-tests`)

- **Normative rules:** 18 rules in `docs/language-reference.md` §14.1, each covered by positive and negative fixtures (`every_normative_rule_has_positive_and_negative_fixtures`).
- **Conformance manifest (`spec/cases/manifest.json`):** 28 cases spanning `frontend` (26 cases) and `executable` (`scalar_pass.syl`, `async_reject.syl`) profiles (`load_cases_preserves_expected_diagnostic_codes`, `compiler_outcomes_are_exact_and_deterministic`).
- **Governance & standard library:** `governance_documents_are_complete`, `repository_identity_ci_and_authority_are_truthful`, `every_standard_library_is_a_valid_package_and_compiles_cleanly`, `public_api_snapshot_matches_every_exported_symbol`, `authority_bearing_apis_require_explicit_capability_parameters`.

## 2. Interpreter vs. Wasm Differential Conformance (`crates/syllog-codegen-wasm/tests/differential_conformance.rs`)

| Test Case | Coverage | Result |
| --- | --- | --- |
| `diff_arithmetic_and_signed_boundaries` | `I64` negative subtraction/division, `U64` arithmetic | `LOCAL_TEST_PASS` |
| `diff_comparisons_and_boolean_expressions` | Signed `I64LtS`, literal-left `10 < x`, `&&`, `\|\|`, `Bool == Bool` | `LOCAL_TEST_PASS` |
| `diff_nested_control_flow_and_enums` | Exhaustive `match` over `Bool` and payload-free `enum` | `LOCAL_TEST_PASS` |
| `diff_cross_module_boolean_comparisons` | Multi-file `compile_package_executable`, `use` aliases, cross-module `Bool` comparisons | `LOCAL_TEST_PASS` |
| `diff_deterministic_generated_corpus` | 24 LCG-generated `(a, b)` arithmetic/comparison/boolean cases | `LOCAL_TEST_PASS` |
| `diff_division_by_zero_traps_in_both_backends` | Interpreter `RuntimeError::Trap` vs Wasm `SandboxError::Execution` | `LOCAL_TEST_PASS` |
| `diff_resource_exhaustion_stops_both_backends` | Interpreter `InstructionLimitExceeded` vs Wasm `FuelExhausted` | `LOCAL_TEST_PASS` |
| `diff_invalid_source_and_invalid_ir_are_rejected_by_both_backends` | `compile_executable` rejection + `InvalidMir` rejection in both backends | `LOCAL_TEST_PASS` |
| `diff_arith_01_to_13_overflow_underflow_and_div_by_zero_parity` | `ARITH-01`–`ARITH-13` checked overflow, underflow, and div-by-zero traps | `LOCAL_TEST_PASS` |
| `diff_arith_14_15_non_overflowing_boundaries` | `ARITH-14`–`ARITH-15` signed/unsigned boundary operations | `LOCAL_TEST_PASS` |
| `diff_arith_16_17_nested_and_cross_module_failure_propagation` | `ARITH-16`–`ARITH-17` nested and cross-module arithmetic trap propagation | `LOCAL_TEST_PASS` |
| `diff_arith_18_generated_boundary_corpus` | `ARITH-18` 468-case signed/unsigned boundary matrix | `LOCAL_TEST_PASS` |
| `diff_malformed_binary_mir_rejected_by_both_backends` | Malformed binary-operator MIR rejected by both backends before execution | `LOCAL_TEST_PASS` |
| `diff_unit_and_enum_equality_and_unit_return` | `()` return, `() == ()`, and payload-free `enum == enum` | `LOCAL_TEST_PASS` |

## 3. Ownership, Effect & CLI Regression Suites

- **Ownership (`crates/syllog-semantic/tests/ownership.rs`):** 25 tests passing (whole-value moves, partial moves, field-sensitive moves, nested field access, function-argument moves, scope exit, branch joins, borrow conflicts, affine match payloads, await borrows).
- **Effects (`crates/syllog-compiler/tests/effects.rs`):** 3 tests passing (`alloc`/`async`/transitive inference, `SYL2701` unknown/duplicate/mixed `pure`, `SYL2702` under-declared transitive bounds).
- **CLI Bool & cross-module test execution (`crates/syllog-cli/tests/test_inspect.rs`):** `bool_returning_tests_with_comparisons_and_cross_module_calls_pass_and_fail_accurately` passes.
- **Practical executable example (`examples/executable_basics.syl`):** `syllog check` and `syllog run` succeed (`42`, exit `0`).
