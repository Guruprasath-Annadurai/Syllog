# Syllog Milestone Register

**Status:** Authoritative milestone register for the seven-pillar program (architecture v1.1 / SYLLOG-FD-002). This is
a planning and evidence ledger, not a claim that any proposed milestone is
complete.

**Baseline:** `main` at `1a6fe3074d6545abe367997a9ef05ed468d00512`.

**Date:** 2026-12-04.

## Status vocabulary

| Status | Meaning |
| --- | --- |
| `IMPLEMENTED` | Code or document exists in the repository. |
| `LOCAL_TEST_PASS` | Relevant tests passed on the named host for the named commit. |
| `HOSTED_CI_PASS` | The hosted CI matrix passed for the exact commit. |
| `INDEPENDENTLY_QUALIFIED` | A reviewer independent of the implementer verified the claim. |
| `PARTIAL` | Some required implementation or evidence exists; the milestone is not complete. |
| `PROPOSED` | Design exists; no implementation or qualification exists. |
| `BLOCKED` | An external dependency prevents progress. |
| `FAILED` | A required test or gate failed. |
| `NOT_READY` | Launch or release criteria are unmet. |

A milestone cannot be promoted from `LOCAL_TEST_PASS` to
`INDEPENDENTLY_QUALIFIED` by the implementing agent.

---

## M0 — Repository truth and reproducible baseline

**Objective:** Establish an exact, reproducible, supply-chain-green baseline
with pinned tools, dependency policy, qualified cryptographic/runtime/transport
boundaries, truthful status, and no unverified cross-machine claims.

**Dependencies:** None.

**Implementation references:**
- `Cargo.toml` (`ed25519-dalek = "3.0"`) and `Cargo.lock` (SHA-256 `9898ad147c8020dad102f9a67131ba8520be4a1d4ddc01856a7b47c9a0014bf6`).
- `crates/syllog-registry-client/src/transport.rs` and `crates/syllog-proxy/src/http_transport.rs` (redirect denial, sensitive `Authorization` header enforcement, HTTPS/loopback scheme & IPv6 validation).
- `crates/syllog-registry-client/tests/security_qualification.rs` and `crates/syllog-registry-client/tests/fixtures/pre_upgrade_signed_publish.json` (`SEC-01`–`SEC-10`).
- `crates/syllog-runtime/tests/runtime_qualification.rs` and `crates/syllog-codegen-wasm/tests/runtime_consistency.rs` (`RT-01`–`RT-08`).
- `crates/syllog-registry-client/tests/transport_security_qualification.rs` (`NET-01`–`NET-06`).
- `docs/engineering/` architecture, roadmap, register, launch, baseline, security, hosted-CI, matrix, and handoff documents.

**Acceptance criteria & verification evidence:**
- `rustc --version` reports `1.88.0 (6b00bc388 2025-06-23)`.
- `cargo deny --version` reports `0.20.2`.
- Reproduced 18 RustSec advisories + 1 yanked crate on untouched `main` (`1a6fe3074d6545abe367997a9ef05ed468d00512`, tree `9173d8c9c3566f8375a35bb1a92b14f0236e8f8b`), exit `1`.
- `bash scripts/ci.sh` exits `0` on `opencode/syllog-omega-win-02-security`: `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` (`200 passed, 0 failed, 2 ignored` across `61` test binaries), `cargo build`, `cargo deny check` (`advisories ok, bans ok, licenses ok, sources ok`), and both CLI example checks pass with `Cargo.lock` unchanged.

**Security status:**
- All 18 RustSec advisories (`curve25519-dalek 5.1.0`, `ed25519-dalek 3.0.0`, `rustls 0.23.46`, `rustls-webpki 0.103.16`, `webpki-roots 1.0.10`, `tokio 1.53.3`, `url 2.5.9`, `wasmtime 36.0.21`) and `pin-project-lite 0.2.19` yanked warning remediated.
- Zero advisory suppressions (`deny.toml` unchanged, `ignore = []`); `unsafe_code = "forbid"` enforced; no credentials or secrets in committed artifacts.

**Candidate commits, trees, and pull requests:**
- Original `main` baseline: commit `1a6fe3074d6545abe367997a9ef05ed468d00512`, tree `9173d8c9c3566f8375a35bb1a92b14f0236e8f8b`.
- Documentation baseline checkpoint (`opencode/syllog-omega-win-01`, Draft PR [#4](https://github.com/Guruprasath-Annadurai/Syllog/pull/4)): commit `6aed66cf4c865efa0a5db8a69e0245a71b8dbd5b`, tree `e625c2b08a7db49753881f3f6a9931f4770a1975`.
- Initial security remediation & `SEC`/`RT` suite (`opencode/syllog-omega-win-02-security`, Draft PR [#5](https://github.com/Guruprasath-Annadurai/Syllog/pull/5)): commit `7607170528dd1eaa73ea90f336b5cf7e0e4686b2`, tree `00e31b5965b5c8d0e58c972e73bd2afac9fadec6`, plus the synchronized `SYLLOG-ANTIGRAVITY-TAKEOVER-01` tip recorded on Draft PR #5.

**Hosted CI status:**
- `HOSTED_CI_PASS` on Ubuntu (`145057224024`), macOS (`145057224077`), and Windows (`145057223561`) in run [`47337706564`](https://github.com/Guruprasath-Annadurai/Syllog/actions/runs/47337706564) for `7607170528dd1eaa73ea90f336b5cf7e0e4686b2`, with fresh three-OS CI executed on every subsequent push to PR #5 (see [`SYLLOG_HOSTED_CI_EVIDENCE.md`](SYLLOG_HOSTED_CI_EVIDENCE.md)).

**Independent qualification:** `NOT_YET_PERFORMED` — required before M0 is
marked `INDEPENDENTLY_QUALIFIED` or used as a 1.0 release input; never
self-certified by the implementing agent.

**Remaining limitations:**
- Two opt-in live provider tests (`openai_live_stream_returns_at_least_one_token`, `anthropic_live_stream_returns_at_least_one_token`) remain `IGNORED` (require external API credentials/quota).
- Mac OMEGA-01 candidate (`15bf4dae42b4edc72c5bdaf53757b5e729161eb6`) remains absent from GitHub and unverified (`NO_GO` unchanged).

**Current truthful status & progression decision:** `LOCAL_TEST_PASS` /
partial hosted CI on the security tip (pending `INDEPENDENTLY_QUALIFIED`) — **`CONDITIONAL_GO`** to
begin non-conflicting M1 language-freeze audit and M2 shared package-compilation
service preparation once PR #5 lands or branches from this security baseline.

---

## M1 — Language 0.1 core freeze

**Objective:** Freeze a coherent, versioned Syllog 0.1 subset that parses,
type-checks, verifies in MIR, and executes identically in the interpreter and
Wasm backend.

**Dependencies:** M0.

**Engineering deliverables:**
- Audit and reconcile existing unmerged `origin/layer-1-language-core` (`196c2d535350bd370d809c18f60c36d2c6ac8bcd`) against the M0 security baseline without silently dropping or claiming unverified Mac candidate (`15bf4dae42b4edc72c5bdaf53757b5e729161eb6`) work.
- Versioned language profile and edition rules.
- Frozen grammar/semantic contract with documented exclusions.
- Conformance corpus covering every frozen construct.
- Positive and negative tests for syntax, types, ownership, effects, and
  runtime behavior.
- Interpreter/Wasm differential test harness.
- Diagnostic compatibility policy.

**Acceptance tests:**
- Every frozen construct has at least one positive and one negative fixture.
- Interpreter and Wasm produce identical results for the frozen corpus.
- Invalid MIR is rejected before execution.
- Accepted-but-inexecutable syntax is either rejected with a stable diagnostic
  or explicitly excluded from the profile.
- UTF-8 span tests cover multi-byte source.

**Security requirements:**
- Parser/semantic fuzz and panic-resistance tests.
- MIR verifier corruption tests.
- No unsafe code (`unsafe_code = "forbid"`).
- Effect and capability declarations fail closed.

**Independent qualification:** Required for the frozen profile and the
interpreter/Wasm equivalence claim.

**Progression criteria:** M1 freeze record approved; no open semantic blocker;
conformance corpus reproducible on Linux, macOS, and Windows CI.

**Current truthful status:** `LOCAL_TEST_PASS` (pending `M1-G15` hosted 3-OS CI on successor commit and `M1-G16` independent qualification) — Draft PR [#7](https://github.com/Guruprasath-Annadurai/Syllog/pull/7) on `antigravity/syllog-m1-convergence-mega02` converges `0959d2d` (Run `47553454945` 3/3 `SUCCESS`) with `SYLLOG-M1-FINAL-CORRECTION-01` (checked Wasm arithmetic `ARITH-01`–`ARITH-18` and strict MIR binary operator verification).

---

## M2 — Developer ecosystem and package-wide tooling

**Objective:** Make Syllog usable as a daily development tool with package-wide
compilation, accurate diagnostics, formatter, LSP, editor support, and
installable artifacts.

**Dependencies:** M1.

**Engineering deliverables:**
- Authoritative package compilation service in the shared layer.
- CLI and dev server consuming the same semantic compilation contract.
- Package-aware `check`, `dev`, and `test`.
- Formatter and LSP with versioned protocols.
- Reproducible release binaries and installation instructions.
- DEV-01 through DEV-10 acceptance tests.

**Acceptance tests:**
- DEV-01 through DEV-10 pass on Linux, macOS, and Windows CI.
- Single-file and package diagnostics agree between CLI and dev server.
- Shared-source edits invalidate dependents and do not rebuild unrelated
  targets.
- Added/deleted/renamed sources produce correct diagnostics and no stale
  artifacts.
- Invalid source never reports a successful build.
- Runtime restart events are emitted only after a genuine lifecycle restart.

**Security requirements:**
- Path traversal and symlink escape tests for project/source discovery.
- Bounded watcher resources and debounce behavior.
- No arbitrary command execution from manifests.
- Diagnostics do not leak secrets or absolute host paths beyond documented
  project-relative paths.

**Independent qualification:** Required for package-wide parity and watcher
resource behavior.

**Progression criteria:** All ten DEV contracts pass; formatter/LSP protocols
are versioned; release artifacts are reproducible.

**Current truthful status:** `PARTIAL` — `build`/`run` are package-aware;
`check` and `dev` are single-file. DEV-01–DEV-10 are specified but not
implemented as a complete suite.

---

## M3 — Typed AI programming and capability-safe agents

**Objective:** Lower typed model/tool/agent declarations into a
provider-neutral, capability-safe execution graph.

**Dependencies:** M1, M2.

**Engineering deliverables:**
- Stable model, tool, agent, and pipeline ABI.
- Compiler lowering from `.syl` declarations to executable graphs.
- Budget and capability planning.
- Provider-neutral execution with offline mock.
- Credential redaction and evidence records.
- Provider portability conformance tests.

**Acceptance tests:**
- Typed agent graph executes end-to-end from `.syl`.
- Undeclared effects/capabilities are denied before execution.
- Budget exhaustion is deterministic and typed.
- Provider adapters produce equivalent normalized events for the same script.
- Credentials never appear in diagnostics, logs, or artifacts.
- Offline mock path passes without network or secrets.

**Security requirements:**
- Prompt-injection and tool-confusion tests.
- Redirect/credential-boundary tests.
- Secret redaction tests.
- Deny-by-default host imports.
- Live-provider tests remain opt-in and isolated.

**Independent qualification:** Required for the agent ABI, budget enforcement,
and credential-boundary claims.

**Progression criteria:** End-to-end compiled agent graph passes offline
conformance; live qualification is separately authorized.

**Current truthful status:** `PARTIAL / PROTOTYPE` — provider adapters and
pipeline executor exist; `.syl` agent declarations do not lower to an executable
graph.

---

## M4 — Governed cognitive systems

**Objective:** Add bounded cognitive graphs, structured concurrency, typed
evidence/provenance, and human approval boundaries.

**Dependencies:** M3.

**Engineering deliverables:**
- Bounded graph scheduler with cancellation and cleanup.
- Typed evidence/provenance model.
- Human approval and stop-control boundaries.
- Policy for retention, replay, and audit.
- Adversarial governance tests.

**Acceptance tests:**
- Cancellation joins all children and releases resources.
- Approval-required actions cannot proceed without recorded approval.
- Stop control works independently of the graph being stopped.
- Evidence retention is bounded and reproducible.
- Prompt/tool injection cannot escalate capabilities.

**Security requirements:**
- Threat model for autonomous behavior, collusion, and approval bypass.
- Independent stop-control review.
- Audit-log integrity and tamper evidence.
- No unreviewed self-modification.

**Independent qualification:** Required for governance and stop-control claims.

**Progression criteria:** Governance model approved; adversarial tests pass;
independent review recorded.

**Current truthful status:** `PROPOSED` — pipeline primitives exist, but the
governance layer does not.

---

## M5 — Reproducible experimentation and evidence

**Objective:** Make every experiment reproducible from a versioned spec,
pinned environment, content-addressed inputs, and recorded outputs.

**Dependencies:** M0, M1.

**Engineering deliverables:**
- Experiment specification format.
- Local runner with pinned toolchain and isolated workspace.
- Content-addressed artifact store.
- Deterministic metrics, baselines, and ablations.
- Reproduction report format.
- Contamination and leakage checks.

**Acceptance tests:**
- The same spec produces the same artifact hashes on a clean host.
- Missing inputs/tools fail closed with an actionable error.
- Replay reproduces metrics within declared tolerances.
- Baseline and ablation records are present.
- At least one experiment is independently reproduced.

**Security requirements:**
- Untrusted experiment code runs in the sandbox.
- Dataset licenses and provenance are recorded.
- No secrets in specs, logs, or artifacts.
- Artifact deletion and retention are auditable.

**Independent qualification:** Required for the reproducibility claim.

**Progression criteria:** Reference experiment independently reproduced; spec
and artifact formats versioned.

**Current truthful status:** `PROPOSED` — no lab runner or experiment store.

---

## M6 — Syllog Train foundation

**Objective:** Provide accessible, bounded, reproducible training on small
datasets with a CPU reference backend.

**Dependencies:** M1, M5.

**Engineering deliverables:**
- Dataset manifest and deterministic preprocessing.
- Training plan, trainer, checkpoint, resume, and evaluation contracts.
- CPU reference backend with explicit resource budgets.
- Optional accelerator backend behind a feature gate.
- Reference training fixture and reproduction guide.

**Acceptance tests:**
- Reference run is bit-reproducible on the same host and seed.
- Resume from checkpoint produces the declared continuation.
- Dataset hash, plan hash, and checkpoint hash are recorded.
- Resource limits stop runaway runs.
- Evaluation detects a deliberately contaminated fixture.
- Checkpoints contain no credentials or personal data.

**Security requirements:**
- Sandboxed preprocessing; no arbitrary code execution from datasets.
- License/provenance enforcement.
- Checkpoint integrity and signature verification.
- No paid service required for the reference path.

**Independent qualification:** Required for reproducibility and checkpoint
integrity.

**Progression criteria:** Reference run independently reproduced; training
formats versioned; resource limits proven.

**Current truthful status:** `PROPOSED` — no training implementation.

---

## M7 — Syllog Collective foundation

**Objective:** Build governed collective-intelligence coordination with
identity, evidence, quorum, conflict resolution, and independent stop control.

**Dependencies:** M3, M4, M5.

**Engineering deliverables:**
- Participant identity and revocation.
- Versioned task/claim/result/dispute protocol.
- Content-addressed evidence graph.
- Bounded coordination and deterministic merge rules.
- Quorum, approval, and stop-control services.
- Threat model and adversarial test suite.

**Acceptance tests:**
- Unauthorized participants cannot publish or approve.
- Replay and duplicate claims are rejected.
- Quorum and conflict rules are deterministic.
- Stop control halts the collective independently.
- Evidence retains source attribution and disagreement.
- Sybil/collusion fixtures produce bounded, auditable outcomes.

**Security requirements:**
- Identity, replay, Sybil, collusion, poisoning, and prompt-injection defenses.
- Capability isolation per participant.
- Audit integrity and independent stop control.

**Independent qualification:** Required for identity, quorum, and stop-control
claims.

**Progression criteria:** Threat model and adversarial suite pass independent
review.

**Current truthful status:** `PROPOSED` — no collective runtime.

---

## M8 — Syllog Discovery foundation

**Objective:** Enable controlled algorithm discovery in the sandbox with
reproducible evaluation and human-reviewed promotion.

**Dependencies:** M5, M6.

**Engineering deliverables:**
- Candidate representation and generator identity.
- Sandboxed evaluation pipeline.
- Experiment record with full provenance.
- Promotion, rollback, and stop-control gates.
- Independent review workflow.
- Explicit post-1.0 boundary for `evo`/`asi_loop`.

**Acceptance tests:**
- Candidate execution is fuel/memory/capability bounded.
- Every candidate has a content hash and evaluation record.
- Promotion requires independent approval and a rollback artifact.
- Rejected candidates cannot silently re-enter the stable channel.
- No candidate can disable logging, stop control, or capability policy.
- Results are reproducible from the recorded experiment.

**Security requirements:**
- Adversarial candidate tests.
- Sandbox escape and resource-exhaustion tests.
- No unreviewed self-modification.
- Promotion and rollback auditability.

**Independent qualification:** Mandatory for any promotion mechanism.

**Progression criteria:** Discovery foundation passes adversarial review; no
stable-channel autonomy without a separate RFC.

**Current truthful status:** `PROPOSED` — no discovery engine. `evo` and
`asi_loop` are not implemented.

---

## M9 — Syllog Lab research environment

**Objective:** Unify Train, AI, Collective, and Discovery under a reproducible
research environment with artifact storage, evaluation, and review.

**Dependencies:** M5, M6, M7, M8.

**Engineering deliverables:**
- End-to-end experiment runner.
- Artifact store with retention and access control.
- Evaluation dashboards and reports.
- Reproduction and review workflow.
- Offline-first operation.
- Lab operator documentation.

**Acceptance tests:**
- Spec-to-reviewed-report workflow completes end-to-end.
- Artifacts are content-addressed and reproducible.
- Access control and retention policies are enforced.
- Offline operation works without paid services.
- An independent reviewer reproduces a reference experiment.

**Security requirements:**
- Isolated execution.
- Artifact integrity and access control.
- No secret leakage.
- Auditable deletion and retention.

**Independent qualification:** Required for the end-to-end lab claim.

**Progression criteria:** Reference experiment reproduced by an independent
reviewer; operator docs complete.

**Current truthful status:** `PROPOSED` — no lab environment.

---

## M10 — Interoperability and adoption

**Objective:** Stabilize external boundaries: Component Model/WIT, SDKs,
secure registry operations, examples, and community governance.

**Dependencies:** M2–M9.

**Engineering deliverables:**
- Component Model/WIT boundary.
- Stable SDKs and host ABI.
- Secure registry operations and namespace policy.
- Migration guides and external examples.
- Community governance and contribution process.
- Compatibility matrix.

**Acceptance tests:**
- SDK conformance tests across supported hosts.
- Registry security and namespace isolation tests.
- Component boundary round-trip tests.
- Migration fixtures from the previous edition/format.
- External example builds from a clean environment.

**Security requirements:**
- Registry authentication, authorization, and replay defense.
- Namespace isolation.
- Supply-chain verification and provenance.
- SDK sandbox boundaries.

**Independent qualification:** Required for the SDK, registry, and component
boundary.

**Progression criteria:** External adopters can build and verify examples from
documentation alone.

**Current truthful status:** `PROPOSED` — registry protocol/client prototype
exists; no stable SDK or Component Model integration.

---

## M11 — Syllog 1.0 launch

**Objective:** Publish a stable, independently qualified Syllog 1.0 release.

**Dependencies:** M0–M10.

**Engineering deliverables:**
- Release candidate commit and tree.
- Reproducible release artifacts, checksums, SBOM, and provenance.
- Complete documentation and migration guide.
- Security review and incident-response plan.
- Hosted CI evidence for Linux, macOS, and Windows.
- Independent qualification report.

**Acceptance tests:**
- Every mandatory item in
  [`SYLLOG_LAUNCH_ACCEPTANCE.md`](SYLLOG_LAUNCH_ACCEPTANCE.md) passes for the
  exact release candidate.
- Clean install and example run on each supported host.
- Supply-chain and cargo-deny gates are green with no new suppressions.
- Independent reviewer reproduces the launch evidence.

**Security requirements:**
- Full threat-model review.
- Signed release provenance.
- No unresolved critical/high advisory.
- Documented security support and disclosure process.

**Independent qualification:** Mandatory; the implementing agent cannot
self-certify.

**Progression criteria:** Launch acceptance signed by the authorized independent
reviewer; release authorized by the founder/CTO.

**Current truthful status:** `NOT_READY` — no launch candidate exists. The Mac
OMEGA-01 candidate remains `NO_GO`.

## Cross-cutting programme — Syllog Systems

**Status:** `PROPOSED`. The ten SYS acceptance objectives and bootstrap progression are defined in [SYLLOG_SYSTEMS_PROGRAMME.md](SYLLOG_SYSTEMS_PROGRAMME.md). Existing M0–M11 dependencies and gates remain binding. Full compiler self-hosting is post-1.0 and cannot be substituted for M1/M2 closure.

The exact security tip `76e84143f077750f9ea3cc968cd498a3b2d5a330` has Ubuntu and Windows PASS and macOS CANCELLED in [run 47402715949](https://github.com/Guruprasath-Annadurai/Syllog/actions/runs/47402715949), as observed during the CTO review. Full hosted CI on this tip and independent qualification remain pending; the earlier three-OS pass belongs only to `7607170528dd1eaa73ea90f336b5cf7e0e4686b2`.

## Locked launch roadmap v2.0 — controlling admission rules

[SYLLOG-MR-02](SYLLOG_MASTER_ROADMAP_TO_V1.md) is the controlling calendar, deliverable and exit-gate ledger. Architecture v1.1 and M0–M11 are preserved. The milestone prerequisites in that roadmap govern admission; dates are indicative. The existing granular gates in this register remain mandatory; new reference workflows, beta evidence and release checks in MR-02 supplement them, not replace them. Any conflicting earlier schedule or version train label is superseded by MR-02. No full self-hosting requirement for 1.0. Implementers must update this register with exact candidate evidence after each milestone; no independent self-certification. Current M0/M1 disposition remains conditional, not qualified.
