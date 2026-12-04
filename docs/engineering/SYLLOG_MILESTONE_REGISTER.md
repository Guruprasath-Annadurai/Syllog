# Syllog Milestone Register

**Status:** Authoritative milestone register for the six-pillar program. This is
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

**Objective:** Establish an exact, reproducible baseline with pinned tools,
dependency policy, truthful status, and no unverified cross-machine claims.

**Dependencies:** None.

**Engineering deliverables:**
- Baseline commit/tree and clean-worktree record.
- Rust 1.88.0 with rustfmt and clippy.
- Pinned cargo-deny 0.20.2.
- Canonical CI command and captured exit code.
- Baseline report, acceptance matrix, and handoff.
- Explicit separation of the Windows baseline from the Mac OMEGA-01 candidate.

**Acceptance tests:**
- `rustc --version` reports exactly `1.88.0`.
- `cargo deny --version` reports exactly `0.20.2`.
- `bash scripts/ci.sh` runs against the exact commit and its exit code is
  recorded.
- `git status --porcelain` is empty after the authorized commit.
- No Cargo.toml/Cargo.lock change is made by this workstream.

**Security requirements:**
- No credentials or private data in committed evidence.
- No new advisory suppressions.
- No weakening of `deny.toml`, CI, or branch protection.

**Independent qualification:** Required for the baseline evidence before it is
used as a release input. The implementing agent may record local evidence only.

**Progression criteria:** All baseline commands are reproducible from the
handoff; the Mac candidate remains separately labeled.

**Current truthful status:** `PARTIAL / GATE_FAILED` — Rust 1.88.0 and
cargo-deny 0.20.2 are verified; formatting, Clippy, 174 tests, and the workspace
build pass. The canonical gate exits `1` at cargo-deny because 18 RustSec
advisories are present in the locked graph. No lockfile or policy change was
made. Hosted CI for the new branch is not yet a result.

---

## M1 — Language 0.1 core freeze

**Objective:** Freeze a coherent, versioned Syllog 0.1 subset that parses,
type-checks, verifies in MIR, and executes identically in the interpreter and
Wasm backend.

**Dependencies:** M0.

**Engineering deliverables:**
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

**Current truthful status:** `PARTIAL` — compiler spine exists, but the
executable subset is smaller than accepted syntax and ownership/async coverage
is incomplete.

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
