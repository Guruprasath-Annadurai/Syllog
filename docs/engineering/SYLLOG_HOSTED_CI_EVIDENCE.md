# Syllog Hosted CI Evidence — Windows Documentation Checkpoint

**Workstream:** `opencode/syllog-omega-win-01`

**Recorded:** 2026-12-04

**Commit under test:** `e762daf1a9ab2468d9c9b2808165c424e1b72344`

**Tree under test:** `c0321d7027b08dec0c4b652ed52301ad900748a0`

**Pull request:** <https://github.com/Guruprasath-Annadurai/Syllog/pull/4>
(draft; not merged)

**Hosted CI run:** <https://github.com/Guruprasath-Annadurai/Syllog/actions/runs/47326667006>

**Workflow:** `CI` (`workspace` job matrix)

**Run conclusion:** `failure`

## 1. Verified result by operating system

All three matrix jobs were inspected from their hosted logs. This section records
what the logs prove; it is not a prediction.

| OS | Job ID | Started (UTC) | Completed (UTC) | Conclusion | Failing step |
| --- | --- | --- | --- | --- | --- |
| Ubuntu | `145019458221` | 11:36:04 | 11:40:16 | `failure` | `Run repository gates` (step 7) |
| Windows | `145019457996` | 11:36:06 | 11:41:37 | `failure` | `Run repository gates` (step 7) |
| macOS | `145019457699` | 11:36:04 | 11:43:03 | `failure` | `Run repository gates` (step 7) |

In every job, steps 1–6 completed successfully:

1. `Set up job`
2. `Check out source`
3. `Install pinned Rust toolchain`
4. `Cache Cargo inputs and build outputs`
5. `Cache cargo-deny`
6. `Install pinned cargo-deny`

The logs show Rust `1.88.0 (6b00bc388 2025-06-23)` installed from the official
distribution in each job. The workflow pins `cargo-deny` 0.20.2 and Rust 1.88.0.

## 2. Failing command

The `Run repository gates` step runs `bash scripts/ci.sh`. Its steps before
`cargo deny check` succeeded on all three hosts:

| Gate | Ubuntu | Windows | macOS |
| --- | --- | --- | --- |
| `cargo fmt --all -- --check` | PASS (reached Clippy) | PASS (reached Clippy) | PASS (reached Clippy) |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | PASS | PASS | PASS |
| `cargo test --workspace --all-targets --all-features` | PASS | PASS | PASS |
| `cargo build --workspace --all-targets --all-features` | PASS | PASS | PASS |
| `cargo deny check` | **FAIL** | **FAIL** | **FAIL** |

Exact cargo-deny summary line from all three logs:

```text
advisories FAILED, bans ok, licenses ok, sources ok
```

The step then reports:

```text
##[error]Process completed with exit code 1.
```

The failure is therefore a verified advisory-policy failure, not a compile,
formatting, Clippy, test, or platform failure. The same 18 advisory entries and
the same locked versions appear in each OS log. One additional non-fatal
`warning[yanked]` for `pin-project-lite` was reported; it did not cause the
failure.

## 3. Test totals

All three operating systems produced the same test totals:

| Metric | Value |
| --- | --- |
| Passed | 174 |
| Failed | 0 |
| Ignored | 2 |
| Test binaries | 57 |

The two ignored tests are recorded separately because they are not passes:

| Test | Ignore reason | Status |
| --- | --- | --- |
| `openai_live_stream_returns_at_least_one_token` | Requires `SYLLOG_LIVE_PROVIDER_TESTS=1` and isolated OpenAI quota | `IGNORED` — not executed, not qualified |
| `anthropic_live_stream_returns_at_least_one_token` | Requires `SYLLOG_LIVE_PROVIDER_TESTS=1` and isolated Anthropic quota | `IGNORED` — not executed, not qualified |

Both are integration tests in `tests/provider-contract/tests/live_providers.rs`.
No credentials or provider quota were used in this workstream.

## 4. What is verified versus predicted

**Verified from hosted logs:**

- Ubuntu, Windows, and macOS all failed.
- The failing job step was `Run repository gates`.
- The failing command inside that step was `cargo deny check`.
- `advisories` failed while `bans`, `licenses`, and `sources` passed.
- Formatting, Clippy, all 174 executed tests, and the workspace build completed
  before the failure on all three hosts.
- The two provider tests were ignored, not passed.

**Predicted, not verified:**

- Updating the locked dependencies to patched releases is expected to clear the
  advisory findings and let the gate reach the two CLI checks.
- The dependency update may expose platform-specific compile or test
  regressions; those must be measured, not assumed absent.

No hosted run has yet been performed for the security branch. Its results must
be recorded separately and must not be inferred from this run.

## 5. Handling

PR #4 remains a draft and was not merged. The documentation commit is preserved.
Dependency remediation is performed on the separate branch
`opencode/syllog-omega-win-02-security`, created from the original main baseline
`1a6fe3074d6545abe367997a9ef05ed468d00512`.
