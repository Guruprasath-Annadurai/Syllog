# Syllog Master Roadmap to V1

**Status:** Authoritative roadmap proposal for the Windows parallel foundation
workstream. It sequences the seven approved pillars from the current experimental
compiler to the public Syllog 1.0 launch.

**Baseline:** `main` at `1a6fe3074d6545abe367997a9ef05ed468d00512`.

**Architecture alignment:** v1.1 / SYLLOG-FD-002.

**Rule:** A milestone is complete only when its acceptance evidence is attached
to the exact commit and tree, and independent qualification is recorded where
required. Implementation, local tests, hosted CI, and independent qualification
are distinct states.

## 1. Planning assumptions

- The original Mac OMEGA-01 candidate is unavailable and remains `NO_GO` until
  its own gates are verified. It is not on this critical path.
- The Windows workstream is a parallel foundation, not a replacement.
- Zero-budget, local-first development is the default. Paid infrastructure is
  not required for any mandatory gate.
- Rust 1.88.0 and cargo-deny 0.20.2 are the pinned tools for this baseline.
- The language 0.1 subset must be frozen before ecosystem or AI features are
  declared stable.
- No roadmap item authorizes autonomous self-modification, production release,
  or an AGI/ASI claim.

## 2. Milestone sequence

| ID | Milestone | Pillar(s) | Depends on | Current status |
| --- | --- | --- | --- | --- |
| M0 | Repository truth and reproducible baseline | Cross-cutting | — | **LOCAL_TEST_PASS / HOSTED_CI_PARTIAL (PENDING_INDEPENDENT_QUALIFICATION)** |
| M1 | Language 0.1 core freeze | Language | M0 | **PARTIAL** |
| M2 | Developer ecosystem and package-wide tooling | Language, AI | M1 | **PARTIAL** |
| M3 | Typed AI programming and capability-safe agents | AI | M1, M2 | **PROTOTYPE** |
| M4 | Governed cognitive systems | AI, Collective | M3 | **PROPOSED** |
| M5 | Reproducible experimentation and evidence | Lab | M0, M1 | **PROPOSED** |
| M6 | Syllog Train foundation | Train | M1, M5 | **PROPOSED** |
| M7 | Syllog Collective foundation | Collective | M3, M4, M5 | **PROPOSED** |
| M8 | Syllog Discovery foundation | Discovery | M5, M6 | **PROPOSED** |
| M9 | Syllog Lab research environment | Lab | M5, M6, M7, M8 | **PROPOSED** |
| M10 | Interoperability and adoption | All | M2–M9 | **PROPOSED** |
| M11 | Syllog 1.0 launch | All | M0–M10 | **NOT_READY** |

Detailed objectives, deliverables, tests, security requirements, independent
qualification, and progression criteria are in
[`SYLLOG_MILESTONE_REGISTER.md`](SYLLOG_MILESTONE_REGISTER.md).

## 3. Critical path

```text
M0 baseline truth
  -> M1 language 0.1 freeze
     -> M2 package-wide developer tooling
        -> M3 typed AI agents
           -> M4 governed cognition
              -> M7 collective
        -> M5 reproducible experiments
           -> M6 train
              -> M8 discovery
                 -> M9 lab
                    -> M10 interoperability
                       -> M11 V1 launch
```

M4 and M5 can run in parallel after M3, but M7 requires both. M8 requires the
training and experiment layers because discovery claims must be reproducible.

## 4. Phase details and exit gates

### M0 — Repository truth and reproducible baseline

**Objective:** Establish the exact baseline, toolchain, dependency policy, and
truthful status ledger.

**Exit gate:** Clean worktree; pinned Rust 1.88.0; cargo-deny 0.20.2; canonical
CI gate exit code recorded; supply-chain advisories remediated without
suppressions; no unverified Mac work claimed; baseline, security, and acceptance
matrix documents published.

**Current truth:** On `opencode/syllog-omega-win-02-security` (PR #5), all 18
baseline RustSec advisories and 1 yanked crate were remediated using minimal
compatible updates under Rust 1.88.0 with zero suppressions in `deny.toml`.
Cryptographic (`SEC-01`–`SEC-10`), Wasmtime sandbox (`RT-01`–`RT-08`), and
HTTP/TLS/URL transport (`NET-01`–`NET-06`) qualification suites pass, and
`bash scripts/ci.sh` exits `0` (`200 passed, 0 failed, 2 ignored`). Hosted
three-OS CI passed on `7607170528dd1eaa73ea90f336b5cf7e0e4686b2` (run
`47337706564`) and runs on every synchronized checkpoint. Independent
qualification remains required and is not self-certified.

### M1 — Language 0.1 core freeze

**Objective:** Freeze a coherent source subset that is accepted by the parser,
checked by semantics, verified in MIR, and executable identically by the
interpreter and Wasm backend.

**Exit gate:** Versioned language profile; conformance corpus; positive and
negative tests for every frozen construct; documented exclusions; no accepted
syntax without a defined execution or rejection path.

**Current truth:** Parser, semantics, HIR/MIR, interpreter, and Wasm exist, but
the executable subset is smaller than accepted syntax and ownership/async work
is incomplete.

### M2 — Developer ecosystem and package-wide tooling

**Objective:** Make the compiler usable as a daily tool: package-wide `check`,
package-aware `dev`, formatter, LSP, editor support, installable artifacts, and
public documentation.

**Exit gate:** DEV-01 through DEV-10 pass; formatter and LSP contracts are
versioned; release artifacts are reproducible; CLI/dev-server diagnostic parity
is proven.

**Current truth:** `build`/`run` are package-aware; `check` and `dev` are not.
The dev server has a single target-level rebuild test. No formatter or LSP.

### M3 — Typed AI programming and capability-safe agents

**Objective:** Lower typed model/tool/agent declarations into an executable,
provider-neutral graph with enforced budgets and capabilities.

**Exit gate:** Positive and negative agent-graph tests; provider portability
contracts; budget enforcement; credential redaction; offline mock execution;
live-provider qualification only when separately authorized.

**Current truth:** Provider adapters and pipeline prototypes exist. `.syl` agent
declarations do not yet lower to an executable graph.

### M4 — Governed cognitive systems

**Objective:** Add bounded graphs, structured concurrency, typed evidence,
provenance, and human approval boundaries.

**Exit gate:** Cancellation and cleanup tests; approval-boundary tests;
evidence retention limits; adversarial prompt/tool tests; independent review of
the governance model.

**Current truth:** Pipeline primitives exist; the governance layer does not.

### M5 — Reproducible experimentation and evidence

**Objective:** Make every experiment reproducible from a versioned spec,
pinned environment, content-addressed inputs, and recorded outputs.

**Exit gate:** Experiment spec/runner/artifact-store contracts; deterministic
fixtures; replay test; contamination and baseline checks; independent
reproduction of at least one experiment.

**Current truth:** No lab runner or experiment store.

### M6 — Syllog Train foundation

**Objective:** Provide accessible, bounded, reproducible training on small
datasets with a CPU reference backend.

**Exit gate:** Dataset manifest, training plan, checkpoint, evaluation, and
resume contracts; positive/negative data and resource tests; no secrets in
checkpoints; independent reproduction of a reference run.

**Current truth:** No training implementation.

### M7 — Syllog Collective foundation

**Objective:** Build governed collective-intelligence coordination with
identity, evidence, quorum, conflict resolution, and independent stop control.

**Exit gate:** Threat model; Sybil/collusion/replay tests; capability isolation;
auditable evidence graph; independent stop-control test; external review.

**Current truth:** No collective runtime.

### M8 — Syllog Discovery foundation

**Objective:** Enable controlled algorithm discovery in the sandbox with
reproducible evaluation and human-reviewed promotion.

**Exit gate:** Candidate/experiment formats; sandboxed evaluation; rollback;
independent promotion review; adversarial tests; explicit prohibition on
unreviewed self-modification.

**Current truth:** No discovery engine. `evo` and `asi_loop` remain post-1.0.

### M9 — Syllog Lab research environment

**Objective:** Unify Train, AI, Collective, and Discovery under a reproducible
research environment with artifact storage, evaluation, and review.

**Exit gate:** End-to-end experiment from spec to reviewed report; artifact
retention and deletion policy; access control; offline operation; independent
reproduction.

**Current truth:** No lab environment.

### M10 — Interoperability and adoption

**Objective:** Stabilize external boundaries: Component Model/WIT, SDKs, secure
registry operations, examples, and community governance.

**Exit gate:** Versioned SDK and ABI contracts; registry security review;
migration guides; external example programs; community process evidence.

**Current truth:** Registry protocol/client prototype exists; no stable SDK,
Component Model integration, or production registry.

### M11 — Syllog 1.0 launch

**Objective:** Publish a stable, independently qualified Syllog 1.0 release.

**Exit gate:** Every mandatory item in
[`SYLLOG_LAUNCH_ACCEPTANCE.md`](SYLLOG_LAUNCH_ACCEPTANCE.md) is satisfied for
the exact release commit and tree, including hosted CI, supply-chain review,
security review, independent qualification, and release provenance.

**Current truth:** Not launch-ready. This roadmap does not authorize a release.

## 5. Release trains

| Train | Scope | Entry criteria | Exit criteria |
| --- | --- | --- | --- |
| `0.1.x` | Experimental compiler/runtime | M0 | M1 freeze and M2 package-wide tooling |
| `0.2.x` | Typed AI and experiments | M1, M2 | M3 and M5 |
| `0.3.x` | Train and governed cognition | M3, M5 | M4 and M6 |
| `0.4.x` | Collective and discovery | M4, M6 | M7 and M8 |
| `0.5.x` | Lab and interoperability | M7, M8 | M9 and M10 |
| `1.0.0` | Stable public launch | M0–M10 | M11 launch acceptance |

Version numbers are planning labels, not commitments. Any release requires the
versioning policy in [`docs/governance/versioning.md`](../governance/versioning.md).

## 6. Cross-cutting workstreams

These run through every milestone and cannot be deferred to launch:

- **Security:** threat model, adversarial tests, capability enforcement,
  credential handling, incident response.
- **Supply chain:** lockfile policy, cargo-deny, advisory response, SBOM,
  checksums, provenance, reproducible builds.
- **Documentation:** architecture, status, limitations, migration, and
  operator-facing security guidance.
- **Independent qualification:** external review of security-critical and
  launch-critical claims.
- **Evidence:** exact commit/tree, toolchain, commands, exit codes, artifacts,
  and known limitations for every claim.

## 6A. Syllog Systems cross-cutting programme

Preserve M0–M11, the existing launch acceptance gates, and H2 2028 as a planning target subject to readiness. M0–M1: preserve bootstrap and semantics; M2: tooling; M3–M5: memory/concurrency model and native feasibility ADRs; M6–M9: bounded native execution and performance experiments; M10: cross-platform native and self-hosting feasibility; M11: release only qualified capabilities. Post-1.0: full self-hosting and progressive Rust dependency retirement. These are gated planning horizons, not evidence of completion or new mandatory 1.0 features. See [SYLLOG_SYSTEMS_PROGRAMME.md](SYLLOG_SYSTEMS_PROGRAMME.md).

## 7. Current roadmap verdict

M0 (`Repository truth and reproducible baseline`) has achieved
`LOCAL_TEST_PASS` (reported) and partial hosted CI on the current `opencode/syllog-omega-win-02-security` tip
(PR #5) and awaits `INDEPENDENTLY_QUALIFIED` review (`CONDITIONAL_GO` into
non-conflicting M1/M2 work). M1 has an unmerged historical branch
(`origin/layer-1-language-core` at `196c2d535350bd370d809c18f60c36d2c6ac8bcd`)
that requires audit and rebase onto the remediated M0 lockfile before M1 freeze.
M2 has a documented package-compilation gap (`DEV-01`–`DEV-10`). M3 has
prototypes but no end-to-end compiled agent graph. M4–M11 remain proposals. The
original Mac OMEGA-01 candidate (`15bf4dae42b4edc72c5bdaf53757b5e729161eb6`)
remains inaccessible and `NO_GO` and is not advanced by this roadmap.

The exact security tip `76e84143f077750f9ea3cc968cd498a3b2d5a330` has Ubuntu and Windows PASS and macOS CANCELLED in [run 47402715949](https://github.com/Guruprasath-Annadurai/Syllog/actions/runs/47402715949), as observed during the CTO review. Full hosted CI on this tip and independent qualification remain pending; the earlier three-OS pass belongs only to `7607170528dd1eaa73ea90f336b5cf7e0e4686b2`.
