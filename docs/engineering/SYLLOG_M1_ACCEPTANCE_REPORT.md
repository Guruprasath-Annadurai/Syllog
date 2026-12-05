# Syllog M1 Acceptance Report (`M1-G01`–`M1-G16`)

**Programme:** `SYLLOG-M0-M1-CONVERGENCE-MEGA-02` | **Branch:** `antigravity/syllog-m1-convergence-mega02`

**Date:** 2026-12-05

---

| Gate | Requirement | Status | Evidence / Notes |
| --- | --- | --- | --- |
| `M1-G01` | Source provenance | `LOCAL_TEST_PASS` | Reconciled ancestry from `239a231` + `origin/layer-1-language-core` (`aebc3df`, `a928e54`, `196c2d5`); Mac candidate `15bf4dae` absent (`HTTP 422`). |
| `M1-G02` | Versioned executable profile | `LOCAL_TEST_PASS` | `docs/syllog-0.1-executable-profile.md`, `ADR 0003`, `crates/syllog-compiler/src/executable.rs` (`SYL3003` fail-closed). |
| `M1-G03` | Parser & grammar conformance | `LOCAL_TEST_PASS` | `syllog-parser` tests + `spec/cases/manifest.json` (28 cases). |
| `M1-G04` | Type-system correctness | `LOCAL_TEST_PASS` | `syllog-semantic` tests + `infer_binary` literal-left fix (`124aca6`). |
| `M1-G05` | Ownership & effect correctness | `LOCAL_TEST_PASS` | 25 ownership tests (`ownership.rs`) + 3 effect tests (`effects.rs`) + `RT-06` manifest denial. Front-end only for references; no Rust-equivalent safety claimed. |
| `M1-G06` | HIR/MIR consistency | `LOCAL_TEST_PASS` | `hir_lowering`, `mir_lowering`, `ProgramIndex::functions` + comparison operand fix (`124aca6`). |
| `M1-G07` | Mandatory IR verification | `LOCAL_TEST_PASS` | `syllog-ir` `verification.rs` (9 tests, strict binary operator contracts) + `diff_malformed_binary_mir_rejected_by_both_backends` (`SYLLOG_M1_MIR_VERIFIER_AUDIT.md`). |
| `M1-G08` | Interpreter/Wasm parity | `LOCAL_TEST_PASS` | `differential_conformance.rs` (14 suites: `ARITH-01`–`ARITH-18` checked Wasm arithmetic parity + `Unit`/enum equality + 24 LCG cases) + `runtime_consistency.rs` (`RT-08`) (`SYLLOG_M1_ARITHMETIC_PARITY_REPORT.md`). |
| `M1-G09` | Positive & negative conformance | `LOCAL_TEST_PASS` | `syllog-spec-tests` `conformance.rs` + `ownership.rs` + `effects.rs` + `test_inspect.rs` + `SYLLOG_M1_EXECUTABLE_PROFILE_MATRIX.md` granular traceability matrix. |
| `M1-G10` | Stable accurate diagnostics | `LOCAL_TEST_PASS` | JSON schema v1, `diagnostics.rs`, `compilation.rs` (`SYL0xxx`–`SYL3xxx`). |
| `M1-G11` | Backward compatibility | `LOCAL_TEST_PASS` | `SEC-10` pre-upgrade `ed25519-dalek 2.2.0` fixture + edition `2026` compatibility. |
| `M1-G12` | Dependency security | `LOCAL_TEST_PASS` | `cargo deny check` (`0.20.2`) green (`wasmtime 36.0.24` clears `RUSTSEC-2026-0646`/`0648`); zero suppressions. |
| `M1-G13` | Pinned toolchain compatibility | `LOCAL_TEST_PASS` | `rustc 1.88.0 (6b00bc388 2025-06-23)` (`rust-toolchain.toml`). |
| `M1-G14` | Complete local canonical CI | `LOCAL_TEST_PASS` | `bash scripts/ci.sh` exits `0` on final successor candidate. |
| `M1-G15` | Hosted platform qualification | `PENDING` | Historical `0959d2d` passed Run `47553454945` (3/3 `SUCCESS`); fresh 3-OS CI run required for successor commit on PR #7. |
| `M1-G16` | Independent qualification | `NOT_YET_PERFORMED` | External reviewer reproduction and sign-off required; never self-certified. |

## Progression Decision

**`CONDITIONAL_GO`** — All 14 local M1 engineering gates (`M1-G01`–`M1-G14`) pass on the `SYLLOG-M1-FINAL-CORRECTION-01` successor candidate; `M1-G15` (three-platform hosted CI for the successor commit) and `M1-G16` (independent qualification) remain mandatory before M1 closure and unconditional `GO` into M2 implementation.
