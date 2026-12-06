# Syllog M1 Independent Qualification (`SYLLOG-M0-M1-IQ-01`)

**Reviewed Candidate Commit:** `d631453497dd5b8946ad2afe17c5bc229c337aa9`  
**Reviewed Candidate Tree:** `de2fc4ef8e36d55bbdb1ad6b9d57ff04baa390ec`  
**Hosted CI Run:** [`47558363447`](https://github.com/Guruprasath-Annadurai/Syllog/actions/runs/47558363447) (`completed` / `success` across `ubuntu-latest`, `windows-latest`, `macos-latest`)  
**Reviewer Identity & Independence Limits:** Independent Qualification Review conducted in `/tmp/syllog-iq-01` by `Antigravity` (`SYLLOG-M0-M1-IQ-01`). **Disclosure:** A separate AI review is not equivalent to external human security certification.  
**Date:** 2026-12-06

---

## 1. Independent Canonical Verification

All canonical gates passed on the unmodified frozen candidate `d631453497dd5b8946ad2afe17c5bc229c337aa9`:
- `cargo fmt --all -- --check`: exit `0`
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`: exit `0`
- `cargo test --workspace --all-targets --all-features`: exit `0` (**240 passed, 0 failed, 2 ignored** across **62** test binaries; ignored: `openai_live_stream_returns_at_least_one_token`, `anthropic_live_stream_returns_at_least_one_token` requiring `SYLLOG_LIVE_PROVIDER_TESTS=1` and external API keys)
- `cargo build --workspace --all-targets --all-features`: exit `0`
- `cargo deny check`: exit `0` (`advisories ok, bans ok, licenses ok, sources ok`)
- `bash scripts/ci.sh`: exit `0`

## 2. Independent Arithmetic Qualification

- Reproduced `ARITH-01`–`ARITH-18` (including the 468-case boundary corpus).
- Independently executed a **256-case SplitMix64 reference oracle** (`syllog-iq-challenge`) covering `I64` and `U64` `+`, `-`, `*`, `/` across `i64::MAX`, `i64::MIN`, `u64::MAX`, `0`, `-1`, and near-boundary values in both `syllog-interpreter` and `syllog-codegen-wasm` + `syllog-runtime`: **256/256 exact value or trap parity (`INDEPENDENT_ARITH_ORACLE_PASS=256`)**.
- Reviewed `ScratchLocals` (`lhs`, `rhs`, `res`) allocation and Wasm checked arithmetic algorithms: verified correctness for `I64`/`U64` `Add`, `Subtract`, and `Multiply` (including `i64::MIN * -1` guard).

## 3. Independent MIR Verifier & Direct API Challenge (Defects Found)

While the closed Syllog 0.1 source profile (`compile_executable`) rejects payload-bearing enums/structs with `SYL3003` and `verification.rs` passes 10/10 tests for binary operator contracts, independent adversarial MIR testing against the direct public API (`syllog_ir::verify` + `syllog_interpreter::execute` + `syllog_codegen_wasm::emit`) uncovered **two defects**:
1. **`IQ-DEF-01` (HIGH — Payload-bearing `Aggregate` equality silent divergence):** `syllog_ir::verify` accepts `BinaryOp::Equal` on `MirType::Aggregate` with non-empty `fields`, `syllog_interpreter` compares `fields` and returns `Bool(false)`, while `syllog_codegen_wasm::emit` does **not** reject non-empty `fields` and instead encodes only `discriminant`, silently returning `Ok(1)` (`true`).
2. **`IQ-DEF-02` (MEDIUM — `Rvalue::Discriminant` operand type unvalidated):** `syllog_ir::verify` accepts `Rvalue::Discriminant` on `MirType::I64`, `syllog_interpreter` traps (`"discriminant read requires an aggregate or boolean"`), and `syllog_codegen_wasm::emit` compiles it as a pass-through returning `42`.

## 4. Correction of Stale `M1-G15` Documentation

On `d631453497dd5b8946ad2afe17c5bc229c337aa9`, `SYLLOG_M1_ACCEPTANCE_REPORT.md` still lists `M1-G15` as `PENDING` because `d631453` was committed prior to completion of Hosted CI Run `47558363447`. Independent inspection of Run `47558363447` confirms **`HOSTED_CI_PASS`** (`ubuntu-latest` `145793692660`, `windows-latest` `145793692919`, `macos-latest` `145793693009` all `success`).

## 5. Final Verdict

**`M0_M1_PARTIAL_WITH_VERIFIED_PROGRESS`** — M0, canonical CI, 3-platform hosted CI, and 0.1 source-profile arithmetic parity (`ARITH-01`–`ARITH-18` + 256-case SplitMix64 oracle) pass, but `M1-G07` and `M1-G08` are `PARTIAL` due to `IQ-DEF-01` and `IQ-DEF-02` on the direct public MIR/Wasm boundary.
