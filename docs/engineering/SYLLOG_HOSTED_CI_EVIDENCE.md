# Syllog Hosted CI Evidence Ledger

**Repository:** <https://github.com/Guruprasath-Annadurai/Syllog>

**Baseline `main`:** `1a6fe3074d6545abe367997a9ef05ed468d00512`
(tree `9173d8c9c3566f8375a35bb1a92b14f0236e8f8b`)

**Pinned CI environment:** Rust `1.88.0 (6b00bc388 2025-06-23)`, `cargo-deny 0.20.2`

**Updated:** 2026-12-04

---

## 1. Security Foundation Run — `opencode/syllog-omega-win-02-security` (PR #5)

- **Commit under test:** `7607170528dd1eaa73ea90f336b5cf7e0e4686b2`
- **Tree under test:** `00e31b5965b5c8d0e58c972e73bd2afac9fadec6`
- **Pull request:** <https://github.com/Guruprasath-Annadurai/Syllog/pull/5> (draft)
- **Hosted CI run:** <https://github.com/Guruprasath-Annadurai/Syllog/actions/runs/47337706564>
- **Workflow:** `CI` (`workspace` three-OS matrix)
- **Overall run conclusion:** `success` (`HOSTED_CI_PASS` for commit `7607170528dd1eaa73ea90f336b5cf7e0e4686b2`)

### 1.1 Verified results by operating system

| OS | Job ID | Started (UTC) | Completed (UTC) | Conclusion | `cargo deny check` |
| --- | --- | --- | --- | --- | --- |
| Ubuntu (`ubuntu-latest`) | `145057224024` | 12:48:41 | 12:54:01 | `success` | `advisories ok, bans ok, licenses ok, sources ok` |
| macOS (`macos-latest`) | `145057224077` | 12:48:43 | 12:57:47 | `success` | `advisories ok, bans ok, licenses ok, sources ok` |
| Windows (`windows-latest`) | `145057223561` | 12:48:43 | 13:00:15 | `success` | `advisories ok, bans ok, licenses ok, sources ok` |

Every step in `bash scripts/ci.sh` passed on all three operating systems:

1. `cargo fmt --all -- --check` — `PASS`
2. `cargo clippy --workspace --all-targets --all-features -- -D warnings` — `PASS`
3. `cargo test --workspace --all-targets --all-features` — `PASS` (`193 passed, 0 failed, 2 ignored` across `60` test binaries on commit `7607170`)
4. `cargo build --workspace --all-targets --all-features` — `PASS`
5. `cargo deny check` — `PASS` (`advisories ok, bans ok, licenses ok, sources ok`)
6. `cargo run --quiet -p syllog-cli -- check examples/hello_agent.syl` — `PASS`
7. `cargo run --quiet -p syllog-cli -- check examples/semantic_frontend.syl --json` — `PASS`

### 1.2 Ignored tests (not passes)

| Test | File | Reason | Status |
| --- | --- | --- | --- |
| `openai_live_stream_returns_at_least_one_token` | `tests/provider-contract/tests/live_providers.rs` | Opt-in (`SYLLOG_LIVE_PROVIDER_TESTS=1`) + API credentials/quota | `IGNORED` |
| `anthropic_live_stream_returns_at_least_one_token` | `tests/provider-contract/tests/live_providers.rs` | Opt-in (`SYLLOG_LIVE_PROVIDER_TESTS=1`) + API credentials/quota | `IGNORED` |

---

## 2. Historical Documentation-Only Checkpoint Runs — `opencode/syllog-omega-win-01` (PR #4)

Preserved for audit traceability. Because PR #4 (`https://github.com/Guruprasath-Annadurai/Syllog/pull/4`)
was intentionally documentation-only and did not modify `Cargo.lock` or `deny.toml`,
both hosted runs failed at `cargo deny check` with the 18 baseline RustSec advisories:

| Commit | Tree | Hosted Run | Ubuntu | Windows | macOS | Conclusion |
| --- | --- | --- | --- | --- | --- | --- |
| `e762daf1a9ab2468d9c9b2808165c424e1b72344` | `c0321d7027b08dec0c4b652ed52301ad900748a0` | [`47326667006`](https://github.com/Guruprasath-Annadurai/Syllog/actions/runs/47326667006) | `failure` (`145019458221`) | `failure` (`145019457996`) | `failure` (`145019457699`) | `FAILED` at `cargo deny check` (174 passed, 2 ignored prior to gate stop) |
| `6aed66cf4c865efa0a5db8a69e0245a71b8dbd5b` | `e625c2b08a7db49753881f3f6a9931f4770a1975` | [`47329305259`](https://github.com/Guruprasath-Annadurai/Syllog/actions/runs/47329305259) | `failure` | `failure` | `failure` | `FAILED` at `cargo deny check` (documentation-only follow-up) |

---

## 3. Qualification boundary

- Hosted CI verification is recorded per exact commit SHA and tree SHA.
- Any subsequent commit pushed to `opencode/syllog-omega-win-02-security`
  requires its own fresh hosted three-OS CI run (recorded on PR #5 and in the
  milestone checkpoint report) before claiming `HOSTED_CI_PASS` for that commit.
- Hosted CI success does **not** constitute `INDEPENDENTLY_QUALIFIED`.
