# Syllog IQ-02 Reproduction Evidence (`SYLLOG-M0-M1-IQ-02`)

**Reviewed Candidate Commit:** `337a2431275a18f20e4234aacd93ddd000ae5952`  
**Reviewed Candidate Tree:** `490134c2e9325b94a8815fe28b2c5b749d3b8195`  
**Isolated Review Worktree:** `/tmp/syllog-iq-02`  
**Date:** 2026-12-06

---

## 1. Historical `IQ-01` Defect Reproduction (`d631453497dd5b8946ad2afe17c5bc229c337aa9`)

```text
CHALLENGE_PAYLOAD_AGG_EQ: verify=true interp=Ok(ExecutionResult { value: Bool(false), stdout: [], drops_executed: 0 }) emit_ok=true wasm=Some(Ok(1))
CHALLENGE_DISCRIMINANT_ON_I64: verify=true interp=Err(Trap { message: "discriminant read requires an aggregate or boolean" }) emit_ok=true wasm=Some(Ok(42))
```

## 2. Canonical Gate Exit Codes on `337a2431275a18f20e4234aacd93ddd000ae5952`

- `rustc 1.88.0 (6b00bc388 2025-06-23)`, `cargo-deny 0.20.2`
- `Cargo.lock` SHA-256: `437ed7b3e12c910cd2c11784b1143ab091c24b66ac93fb366cac295d11431b49`
- `cargo fmt --all -- --check`: `FMT_EXIT=0`
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`: `CLIPPY_EXIT=0`
- `cargo test --workspace --all-targets --all-features`: `TEST_EXIT=0` (`TEST_BINARIES=62 PASSED=248 FAILED=0 IGNORED=2`)
- `cargo build --workspace --all-targets --all-features`: `BUILD_EXIT=0`
- `cargo deny check`: `DENY_EXIT=0` (`advisories ok, bans ok, licenses ok, sources ok`)
- `bash scripts/ci.sh`: `CI_SH_EXIT=0`

## 3. Hosted CI Run [`47636362773`](https://github.com/Guruprasath-Annadurai/Syllog/actions/runs/47636362773)

- `headSha`: `337a2431275a18f20e4234aacd93ddd000ae5952`
- `status`: `completed`, `conclusion`: `success`
- `workspace (windows-latest)` (`146040352777`): `success`
- `workspace (ubuntu-latest)` (`146040353014`): `success`
- `workspace (macos-latest)` (`146040353022`): `success`

## 4. Independent `iq02_challenge` Output (`--locked`, `337a2431275a18f20e4234aacd93ddd000ae5952`)

```text
cargo run --locked --manifest-path docs/engineering/iq02_challenge/Cargo.toml
IQ02_CHALLENGE_ALL_PASS ref_interp=Reference(I64(42)) ref_wasm=42
CHALLENGE_EXIT=0
```
