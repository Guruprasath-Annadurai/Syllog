# Syllog IQ-02 Acceptance Matrix (`M1-G01`–`M1-G16`)

**Reviewed Candidate Commit:** `337a2431275a18f20e4234aacd93ddd000ae5952`  
**Reviewed Candidate Tree:** `490134c2e9325b94a8815fe28b2c5b749d3b8195`  
**Hosted CI Run:** [`47636362773`](https://github.com/Guruprasath-Annadurai/Syllog/actions/runs/47636362773)  
**Date:** 2026-12-06

---

| Gate | Requirement | IQ-02 Disposition | Independent Evidence |
| --- | --- | --- | --- |
| `M1-G01` | Source provenance | `PASS` | Ancestry verified from `main` (`1a6fe307`) through `d631453` -> `e10f26e` -> `337a243`; Mac candidate `15bf4dae` absent (`HTTP 422`). |
| `M1-G02` | Executable profile | `PASS` | `docs/syllog-0.1-executable-profile.md`, `ADR 0003`, `executable.rs` (`SYL3003` fail-closed). |
| `M1-G03` | Parser and grammar | `PASS` | `syllog-parser` + `spec/cases/manifest.json` (28 cases) passed in `/tmp/syllog-iq-02`. |
| `M1-G04` | Type-system correctness | `PASS` | `syllog-semantic` + literal-left `infer_binary` coverage passed. |
| `M1-G05` | Ownership and effects | `PASS` | 25 ownership tests + 3 effect tests + `RT-06` manifest denial passed. |
| `M1-G06` | HIR/MIR consistency | `PASS` | `hir_lowering`, `mir_lowering`, `ProgramIndex::functions` passed. |
| `M1-G07` | Mandatory IR verification | `PASS` | `IQ-DEF-02` fixed; `verification.rs` (11/11) + `iq02_challenge` `DISC-01`–`DISC-13` passed. |
| `M1-G08` | Interpreter/Wasm parity | `PASS` | `IQ-DEF-01` fixed; `ARITH-01`–`ARITH-18` (468 cases) + 256-case SplitMix64 + `AGG-01`–`AGG-10` passed. |
| `M1-G09` | Conformance coverage | `PASS` | `syllog-spec-tests`, `SYLLOG_M1_EXECUTABLE_PROFILE_MATRIX.md`, `==` vs `<` resolution verified. |
| `M1-G10` | Diagnostic accuracy | `PASS` | JSON schema v1, `SYL0xxx`–`SYL3xxx` diagnostics verified. |
| `M1-G11` | Backward compatibility | `PASS` | `SEC-10` pre-upgrade `ed25519-dalek` fixture + edition `2026` compatibility verified. |
| `M1-G12` | Dependency security | `PASS` | `cargo deny check` (`0.20.2`) exit `0` (`wasmtime 36.0.24`), `deny.toml` unchanged (`ignore = []`). |
| `M1-G13` | Pinned toolchain | `PASS` | `rustc 1.88.0 (6b00bc388 2025-06-23)` verified. |
| `M1-G14` | Local canonical verification | `PASS` | `bash scripts/ci.sh` exit `0` (`248 passed, 0 failed, 2 ignored`). |
| `M1-G15` | Hosted platform qualification | `PASS` | Run `47636362773`: `ubuntu-latest` (`146040353014`), `macos-latest` (`146040353022`), `windows-latest` (`146040352777`) all `success`. |
| `M1-G16` | Independent qualification | `PASS` | `SYLLOG-M0-M1-IQ-02` completed on `337a243` with AI independence limit disclosed. |
