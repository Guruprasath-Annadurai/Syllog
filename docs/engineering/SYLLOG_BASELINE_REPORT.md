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
are not passes. This is a verified hosted failure on the untouched lockfile, not
a prediction.

### 5.2 Follow-up remediation (`SYLLOG-OMEGA-WIN-02`, Draft PR #5)

On `opencode/syllog-omega-win-02-security`
(<https://github.com/Guruprasath-Annadurai/Syllog/pull/5>), the 18 RustSec
advisories and 1 yanked package documented above were remediated using minimal
compatible updates (`ed25519-dalek 3.0.0`, `curve25519-dalek 5.1.0`,
`rustls 0.23.46`, `rustls-webpki 0.103.16`, `webpki-roots 1.0.10`,
`tokio 1.53.3`, `url 2.5.9`, `wasmtime 36.0.21`, `pin-project-lite 0.2.19`)
without modifying `deny.toml` or `rust-toolchain.toml`. Qualification suites
`SEC-01`–`SEC-10`, `RT-01`–`RT-08`, and `NET-01`–`NET-06` were added alongside
registry/provider HTTP URL and bearer-header hardening, bringing the canonical
gate `bash scripts/ci.sh` to exit `0` (`200 passed, 0 failed, 2 ignored` across
`61` test binaries). Full details are in
[`SYLLOG_SECURITY_REMEDIATION_REPORT.md`](SYLLOG_SECURITY_REMEDIATION_REPORT.md)
and [`SYLLOG_HOSTED_CI_EVIDENCE.md`](SYLLOG_HOSTED_CI_EVIDENCE.md).

## 6. Test inventory

The workspace contains integration test suites, crate unit tests, and the spec
corpus (61 test binaries, 200 passing tests and 2 ignored live-provider tests on
`opencode/syllog-omega-win-02-security`, up from 57 binaries / 174 passing on
`1a6fe3074d6545abe367997a9ef05ed468d00512`). Relevant coverage includes:

- parser spans and malformed syntax;
- semantic resolution, algebraic types, match exhaustiveness, module visibility,
  cycles, and pipeline contracts;
- ownership, borrow, effect, HIR, MIR, async, and incremental database contracts;
- interpreter/Wasm conformance, `RT-01`–`RT-08`, and runtime sandbox policy;
- package resolution, lockfiles, cache/vendor, `SEC-01`–`SEC-10` registry
  signatures (including pre-upgrade `ed25519-dalek 2.2.0` compatibility), and
  `NET-01`–`NET-06` HTTP/TLS/URL transport boundaries;
- CLI diagnostics, build/run, project creation, dev events, package workflows,
  and test/inspect commands;
- governance and standard-library conformance.

The repository does not yet contain the six Mac Bool regression tests, the
complete `DEV-01`–`DEV-10` suite, a formatter, an LSP, or a package-wide
`check`/`dev` implementation.

## 7. Known defects and limitations

1. `syllog check` compiles one file; it does not compile the package graph.
2. `syllog dev` fingerprints and compiles target files individually; shared
   sources, added/deleted/renamed files, and locked dependencies are not part of
   its rebuild graph.
3. The compiler database has incremental query tests but the dev server does not
   use it.
4. Ownership/borrowing is a safe subset, not Rust-equivalent; field-sensitive
   moves, general regions, reference mutation, and concurrency traits are
   incomplete on `main` (an unmerged `origin/layer-1-language-core` branch from
   August 2026 exists and requires M1 audit/reconciliation).
5. Async source execution and native backends are incomplete.
6. The standard library is a minimal bootstrap surface.
7. Provider adapters and pipeline execution are Rust prototypes; `.syl` agent
   declarations do not lower to an executable provider graph.
8. The registry is a protocol/client prototype, not a production service.
9. No formatter, LSP, stable SDK, Component Model boundary, or release binaries.
10. Live provider tests (`2 ignored`) are opt-in and were not run.
11. The Mac OMEGA-01 candidate (`15bf4dae42b4edc72c5bdaf53757b5e729161eb6`) is
    inaccessible on GitHub and remains `NO_GO` until its own gates are verified.
12. Untouched `main` (`1a6fe30`) and documentation-only PR #4 fail at
    `cargo deny check` with 18 RustSec advisories; `opencode/syllog-omega-win-02-security`
    (PR #5) remediates all 18 advisories and passes `bash scripts/ci.sh` (exit `0`).

## 8. Security and supply chain

- `deny.toml` contains no advisory suppressions (`ignore = []`).
- The workspace forbids unsafe code (`unsafe_code = "forbid"`) and denies
  wildcard dependencies.
- Registry protocol uses Ed25519 signatures (`ed25519-dalek 3.0.0` on
  `opencode/syllog-omega-win-02-security`, verified compatible with `2.2.0`
  signatures via `SEC-10`), canonical archive checksums, namespace
  authorization, replay defense, immutable versions, redirect denial, and
  sensitive bearer-header handling.
- The runtime denies host imports by default and enforces fuel, memory, and
  effect manifests (`RT-01`–`RT-08`).
- No credentials or private datasets were added.
- `cargo-deny 0.20.2` is green on `opencode/syllog-omega-win-02-security`
  (`advisories ok, bans ok, licenses ok, sources ok`).

## 9. Mac OMEGA-01 separation

The original OMEGA-01 candidate (`15bf4dae42b4edc72c5bdaf53757b5e729161eb6`) on
the founder's Mac is not available on GitHub or in this Linux environment. This
branch independently remediated the lockfile advisories on top of `main`
(`1a6fe30`) and does **not** contain the Mac candidate's reported Bool-test MIR
fix, Wasm comparison ABI fix, or twelve compiler/package regression tests. No
Mac work is marked verified, and the Mac candidate's `NO_GO` remains unchanged.

## 10. Reproduction

```bash
git clone https://github.com/Guruprasath-Annadurai/Syllog.git
cd Syllog
git switch opencode/syllog-omega-win-02-security
rustup toolchain install 1.88.0 --profile minimal --component rustfmt,clippy
cargo +1.88.0 install --locked cargo-deny --version 0.20.2
bash scripts/ci.sh
```

## 11. Outstanding independent acceptance

The following require an independent reviewer and are not satisfied by this
report:

- independent reproduction of `bash scripts/ci.sh` on the exact PR #5 commit/tree;
- independent review of the `SYLLOG-OMEGA-WIN-02` lockfile diff and `SEC`/`RT`/`NET`
  qualification suites;
- review of the `DEV-01`–`DEV-10` contracts against the eventual M2 implementation;
- reconciliation with `origin/layer-1-language-core` and, when recovered, the
  Mac OMEGA-01 candidate (`15bf4dae42b4edc72c5bdaf53757b5e729161eb6`);
- launch acceptance in [`SYLLOG_LAUNCH_ACCEPTANCE.md`](SYLLOG_LAUNCH_ACCEPTANCE.md).
