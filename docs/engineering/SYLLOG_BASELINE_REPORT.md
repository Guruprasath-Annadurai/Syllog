# Syllog Baseline Report

**Workstream:** `opencode/syllog-omega-win-01`

**Report date:** 2026-12-04

**Baseline branch:** `main`

**Baseline commit:** `1a6fe3074d6545abe367997a9ef05ed468d00512`

**Baseline tree:** `9173d8c9c3566f8375a35bb1a92b14f0236e8f8b`

**Baseline status:** Clean worktree before this workstream; no Cargo.toml or
Cargo.lock changes were made.

## 1. Executive summary

This report records the reproducible Windows/WSL2 baseline for the parallel
Syllog foundation workstream. It is not a verification of the Mac OMEGA-01
candidate. The baseline is an experimental Rust workspace with a real
compiler/runtime spine, package and registry prototypes, and provider/pipeline
prototypes. It is not production-ready and does not claim AGI or ASI.

The pinned toolchain is Rust 1.88.0 with rustfmt and clippy. Dependency policy is
enforced by cargo-deny 0.20.2. The canonical repository gate is
`bash scripts/ci.sh`.

## 2. Host environment

| Property | Value |
| --- | --- |
| Host | `DESKTOP-M0HSVEB` |
| Platform | Linux 6.18.58.1-microsoft-standard-WSL2, x86-64 |
| CPU | 16 logical processors |
| Memory | 15 GiB total, 4 GiB swap |
| Root filesystem | 1007 GiB, 804 GiB available at audit time |
| Windows volume | 638 GiB, 112 GiB available at audit time |
| Shell | Bash |
| Git | `/usr/bin/git` |
| GitHub CLI | `/usr/bin/gh`, authenticated as `Guruprasath-Annadurai` |
| C compiler | `/usr/bin/cc` (GCC) |
| Network | Official Rust distribution and GitHub reachable; crates.io API returned HTTP 403 to a bare `curl`, while Cargo registry access succeeded |

No elevated privileges were used. The toolchain was installed under the user's
home directory.

## 3. Toolchain installation

Installed from the official Rust distribution (`https://sh.rustup.rs`) with:

```bash
sh /tmp/rustup-init.sh -y \
  --default-toolchain 1.88.0 \
  --profile minimal \
  --component rustfmt,clippy
```

Verified:

```text
rustc 1.88.0 (6b00bc388 2025-06-23)
cargo 1.88.0 (873a06493 2025-05-10)
rustfmt 1.8.0-stable (6b00bc3880 2025-06-23)
clippy 0.1.88 (6b00bc3880 2025-06-23)
cargo-deny 0.20.2
```

The repository `rust-toolchain.toml` pin was preserved:

```toml
[toolchain]
channel = "1.88.0"
components = ["clippy", "rustfmt"]
profile = "minimal"
```

`rustup show active-toolchain` reports the repository override to
`1.88.0-x86_64-unknown-linux-gnu`.

cargo-deny was installed with:

```bash
cargo +1.88.0 install --locked cargo-deny --version 0.20.2
```

## 4. Baseline identity and dependency inventory

The baseline has 18 workspace members and 287 locked packages. Key pinned
dependencies in `Cargo.lock`:

| Dependency | Version |
| --- | --- |
| `wasmtime` | 36.0.13 |
| `reqwest` | 0.12.28 |
| `tokio` | 1.53.1 |
| `pest` | 2.8.8 |
| `serde` | 1.0.229 |
| `serde_json` | 1.0.151 |
| `sha2` | 0.10.9 |
| `toml` | 0.9.12+spec-1.1.0 |
| `ed25519-dalek` | 2.2.0 |
| `h2` | 0.4.16 |

The latest baseline commit updates `h2` from `0.4.15` to `0.4.16` for
`RUSTSEC-2026-0258`. The `Cargo.toml` requirement remains `ed25519-dalek = "2.2"`;
the Mac candidate's reported `ed25519-dalek` 3.0 upgrade is not present in this
baseline and is not verified here.

## 5. Canonical gate

Command:

```bash
export PATH="$HOME/.cargo/bin:$PATH"
cd /mnt/c/Users/PC/.copilot/repos/Syllog
bash scripts/ci.sh
```

The gate runs, in order:

1. `cargo fmt --all -- --check`
2. `cargo clippy --workspace --all-targets --all-features -- -D warnings`
3. `cargo test --workspace --all-targets --all-features`
4. `cargo build --workspace --all-targets --all-features`
5. `cargo deny check`
6. `cargo run --quiet -p syllog-cli -- check examples/hello_agent.syl`
7. `cargo run --quiet -p syllog-cli -- check examples/semantic_frontend.syl --json`

<!-- CI_EVIDENCE_START -->
**Baseline gate result: FAILED — exit code `1`.**

The gate stopped at `cargo deny check` because the current advisory database
reports 18 vulnerabilities in the locked dependency graph. Formatting, Clippy,
tests, and the workspace build completed successfully before that step.

| Step | Result | Evidence |
| --- | --- | --- |
| `cargo fmt --all -- --check` | PASS | Gate continued to Clippy |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | PASS | `Finished dev profile ... in 1m 47s` |
| `cargo test --workspace --all-targets --all-features` | PASS | 174 passed, 0 failed, 2 ignored across 57 test binaries |
| `cargo build --workspace --all-targets --all-features` | PASS | `Finished dev profile ... in 7m 06s` |
| `cargo deny check` | **FAIL** | `advisories FAILED, bans ok, licenses ok, sources ok`; exit `1` |
| `syllog check examples/hello_agent.syl` | PASS (run separately) | Exit `0`; 3 declarations checked |
| `syllog check examples/semantic_frontend.syl --json` | PASS (run separately) | Exit `0`; schema v1 success report |

The canonical script uses `set -e`, so the two CLI checks after `cargo deny`
were not reached by the script. They were executed separately and both exited
`0`.

### Advisory failures

No advisory suppression was added. The lockfile and policy were left unchanged
as required by the workstream directive. These findings require a separate,
authorized dependency-hardening change.

| Advisory | Locked package | Required resolution |
| --- | --- | --- |
| `RUSTSEC-2026-0620` | `curve25519-dalek` 4.1.3 | `>=5.1.0` |
| `RUSTSEC-2026-0285` | `rustls` 0.23.43 | `>=0.23.45` |
| `RUSTSEC-2026-0346` | `rustls` 0.23.43 | `>=0.23.46` |
| `RUSTSEC-2026-0348` | `rustls` 0.23.43 | `>=0.23.46` |
| `RUSTSEC-2026-0349` | `rustls` 0.23.43 | `>=0.23.46` |
| `RUSTSEC-2026-0382` | `rustls-webpki` 0.103.13 | `>=0.103.16, <0.104.0-alpha.1` or `>=0.104.0-alpha.8` |
| `RUSTSEC-2026-0386` | `tokio` 1.53.1 | `>=1.51.6, <1.52.0` or `>=1.53.3` |
| `RUSTSEC-2026-0592` | `url` 2.5.8 | `>=2.5.9` |
| `RUSTSEC-2026-0269` | `wasmtime` 36.0.13 | `>=36.0.14, <37.0.0` |
| `RUSTSEC-2026-0316` | `wasmtime` 36.0.13 | `>=36.0.16, <37.0.0` |
| `RUSTSEC-2026-0363` | `wasmtime` 36.0.13 | `>=36.0.18, <37.0.0` |
| `RUSTSEC-2026-0379` | `wasmtime` 36.0.13 | `>=36.0.19, <37.0.0` |
| `RUSTSEC-2026-0380` | `wasmtime` 36.0.13 | `>=36.0.19, <37.0.0` |
| `RUSTSEC-2026-0424` | `wasmtime` 36.0.13 | `>=36.0.20, <37.0.0` |
| `RUSTSEC-2026-0566` | `wasmtime` 36.0.13 | `>=36.0.21, <37.0.0` |
| `RUSTSEC-2026-0569` | `wasmtime` 36.0.13 | `>=36.0.21, <37.0.0` |
| `RUSTSEC-2026-0571` | `wasmtime` 36.0.13 | `>=36.0.21, <37.0.0` |
| `RUSTSEC-2026-0381` | `webpki-roots` 1.0.9 | `>=1.0.10` |

**Interpretation:** The baseline is not supply-chain green. The code gates pass
locally, but the canonical gate is correctly red. A green local test result must
not be presented as a full CI pass.
<!-- CI_EVIDENCE_END -->

### 5.1 Hosted three-OS finalization

The draft pull request for this documentation commit is
<https://github.com/Guruprasath-Annadurai/Syllog/pull/4>. Hosted CI run
<https://github.com/Guruprasath-Annadurai/Syllog/actions/runs/47326667006>
completed with conclusion `failure` for all three matrix jobs. Full job IDs,
timestamps, and log conclusions are recorded in
[`SYLLOG_HOSTED_CI_EVIDENCE.md`](SYLLOG_HOSTED_CI_EVIDENCE.md).

| OS | Job ID | Conclusion | Failing step |
| --- | --- | --- | --- |
| Ubuntu | `145019458221` | `failure` | `Run repository gates` — `cargo deny check` |
| Windows | `145019457996` | `failure` | `Run repository gates` — `cargo deny check` |
| macOS | `145019457699` | `failure` | `Run repository gates` — `cargo deny check` |

All three logs show formatting, Clippy, tests, and the workspace build passing
before `cargo deny check` reports `advisories FAILED, bans ok, licenses ok,
sources ok` and exits `1`. The 174-passed / 0-failed / 2-ignored totals match on
all three hosts. The two ignored tests are
`openai_live_stream_returns_at_least_one_token` and
`anthropic_live_stream_returns_at_least_one_token`; they were not executed and
are not passes. This is a verified hosted failure, not a prediction. The failure
cause is the same advisory set documented above.

## 6. Test inventory

The workspace contains 34 integration test files plus crate unit tests and the
spec corpus. Relevant coverage includes:

- parser spans and malformed syntax;
- semantic resolution, algebraic types, match exhaustiveness, module visibility,
  cycles, and pipeline contracts;
- ownership, borrow, effect, HIR, MIR, async, and incremental database contracts;
- interpreter/Wasm conformance and runtime sandbox policy;
- package resolution, lockfiles, cache/vendor, registry signatures, and HTTP
  transport;
- CLI diagnostics, build/run, project creation, dev events, package workflows,
  and test/inspect commands;
- governance and standard-library conformance.

The baseline does not contain the six Mac Bool regression tests, the complete
DEV-01–DEV-10 suite, a formatter, an LSP, or a package-wide `check`/`dev`
implementation.

## 7. Known defects and limitations

1. `syllog check` compiles one file; it does not compile the package graph.
2. `syllog dev` fingerprints and compiles target files individually; shared
   sources, added/deleted/renamed files, and locked dependencies are not part of
   its rebuild graph.
3. The compiler database has incremental query tests but the dev server does not
   use it.
4. Ownership/borrowing is a safe subset, not Rust-equivalent; field-sensitive
   moves, general regions, reference mutation, and concurrency traits are
   incomplete.
5. Async source execution and native backends are incomplete.
6. The standard library is a minimal bootstrap surface.
7. Provider adapters and pipeline execution are Rust prototypes; `.syl` agent
   declarations do not lower to an executable provider graph.
8. The registry is a protocol/client prototype, not a production service.
9. No formatter, LSP, stable SDK, Component Model boundary, or release binaries.
10. Live provider tests are ignored by default and were not run.
11. The Mac OMEGA-01 candidate is inaccessible in this environment and remains
    `NO_GO` until its own gates are verified.
12. Hosted three-OS CI for this branch is verified as `failure`; all three jobs
    stopped at `cargo deny check` with the advisory findings below. This is not
    a hosted pass.
13. The canonical gate fails at cargo-deny with 18 newly published RustSec
    advisories. The lockfile was not changed and no suppression was added.

## 8. Security and supply chain

- `deny.toml` contains no advisory suppressions (`ignore = []`).
- The workspace forbids unsafe code and denies wildcard dependencies.
- Registry protocol uses Ed25519 signatures, canonical archive checksums,
  namespace authorization, replay defense, and immutable versions.
- The runtime denies host imports by default and enforces fuel, memory, and
  effect manifests.
- No credentials or private datasets were added by this workstream.
- cargo-deny 0.20.2 is the pinned policy tool; no version substitution was made.
- **cargo-deny is not green.** The advisory database reports 18 vulnerabilities
  in the locked graph. `bans`, `licenses`, and `sources` pass; `advisories`
  fails. Remediation is a separate authorized dependency change.

## 9. Mac OMEGA-01 separation

The original OMEGA-01 candidate on the founder's Mac is not available here. This
baseline does not contain its uncommitted Bool-test correction, its six reported
regression tests, or its reported `ed25519-dalek` 3.0 upgrade. No Mac work is
marked verified. The Mac candidate's `NO_GO` remains unchanged.

## 10. Reproduction

```bash
git clone https://github.com/Guruprasath-Annadurai/Syllog.git
cd Syllog
git switch opencode/syllog-omega-win-01
rustup toolchain install 1.88.0 --profile minimal --component rustfmt,clippy
cargo +1.88.0 install --locked cargo-deny --version 0.20.2
bash scripts/ci.sh
```

## 11. Outstanding independent acceptance

The following require an independent reviewer and are not satisfied by this
report:

- reproduction of the canonical gate on the exact commit/tree;
- review and remediation of the 18 RustSec advisory findings;
- review of the dependency and advisory evidence;
- review of the DEV-01–DEV-10 contracts against the eventual implementation;
- three-OS hosted CI confirmation after advisory remediation (the current
  documented run is a verified failure);
- reconciliation with the Mac OMEGA-01 candidate;
- launch acceptance in [`SYLLOG_LAUNCH_ACCEPTANCE.md`](SYLLOG_LAUNCH_ACCEPTANCE.md).
