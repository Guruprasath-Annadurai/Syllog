# Syllog IQ-02 M0 Security Requalification (`SYLLOG-M0-M1-IQ-02`)

**Reviewed Candidate Commit:** `337a2431275a18f20e4234aacd93ddd000ae5952`  
**Reviewed Candidate Tree:** `490134c2e9325b94a8815fe28b2c5b749d3b8195`  
**Hosted CI Run:** [`47636362773`](https://github.com/Guruprasath-Annadurai/Syllog/actions/runs/47636362773) (`completed` / `success` across `ubuntu-latest`, `macos-latest`, `windows-latest`)  
**Reviewer Identity & Independence Limits:** Independent Requalification Review conducted in isolated detached worktree `/tmp/syllog-iq-02` by AI session `Antigravity` (`SYLLOG-M0-M1-IQ-02`). **Disclosure:** A separate AI review session is not equivalent to external human security certification.  
**Date:** 2026-12-06

---

## 1. Pinned Toolchain & Policy Integrity

- **`rustc --version`:** `rustc 1.88.0 (6b00bc388 2025-06-23)`
- **`cargo deny --version`:** `cargo-deny 0.20.2`
- **`deny.toml` & `rust-toolchain.toml` vs `main` (`1a6fe3074d6545abe367997a9ef05ed468d00512`):** `git diff main..337a2431275a18f20e4234aacd93ddd000ae5952 -- deny.toml rust-toolchain.toml` is empty. Zero advisory suppressions (`ignore = []`).
- **`Cargo.lock` SHA-256:** `437ed7b3e12c910cd2c11784b1143ab091c24b66ac93fb366cac295d11431b49` (`wasmtime 36.0.24`).
- **`cargo deny check`:** Exit `0` (`advisories ok, bans ok, licenses ok, sources ok`).

## 2. Independent Reproduction of `SEC`, `RT`, and `NET` Suites

All 25 M0 security, runtime, and transport qualification tests passed on `337a2431275a18f20e4234aacd93ddd000ae5952` in `/tmp/syllog-iq-02`:
- **`SEC-01`–`SEC-10` (`crates/syllog-registry-client/tests/security_qualification.rs`):** 10/10 `ok`.
- **`RT-01`–`RT-08` & `RT-06b` (`crates/syllog-runtime/tests/runtime_qualification.rs`, `crates/syllog-codegen-wasm/tests/runtime_consistency.rs`):** 9/9 `ok`.
- **`NET-01`–`NET-06` (`crates/syllog-registry-client/tests/transport_security_qualification.rs`):** 6/6 `ok`.

## 3. M0 Disposition

**`PASS`** (all M0 technical, supply-chain, and 3-platform hosted CI gates reproduced on `337a2431275a18f20e4234aacd93ddd000ae5952`; external human security certification not yet performed).
