# Syllog Launch Acceptance

**Status:** Launch acceptance contract for Syllog 1.0. This document defines
what must be true before a public production release. It is not a release
approval.

**Baseline:** `main` at `1a6fe3074d6545abe367997a9ef05ed468d00512`.

**Date:** 2026-12-04.

## 1. Launch definition

Syllog 1.0 is a public, stable release of the language, compiler, runtime,
developer tools, and documented AI/training/research boundaries. Launch requires
all mandatory gates below to pass for one exact release-candidate commit and
tree. A green local test run, a green branch CI run, or an architecture document
is not sufficient.

## 2. Status vocabulary

| Status | Meaning |
| --- | --- |
| `IMPLEMENTED` | The capability exists in the release candidate. |
| `LOCAL_TEST_PASS` | The named command passed on the named host for the exact commit. |
| `HOSTED_CI_PASS` | The hosted CI matrix passed for the exact commit. |
| `INDEPENDENTLY_QUALIFIED` | An independent reviewer verified the claim. |
| `BLOCKED` | An external dependency prevents verification. |
| `FAILED` | A required gate failed. |
| `NOT_READY` | The gate is unmet; launch is prohibited. |

## 3. Mandatory launch gates

### G1 — Language and semantics

- [ ] Language 1.0 profile is frozen and versioned.
- [ ] Every accepted construct has defined semantics or a stable rejection.
- [ ] Interpreter and Wasm agree on the conformance corpus.
- [ ] MIR verification is mandatory before execution.
- [ ] Ownership, borrowing, effect, and async boundaries are documented with
      their exact limits.
- [ ] Diagnostic codes and JSON schema are versioned and stable within the
      edition.

**Evidence required:** conformance report, differential test log, known-limits
document, exact commit/tree.

**Current status:** `NOT_READY` — the executable subset is smaller than accepted
syntax and ownership/async work is incomplete.

### G2 — Compiler and developer tooling

- [ ] Package-wide compilation service is authoritative for CLI, dev server,
      test runner, and LSP.
- [ ] DEV-01 through DEV-10 pass on Linux, macOS, and Windows CI.
- [ ] Formatter and LSP protocols are versioned.
- [ ] Incremental invalidation is bounded and does not rebuild unrelated
      targets without a demonstrated dependency reason.
- [ ] Added/deleted/renamed sources produce correct diagnostics and no stale
      artifacts.
- [ ] Invalid source never reports a successful build.
- [ ] Runtime restart events correspond to a genuine lifecycle restart.

**Evidence required:** DEV matrix, watcher resource measurements, CLI/dev parity
report.

**Current status:** `NOT_READY` — `check` and `dev` are single-file; DEV-01–DEV-10
are not implemented as a complete suite.

### G3 — Runtime and security boundary

- [ ] Fuel, memory, host-import, and effect policies are enforced before and
      during execution.
- [ ] Foreign Wasm follows the same policy as generated Wasm.
- [ ] Sandbox escape, resource exhaustion, and malformed-manifest tests pass.
- [ ] No unresolved critical/high security advisory.
- [ ] Security review covers the full trust boundary and deployment model.
- [ ] Incident-response and vulnerability-disclosure process is published.

**Evidence required:** security review, adversarial test log, advisory report,
incident-response plan.

**Current status:** `PARTIAL` — core Wasmtime 36.0.21 sandbox (`RT-01`–`RT-08`),
registry signature verification (`SEC-01`–`SEC-10`), and HTTP/TLS transport
checks (`NET-01`–`NET-06`) pass; full 1.0 threat-model review and launch
hardening remain incomplete.

### G4 — Supply chain and release provenance

- [x] Cargo.lock is committed and reproducible (`9898ad147c8020dad102f9a67131ba8520be4a1d4ddc01856a7b47c9a0014bf6` on the M0 security branch).
- [x] cargo-deny 0.20.2 passes with no new suppressions (`ignore = []`).
- [x] Rust 1.88.0 builds the M0 security branch cleanly.
- [ ] Release artifacts are reproducible and checksummed.
- [ ] SBOM and signed provenance are published.
- [ ] Registry archives, signatures, and package formats are independently
      verified.
- [x] No credentials or private data are present in repository artifacts.

**Evidence required:** cargo-deny report, reproducible-build log, SBOM,
provenance attestation, signature verification report.

**Current status:** `PARTIAL` — all 18 baseline RustSec advisories and 1 yanked
package are remediated (`advisories ok, bans ok, licenses ok, sources ok`) on
`opencode/syllog-omega-win-02-security` (PR #5), but 1.0 release binaries, SBOM,
signed provenance, and independent supply-chain verification do not yet exist.

### G5 — AI, Train, Collective, Discovery, and Lab

- [ ] Typed agent graphs execute end-to-end with enforced budgets and
      capabilities.
- [ ] Provider portability and credential-redaction contracts pass.
- [ ] Training plans, datasets, checkpoints, and evaluation are reproducible.
- [ ] Collective identity, quorum, evidence, and stop control pass independent
      review.
- [ ] Discovery candidates are sandboxed, reproducible, and human-reviewed
      before promotion.
- [ ] Lab experiments are reproducible from versioned specs and artifacts.
- [x] No claim of AGI or ASI is made.
- [x] `evo`/`asi_loop` remain post-1.0 and are not enabled in the stable channel.

**Evidence required:** pillar acceptance reports, independent reproduction,
threat models, promotion/rollback records.

**Current status:** `PROPOSED` — Train, Collective, Discovery, and Lab have no
implementation. AI has provider/pipeline prototypes but no compiled end-to-end
agent graph.

### G6 — Documentation and operations

- [ ] Architecture, roadmap, milestone register, and launch acceptance are
      current for the release candidate.
- [ ] Installation, upgrade, migration, and rollback guides are tested.
- [ ] Supported platforms and known limitations are accurate.
- [ ] Operator security guidance and capability policy are documented.
- [ ] Release notes and changelog are complete.
- [ ] Support and deprecation policy is published.

**Evidence required:** docs review, clean-install test log, migration test log.

**Current status:** `PARTIAL` — M0 baseline and security documentation exist;
1.0 launch docs and migration guides are incomplete.

### G7 — Hosted CI matrix

- [ ] Linux, macOS, and Windows hosted CI pass for the exact 1.0 release candidate.
- [x] CI uses Rust 1.88.0 and cargo-deny 0.20.2.
- [x] No required job is skipped, muted, or allowed to fail.
- [ ] CI evidence includes commit, tree, run URL, and release artifact hashes.

**Evidence required:** three hosted run URLs and logs for the exact release commit.

**Current status:** `PARTIAL` — hosted three-OS CI passed on
`opencode/syllog-omega-win-02-security` (run `47337706564` on commit `7607170`,
plus subsequent PR #5 runs; see [`SYLLOG_HOSTED_CI_EVIDENCE.md`](SYLLOG_HOSTED_CI_EVIDENCE.md)),
but no Syllog 1.0 release candidate exists yet. The Mac OMEGA-01 candidate
remains absent and unverified.

### G8 — Independent qualification

- [ ] An independent reviewer reproduces the release candidate from the handoff.
- [ ] The reviewer verifies the security, supply-chain, and launch evidence.
- [ ] The reviewer signs a qualification report with findings and limitations.
- [x] The implementing agent does not self-certify.

**Evidence required:** signed independent qualification report.

**Current status:** `NOT_READY` — no independent review has been performed.

## 4. Launch evidence table

| Gate | Required evidence | Current status |
| --- | --- | --- |
| G1 Language | Conformance + differential logs | `NOT_READY` |
| G2 Tooling | DEV-01–DEV-10 + parity report | `NOT_READY` |
| G3 Security | Review + adversarial logs | `PARTIAL` |
| G4 Supply chain | deny (`PASS`) + SBOM + provenance (`MISSING`) | `PARTIAL` |
| G5 Pillars | Pillar acceptance reports | `PROPOSED` |
| G6 Documentation | Docs + install/migration tests | `PARTIAL` |
| G7 Hosted CI | M0 three-OS `PASS`; 1.0 candidate `NOT_READY` | `PARTIAL` |
| G8 Independent | Signed review | `NOT_READY` |

## 5. No-go criteria

Launch is prohibited if any of the following is true:

- Any mandatory gate is `FAILED`, `BLOCKED`, `NOT_READY`, or unverified.
- A green local result is substituted for hosted CI or independent review.
- The release candidate differs from the tested commit/tree.
- Cargo.toml/Cargo.lock or the toolchain pin was changed without review.
- A security advisory is suppressed without documented approval.
- The Mac OMEGA-01 candidate is presented as verified without its own evidence.
- Any document claims AGI/ASI achievement or production readiness without the
  required evidence.
- Credentials, private data, or unsupported claims are present in artifacts.

## 6. Sign-off

| Role | Responsibility | Required |
| --- | --- | --- |
| Release engineer | Builds candidate, records hashes, runs gates | Yes |
| Security reviewer | Reviews trust boundaries and advisories | Yes |
| Independent qualifier | Reproduces and signs the evidence | Yes |
| Founder/CTO | Authorizes release after gates | Yes |

The implementing agent may fill the release-engineer role but cannot fill the
independent-qualifier role.

## 7. Current verdict

**NOT_LAUNCH_READY / NO_GO for Syllog 1.0.** The baseline is an experimental
compiler/runtime with meaningful tests and prototypes, not a production launch
candidate. The Windows parallel workstream does not change the Mac OMEGA-01
`NO_GO` verdict.

## 8. Architecture v1.1 — Systems release boundary

Syllog Systems is founder-approved strategic scope, not evidence of a native production backend. M0–M11 and all G1–G8 gates remain mandatory. Full native parity, self-hosting and Rust dependency retirement are not mandatory for 1.0. Any native capability actually shipped must have its own supported-target conformance, ABI, memory/concurrency safety, capability enforcement, provenance and independent review evidence. Unqualified native features remain experimental or excluded. See [SYLLOG_SYSTEMS_PROGRAMME.md](SYLLOG_SYSTEMS_PROGRAMME.md).

The exact security tip `76e84143f077750f9ea3cc968cd498a3b2d5a330` has Ubuntu and Windows PASS and macOS CANCELLED in [run 47402715949](https://github.com/Guruprasath-Annadurai/Syllog/actions/runs/47402715949), as observed during the CTO review. Full hosted CI on this tip and independent qualification remain pending; the earlier three-OS pass belongs only to `7607170528dd1eaa73ea90f336b5cf7e0e4686b2`.

## 9. Final launch roadmap v2.0 — supplemental mandatory release evidence

The controlling [SYLLOG-MR-02](SYLLOG_MASTER_ROADMAP_TO_V1.md) preserves G1–G8 and adds explicit reference workflow and adoption evidence: five independently reproduced reference applications (CLI, data processor, HTTP API, AI inference, controlled research/training); actual local model invocation from compiled .syl; real CPU training, checkpoint/resume and evaluation; bounded collective and discovery demonstrations; integrated Lab reproduction; target ten external beta developers with completion/feedback and closure of critical defects. Missing mandatory evidence remains BLOCKED. Final RC must be exact-candidate qualified, signed/approved by independent reviewer and founder before authorized publication; verify public binaries/checksums/install after publication before issuing SYLLOG_1_0_PUBLIC_GA_QUALIFIED. Research preview APIs must be clearly scoped. Full self-hosting/native parity/Rust retirement are not 1.0 blockers. H2 2028 is a target only. Historical [x] items above are M0 evidence, not final RC passes; reverify every mandatory launch item for exact RC.
