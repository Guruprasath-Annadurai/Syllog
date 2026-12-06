# Syllog IQ Reproduction Evidence (`SYLLOG-M0-M1-IQ-01`)

**Reviewed Candidate Commit:** `d631453497dd5b8946ad2afe17c5bc229c337aa9`  
**Reviewed Candidate Tree:** `de2fc4ef8e36d55bbdb1ad6b9d57ff04baa390ec`  
**Isolated Review Worktree:** `/tmp/syllog-iq-01` (clean detached checkout of `d631453`)  
**Date:** 2026-12-06

---

## 1. Toolchain & Candidate Identity

```text
rustc 1.88.0 (6b00bc388 2025-06-23)
cargo-deny 0.20.2
HEAD: d631453497dd5b8946ad2afe17c5bc229c337aa9
TREE: de2fc4ef8e36d55bbdb1ad6b9d57ff04baa390ec
Cargo.lock SHA-256: 437ed7b3e12c910cd2c11784b1143ab091c24b66ac93fb366cac295d11431b49
git diff main..d631453497dd5b8946ad2afe17c5bc229c337aa9 -- deny.toml rust-toolchain.toml -> (empty)
Changed files vs main: 66 files changed, 6745 insertions(+), 353 deletions(-)
```

## 2. Canonical Gate Exit Codes (`/tmp/syllog-iq-01`)

- `cargo fmt --all -- --check`: `FMT_EXIT=0`
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`: `CLIPPY_EXIT=0`
- `cargo test --workspace --all-targets --all-features`: `TEST_EXIT=0` (`TEST_BINARIES=62 PASSED=240 FAILED=0 IGNORED=2`)
- `cargo build --workspace --all-targets --all-features`: `BUILD_EXIT=0`
- `cargo deny check`: `DENY_EXIT=0` (`advisories ok, bans ok, licenses ok, sources ok`)
- `bash scripts/ci.sh`: `CI_SH_EXIT=0`

## 3. Hosted Three-Platform CI Verification (`47558363447`)

- `headSha`: `d631453497dd5b8946ad2afe17c5bc229c337aa9`
- `status`: `completed`, `conclusion`: `success`
- `workspace (ubuntu-latest)` (`145793692660`): `success`
- `workspace (windows-latest)` (`145793692919`): `success`
- `workspace (macos-latest)` (`145793693009`): `success`

## 4. Independent Challenge Harness Output (`/tmp/syllog_iq_challenge`)

```text
INDEPENDENT_ARITH_ORACLE_PASS=256
CHALLENGE_PAYLOAD_AGG_EQ: verify=true interp=Ok(ExecutionResult { value: Bool(false), stdout: [], drops_executed: 0 }) emit_ok=true wasm=Some(Ok(1))
CHALLENGE_DISCRIMINANT_ON_I64: verify=true interp=Err(Trap { message: "discriminant read requires an aggregate or boolean" }) emit_ok=true wasm=Some(Ok(42))
```
