# Syllog M2 Standard Library Qualification Report

## 1. Executable vs. Frontend-Only Separation

| Package | Front-End (`compile_package`) | Executable (`syllog check` / `syllog test` / Wasm) | Status & Semantic Boundary |
|---|---|---|---|
| `library/core` (`syllog-core 0.1.0`) | PASS | PASS (`test_core_executable_primitives`) | **Executable Stable**: `Ordering`, `min_i64`, `max_i64`, `clamp_i64`, `compare_i64` (rewritten using `<`, `==`, `match` without `<=`/`>=`). Consumed offline by `examples/app03_packaged`. |
| `library/scalar` (`syllog-scalar 0.1.0`) | PASS | PASS (`test_scalar_utilities`) | **Executable Stable**: `SignClass`, `bool_not`, `bool_xor`, `bool_implies`, `le_i64`, `ge_i64`, `in_range_i64`, `abs_i64`, `signum_i64`, `classify_sign`, `add_would_overflow_positive`, `assert_eq_i64`, `assert_true`. |
| `library/alloc` | PASS | UNSUPPORTED (frontend-only) | Requires `struct` lowering, algebraic `Result<T, E>` payloads, and linear/mutable heap buffer intrinsics (blocked on M3+ language/runtime RFC). |
| `library/io` | PASS | UNSUPPORTED (frontend-only) | Requires `struct`, `Result<T, E>`, and capability-gated Wasm host-call ABI (blocked on M3+ host ABI RFC). |
| `library/async` | PASS | UNSUPPORTED (frontend-only) | Requires `struct` and async state-machine host-executor lowering (`async fn` currently frontend-only). |
| `library/provider` | PASS | UNSUPPORTED (frontend-only) | Requires `struct`, `String` runtime representation, `Result<T, E>`, and capability-gated proxy host ABI. |

## 2. SL-01 through SL-10 Verification

Covered by `crates/syllog-cli/tests/stdlib_contracts.rs` (`3/3` passed):
- `SL-01`/`SL-02`: `library/core` and `library/scalar` pass `syllog check` and `syllog test` on Wasmtime.
- `SL-03`/`SL-04`/`SL-05`/`SL-10`: `examples/app03_packaged` imports `core::clamp_i64` from vendored `syllog-core 0.1.0` verified by `Syllog.lock`.
- `SL-06`/`SL-07`: Interpreter (`syllog_interpreter::execute`) and Wasm (`syllog_runtime::Sandbox::execute_i64`) match on normal results and `i64::MIN` negation overflow traps.
- `SL-08`/`SL-09`: Invalid argument types fail; frontend-only libraries (`alloc`, `io`, `async`, `provider`) are rejected by `syllog check` rather than miscompiled.
