# Syllog IQ Acceptance Matrix (`M1-G01`–`M1-G16`)

**Reviewed Candidate Commit:** `d631453497dd5b8946ad2afe17c5bc229c337aa9`  
**Reviewed Candidate Tree:** `de2fc4ef8e36d55bbdb1ad6b9d57ff04baa390ec`  
**Hosted CI Run:** [`47558363447`](https://github.com/Guruprasath-Annadurai/Syllog/actions/runs/47558363447)  
**Date:** 2026-12-06

---

| Gate | Requirement | IQ Result | Independent Evidence / Notes |
| --- | --- | --- | --- |
| `M1-G01` | Source provenance | `PASS` | Ancestry verified from `main` (`1a6fe307`) -> PR #5 (`76e8414`) -> PR #6 (`239a231`) -> `4f0c1eb` -> `layer-1-language-core` -> `124aca6` -> `0959d2d` -> `d631453` (66 files changed). Mac candidate `15bf4dae` absent (`HTTP 422`). |
| `M1-G02` | Versioned executable profile | `PASS` | `docs/syllog-0.1-executable-profile.md`, `ADR 0003`, `crates/syllog-compiler/src/executable.rs` (`SYL3003` fail-closed). |
| `M1-G03` | Parser & grammar conformance | `PASS` | `syllog-parser` tests + `spec/cases/manifest.json` (28 cases) passed in `/tmp/syllog-iq-01`. |
| `M1-G04` | Type-system correctness | `PASS` | `syllog-semantic` tests + literal-left `infer_binary` coverage passed. |
| `M1-G05` | Ownership & effect correctness | `PASS` | 25 ownership tests + 3 effect tests + `RT-06` manifest enforcement passed (front-end only for references; no Rust-equivalent safety claimed). |
| `M1-G06` | HIR/MIR consistency | `PASS` | `hir_lowering`, `mir_lowering`, and `ProgramIndex::functions` passed. |
| `M1-G07` | Mandatory IR verification | `PARTIAL` | `verification.rs` (10/10) and `diff_malformed_binary_mir_rejected_by_both_backends` pass, but `IQ-DEF-02` (`Rvalue::Discriminant` on `I64` accepted by `verify()`) remains open. |
| `M1-G08` | Interpreter/Wasm parity | `PARTIAL` | `ARITH-01`–`ARITH-18` (468 cases) + independent 256-case SplitMix64 oracle pass 100%, but `IQ-DEF-01` (payload-bearing `Aggregate` equality via direct MIR API silently diverges) remains open. |
| `M1-G09` | Positive & negative conformance | `PASS` | `syllog-spec-tests`, `SYLLOG_M1_EXECUTABLE_PROFILE_MATRIX.md` granular matrix, and `==` vs `<` resolution verified. |
| `M1-G10` | Stable accurate diagnostics | `PASS` | JSON schema v1, `SYL0xxx`–`SYL3xxx` diagnostics verified. |
| `M1-G11` | Backward compatibility | `PASS` | `SEC-10` pre-upgrade `ed25519-dalek` fixture + edition `2026` compatibility verified. |
| `M1-G12` | Dependency security | `PASS` | `cargo deny check` (`0.20.2`) exit `0` (`wasmtime 36.0.24`), `deny.toml` unchanged (`ignore = []`). |
| `M1-G13` | Pinned toolchain compatibility | `PASS` | `rustc 1.88.0 (6b00bc388 2025-06-23)` verified. |
| `M1-G14` | Complete local canonical CI | `PASS` | `bash scripts/ci.sh` exit `0` on `d631453` in `/tmp/syllog-iq-01`. |
| `M1-G15` | Hosted platform qualification | `PASS` | Run `47558363447`: `ubuntu-latest` (`145793692660`), `windows-latest` (`145793692919`), `macos-latest` (`145793693009`) all `success` (supersedes stale `PENDING` in `d631453` docs). |
| `M1-G16` | Independent qualification | `PARTIAL` | Independent review completed (`SYLLOG-M0-M1-IQ-01`), identifying `IQ-DEF-01` and `IQ-DEF-02`; external human security certification not yet performed. |
