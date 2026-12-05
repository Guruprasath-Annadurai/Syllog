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
| Arithmetic (`+`, `-`, `*`, `/`) on `I64` / `U64` | `SUPPORTED_AND_EXECUTABLE` | Checked overflow/div-by-zero in interpreter; trap in Wasm |
| Comparisons (`==`, `<`) on `I64`, `U64`, `Bool`, `()`, enums | `SUPPORTED_AND_EXECUTABLE` | Fixed in `124aca6`; `differential_conformance.rs` |
| Comparisons (`!=`, `<=`, `>`, `>=`) | `FRONTEND_ONLY` | Parsed/typed; rejected at MIR lowering (`SYL3101`) |
| Boolean operators (`&&`, `||`) | `SUPPORTED_AND_EXECUTABLE` | `differential_conformance.rs` |
| Unary operators (`-`, `!`) | `FRONTEND_ONLY` | Rejected with `SYL3003` in `executable.rs` |
| Functions, parameters, calls, returns | `SUPPORTED_AND_EXECUTABLE` | `differential_conformance.rs`, `executable_basics.syl` |
| Modules, `use` imports, `pub` visibility, aliases | `SUPPORTED_AND_EXECUTABLE` | `compile_package_executable`, `diff_cross_module_boolean_comparisons` |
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
