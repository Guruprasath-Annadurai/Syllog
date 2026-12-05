# Syllog M0 Independent Review Handoff

**Programme:** `SYLLOG-M0-M1-CONVERGENCE-MEGA-02` | **Roadmap:** `SYLLOG-MR-02 v2.0` | **Architecture:** `v1.1`

**Date:** 2026-12-05

**Purpose:** Provide an independent reviewer with exact candidate identities,
reproduction commands, security controls, and open verification boundaries for
Milestone M0 (`Repository truth and reproducible baseline`) without
self-certifying independent qualification.

---

## 1. Exact Candidate Identities

| Candidate | Commit SHA | Tree SHA | Hosted CI Status |
| --- | --- | --- | --- |
| Protected `main` baseline | `1a6fe3074d6545abe367997a9ef05ed468d00512` | `9173d8c9c3566f8375a35bb1a92b14f0236e8f8b` | Fails `cargo deny check` (18 RustSec advisories + 1 yanked crate) |
| Documentation baseline PR [#4](https://github.com/Guruprasath-Annadurai/Syllog/pull/4) (`opencode/syllog-omega-win-01`) | `6aed66cf4c865efa0a5db8a69e0245a71b8dbd5b` | `e625c2b08a7db49753881f3f6a9931f4770a1975` | Runs `47326667006`, `47329305259` failed at `cargo deny check` as expected |
| Security PR [#5](https://github.com/Guruprasath-Annadurai/Syllog/pull/5) prior 3-OS pass (`opencode/syllog-omega-win-02-security`) | `7607170528dd1eaa73ea90f336b5cf7e0e4686b2` | `00e31b5965b5c8d0e58c972e73bd2afac9fadec6` | Run [`47337706564`](https://github.com/Guruprasath-Annadurai/Syllog/actions/runs/47337706564) — 3/3 `SUCCESS` (before `RUSTSEC-2026-0646`/`0648` publication) |
| Security PR [#5](https://github.com/Guruprasath-Annadurai/Syllog/pull/5) tip (`opencode/syllog-omega-win-02-security`) | `76e84143f077750f9ea3cc968cd498a3b2d5a330` | `fbeb754b4d3f51d6faa7f1854a23706b6330b40c` | Run [`47402715949`](https://github.com/Guruprasath-Annadurai/Syllog/actions/runs/47402715949): Ubuntu (`145285101031`) & Windows (`145285101880`) `SUCCESS`; macOS initially cancelled (`145285101531`) and on bounded retry (`145773119236`) `FAILED` at `cargo deny check` due to newly published `wasmtime 36.0.21` advisories `RUSTSEC-2026-0646` & `RUSTSEC-2026-0648` |
| Governance PR [#6](https://github.com/Guruprasath-Annadurai/Syllog/pull/6) (`governance/syllog-architecture-v1.1`) | `239a231c4dea9141cb2e5727882962d6554dc66c` | `d8cba4fa413ae10c9d92b996ecbb40c804520c16` | Run [`47407388741`](https://github.com/Guruprasath-Annadurai/Syllog/actions/runs/47407388741) — 3/3 `SUCCESS` (historical before `RUSTSEC-2026-0646`/`0648`) |
| **Current M0/M1 convergence branch (`antigravity/syllog-m1-convergence-mega02`)** | See active branch PR / commit SHA | See active branch tree SHA | Remediates `RUSTSEC-2026-0646` and `RUSTSEC-2026-0648` via `wasmtime 36.0.24` (`Cargo.lock` SHA-256 `437ed7b3e12c910cd2c11784b1143ab091c24b66ac93fb366cac295d11431b49`); see `SYLLOG_HOSTED_CI_EVIDENCE.md` for live run status |

## 2. Security & Policy Verification Checklist for Independent Reviewer

1. **Pinned Toolchain & Policy Integrity:**
   - `rust-toolchain.toml` pins `channel = "1.88.0"` (`rustc 1.88.0 (6b00bc388 2025-06-23)`).
   - `cargo-deny` version is pinned to `0.20.2`.
   - `deny.toml` has `ignore = []` (zero advisory suppressions).
   - `Cargo.toml` enforces `unsafe_code = "forbid"` across all workspace crates.
2. **Cryptographic & Registry Security (`SEC-01`–`SEC-10`):**
   - `crates/syllog-registry-client/tests/security_qualification.rs`
   - `crates/syllog-registry-client/tests/fixtures/pre_upgrade_signed_publish.json`
   - Verifies Ed25519 `3.0.0` signature generation/verification, tampered signatures, payload tampering, wrong public keys, malformed lengths, SHA-256 content addressing, namespace authorization, anti-replay nonces, version immutability, and backward compatibility with `ed25519-dalek 2.2.0` signatures.
3. **Runtime Sandbox Security (`RT-01`–`RT-08`, `RT-06b`):**
   - `crates/syllog-runtime/tests/runtime_qualification.rs`
   - `crates/syllog-codegen-wasm/tests/runtime_consistency.rs`
   - Verifies Wasmtime `36.0.24` execution, malformed module rejection, fuel exhaustion, memory limits, unauthorized host import denial, capability manifest enforcement & fail-closed malformed manifest rejection, trap propagation, and interpreter/Wasm parity.
4. **Transport & Credential Confidentiality (`NET-01`–`NET-06`):**
   - `crates/syllog-registry-client/tests/transport_security_qualification.rs`
   - `crates/syllog-registry-client/src/transport.rs`
   - `crates/syllog-proxy/src/http_transport.rs`
   - Verifies `rustls 0.23.46`, `rustls-webpki 0.103.16`, `webpki-roots 1.0.10`, `url 2.5.9`, `tokio 1.53.3`, redirect denial (`Policy::none()`), sensitive `Authorization` header validation without secret leakage, and strict `https` / loopback `http` (including `[::1]`) enforcement.

## 3. Reproduction Commands

```bash
git clone https://github.com/Guruprasath-Annadurai/Syllog.git
cd Syllog
git fetch --all --prune
git switch antigravity/syllog-m1-convergence-mega02
rustup toolchain install 1.88.0 --profile minimal --component rustfmt,clippy
cargo +1.88.0 install --locked cargo-deny --version 0.20.2
bash scripts/ci.sh
```

## 4. Independent Qualification Status

- **Current status:** `NOT_YET_PERFORMED` (`CONDITIONAL_GO` only for non-conflicting M1/M2 engineering).
- M0 cannot be marked `INDEPENDENTLY_QUALIFIED` until an independent reviewer reproduces `bash scripts/ci.sh` on the exact candidate commit/tree and signs off on the security and supply-chain evidence.
