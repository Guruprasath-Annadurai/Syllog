# Syllog IQ-02 M1 Requalification (`SYLLOG-M0-M1-IQ-02`)

**Reviewed Candidate Commit:** `337a2431275a18f20e4234aacd93ddd000ae5952`  
**Reviewed Candidate Tree:** `490134c2e9325b94a8815fe28b2c5b749d3b8195`  
**Hosted CI Run:** [`47636362773`](https://github.com/Guruprasath-Annadurai/Syllog/actions/runs/47636362773) (`3/3 SUCCESS`: `ubuntu-latest` `146040353014`, `macos-latest` `146040353022`, `windows-latest` `146040352777`)  
**Reviewer Identity & Independence Limits:** Independent Requalification Review conducted in `/tmp/syllog-iq-02` by `Antigravity` (`SYLLOG-M0-M1-IQ-02`). **Disclosure:** A separate AI review session is not equivalent to external human security certification.  
**Date:** 2026-12-06

---

## 1. Resolution of `IQ-01` Defects (`IQ-DEF-01` & `IQ-DEF-02`)

- **`IQ-DEF-01` (`RESOLVED`):** On historical `d631453`, payload-bearing `Rvalue::Aggregate` equality returned `Bool(false)` in `syllog-interpreter` and silently returned `1` (`true`) in `syllog-codegen-wasm`. On `337a243`, `syllog_codegen_wasm::emit` explicitly rejects `!fields.is_empty()` with `CodegenError::UnsupportedOperation("payload-bearing aggregate")`.
- **`IQ-DEF-02` (`RESOLVED`):** On historical `d631453`, `Rvalue::Discriminant` on `I64(42)` passed `syllog_ir::verify`, trapped in `syllog-interpreter`, and returned `42` in `syllog-codegen-wasm`. On `337a243`, `syllog_ir::verify` restricts `Rvalue::Discriminant` to `MirType::Aggregate(_) | MirType::Bool`, and both backends reject invalid operands with `InvalidMir` before execution.

## 2. Canonical & Arithmetic Reproduction (`337a243`)

- `cargo fmt --all -- --check`: exit `0`
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`: exit `0`
- `cargo test --workspace --all-targets --all-features`: exit `0` (**248 passed, 0 failed, 2 ignored** across **62** binaries)
- `cargo build --workspace --all-targets --all-features`: exit `0`
- `cargo deny check`: exit `0`
- `bash scripts/ci.sh`: exit `0`
- `ARITH-01`–`ARITH-18`, 468-case boundary corpus, and 256-case SplitMix64 oracle: **ALL PASS**.

## 3. Public MIR Trust Boundary & Reference Note

- All original `AGG-01`–`AGG-10` and `DISC-01`–`DISC-13` contracts pass via `docs/engineering/iq02_challenge/` (`IQ02_CHALLENGE_ALL_PASS`).
- On the direct public MIR API, `MirType::Reference` / `Rvalue::Borrow { place: Place::Local(local), .. }` uses the documented scalar-copy model in Wasm (`LocalGet(local)` -> `42`) vs `Value::Reference(Box(I64(42)))` in `syllog-interpreter`; references are explicitly excluded from the Syllog 0.1 source executable profile (`SYL3003`).

## 4. Final Qualification Decision

**`M0_M1_INDEPENDENTLY_QUALIFIED`** (all 16 M1 gates `PASS`, subject to the disclosed AI reviewer independence limit).
