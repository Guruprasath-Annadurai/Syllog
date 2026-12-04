# SYLLOG-MR-02 — Master Roadmap to Public Launch (v2.0)

**Status:** LOCKED CONTROLLING ROADMAP — founder direction to finalize and strictly follow the launch programme.
**Architecture:** v1.1 / SYLLOG-FD-002; seven pillars.
**Engineering:** Antigravity; independent reviewer separate from implementation.
**Budget:** zero; local-first. Free compute and dependencies only within authorized scope.
**Target:** Syllog 1.0.0 public general availability, H2 2028 (July–December), readiness-dependent.
**Source baseline:** main 1a6fe3074d6545abe367997a9ef05ed468d00512; M0 security candidate PR #5; governance PR #6.
**Release authority:** founder approval after independent qualification. This document is not approval to merge or publish.

## 1. Binding scope
Language, Train, AI, Collective, Discovery, Lab, Systems. One language and verified IR; native work must not inherit Wasm security claims. Provide an accessible general-purpose language and genuine AI engineering/research workflows, not claims of AGI/ASI or automatic frontier training. Keep existing Rust bootstrap and pinned tooling (Rust 1.88.0, cargo-deny 0.20.2) unless a separately approved change supersedes them. No autonomous self-modification, paid infrastructure, or unapproved GPU/frontier training. Follow existing RFC/edition governance.

## 2. Milestone calendar and dependency ledger
Dates are planning windows, not commitments; prerequisite qualification controls admission. A dependent implementation or promotion may not proceed on an unqualified prerequisite except explicitly authorized bounded non-conflicting work. Overlapping dates are not authorization.

| ID | Target window | Prerequisites | Owner outcome |
|---|---|---|---|
| M0 | Dec 2026–Jan 2027 | None | Secure reproducible baseline |
| M1 | Q1–Q2 2027 | M0 | Executable language freeze |
| M2 | Q2–Q3 2027 | M1 | Developer ecosystem |
| M3 | Q3–Q4 2027 | M1, M2 | Typed AI programming |
| M4 | Q4 2027–Q1 2028 | M3 | Governed cognitive systems |
| M5 | Q3–Q4 2027 | M0, M1 | Reproducible experiments |
| M6 | Q4 2027–Q1 2028 | M1, M5 | Syllog Train |
| M7 | Q1–Q2 2028 | M3, M4, M5 | Syllog Collective |
| M8 | Q1–Q2 2028 | M5, M6 | Syllog Discovery |
| M9 | Q2–Q3 2028 | M5, M6, M7, M8 | Syllog Lab |
| M10 | Q2–Q3 2028 | M2–M9 | Interoperability and adoption |
| M11 | Q3–Q4 2028 | M0–M10 | Qualified public launch |

M3 and M5 can proceed independently once their respective prerequisites qualify; M7 and M8 converge at M9. M10 requires all preceding applicable milestones, not a shortcut through M9 alone.

## 3. Required deliverables and exit gates

### M0 — Repository truth and reproducible baseline
Recover exact candidate identities; review SEC-01–10, RT-01–08 plus RT-06b, NET-01–06; remediated dependency graph with zero suppressions; verify pinned toolchain, clean tree, canonical CI and required three-OS hosted CI; independent security review; reconcile governance/evidence documents. Preserve inaccessible Mac candidate as separate unresolved provenance; do not substitute or falsely qualify. Existing bounded M1 audit and M2 preparation may continue under conditional GO. Exit: all M0 gates independently qualified on exact candidate; no mandatory security or platform gate unresolved.

### M1 — Language 0.1 core freeze
Audit and reconcile existing Layer 1 commits on an isolated branch; freeze grammar, executable profile, types, bindings, functions, control flow, modules, supported ownership/effects, diagnostics and rejection contracts; preserve mandatory HIR/MIR verification. Reproduce and resolve Bool/MIR/Wasm issues where applicable; maintain Mac reconciliation register. Positive and negative fixtures for every frozen construct; differential interpreter/Wasm tests including edge cases and invalid IR; no silent unsupported execution. Exit: M1-G01–G16 pass, independent semantic/compatibility review, versioned profile and documented exclusions.

### M2 — Developer ecosystem and package-wide tooling
One source/dependency/compilation service for check/build/run/test/inspect/dev and LSP; DEV-01–10, dependency integrity, exact cross-file diagnostics, bounded incremental invalidation and truthful runtime events. Idempotent formatter, LSP/editor integration, clean install, help/tutorials, secure lock/cache/vendor workflow and practical stdlib (collections, math, data, bounded I/O, testing, supported async). Exit: all DEV tests on supported platforms; formatter idempotence, editor diagnostics, offline verified dependencies, three nontrivial application fixtures and independent reproduction.

### M3 — Typed AI programming
Connect compiled .syl model/tool/agent declarations to provider-neutral execution graph; typed inputs/outputs, inference, cancellation, budgets, explicit capabilities, secret redaction and provider portability. Use deterministic fixtures for failure contracts and at least one actual supported local model invocation from compiled source on authorized resources; do not present a mock as real inference. External live provider tests only if authorized, with omissions documented. Exit: end-to-end local model demonstration, negative policy tests, reproducible receipts and independent review.

### M4 — Governed cognitive systems
Bounded graphs, structured concurrency, scoped memory/evidence, deadlines, retries, cleanup, explicit approvals, independent stop control, fail-closed capability checks and resource limits. Exit: cancellation, exhaustion, permission-denial, prompt/tool-injection and audit integrity tests; reviewer verifies that no participant self-grants authority.

### M5 — Reproducible experimentation
Versioned experiment specifications, seeds, pinned environment, dataset/model provenance and licensing, content-addressed artifact store, evaluation, baseline comparisons and replay. Exit: independently reproduced reference experiment; invalid/corrupt input, missing artifacts, contamination checks and reproducibility limitations documented.

### M6 — Syllog Train
Accessible typed training API and guided CLI workflow, CPU reference trainer, deterministic data preparation, checkpoint/resume, held-out evaluation, budget preflight, model artifact and safe loading. At least one genuine small model training run from scratch and one supported adaptation workflow on authorized resources; evaluate against baseline, not hardcoded metrics. Efficient fine-tuning/accelerator adapters only where hardware and evidence permit. Exit: actual training, interruption/resume, resource denial, data validation and independent reproduction; tutorial completed by a fresh user. No ASI training guarantee.

### M7 — Syllog Collective
Bounded multi-agent task protocol, identity, role isolation, evidence graph, disagreement, deterministic merge policy, quorum and stop control. Exit: real multi-participant task; matched single-agent baseline comparison with cost/latency/error reporting; Sybil, collusion, replay and injection tests; independent governance review. No claim that more agents guarantee better outcomes or superintelligence.

### M8 — Syllog Discovery
Controlled, sandboxed algorithm-search experiments on safe bounded tasks, reproducible evaluation, predeclared objective, provenance, resource/stop limits, human-reviewed promotion and rollback. Exit: a real bounded candidate experiment compared against a pinned baseline, including unsuccessful results and independent reproduction; reject unapproved promotion. No unrestricted recursive self-modification; evo/asi_loop remain post-1.0 research topics subject to separate authorization.

### M9 — Syllog Lab
Integrate Train/AI/Collective/Discovery with experiment plans, artifact store, access control, evidence, evaluation and reporting. Exit: reproducible end-to-end research workflow using real artifacts, retention/deletion tests, offline reference path, independent researcher reproduction and clear usability documentation.

### M10 — Interoperability and adoption
Versioned SDK/ABI, Component Model/WIT boundary, practical Python/C interop as supported, secure package distribution and registry workflow, essential HTTP application path, migration guides, public documentation, editor/install workflow, performance/security hardening and release candidates. Independently qualify supported target platforms, benchmark against fair baselines, fuzz/property test critical parsers/IR/runtime boundaries. Public beta target: at least ten external developers, with feedback and critical defects closed; if participation unavailable report BLOCKED, not fabricated. Exit: five reference applications independently reproducible (CLI utility, data processor, HTTP API, AI inference app, controlled research/training experiment); documented support and security/incident response; all mandatory beta evidence. No requirement to match Next.js, Rust, or Python ecosystems in full.

### M11 — Public release
Freeze 1.0 spec and exact RC, complete G1–G8 launch contract, re-run security and conformance on final candidate, produce platform binaries/installers, checksums, SBOM, signed provenance, tested installation/upgrade/rollback, changelog, license notices, support and vulnerability disclosure. Independent reviewer reproduces and signs scope and limitations. Founder explicitly approves merge/tag/publish. Publish GitHub release, docs, editor distribution and reference projects; verify public download and clean install/readback. Exit: SYLLOG_1_0_PUBLIC_GA_QUALIFIED only after actual publication and verification. Until then NO_GO for production.

## 4. Release trains
Use established repository release-train labels below; earlier discussion's alternative 0.7/0.9 numbering is superseded as planning nomenclature, not a change to released versions. Actual tags must follow edition/versioning policy and separate release approval.

| Train | Scope | Exit |
|---|---|---|
| 0.1.x | Experimental compiler / developer preview | M1, M2 |
| 0.2.x | Typed AI and experiments | M3, M5 |
| 0.3.x | Governed cognition and Train alpha | M4, M6 |
| 0.4.x | Collective and Discovery alpha | M7, M8 |
| 0.5.x | Lab, interoperability and public beta | M9, M10 |
| 1.0.0-rc.N | Release candidate | M0–M10 qualified; M11 gates under review |
| 1.0.0 | Public GA | M11 approved, published and verified |

## 5. Systems cross-cutting programme
See [SYLLOG_SYSTEMS_PROGRAMME.md](SYLLOG_SYSTEMS_PROGRAMME.md), SYS-01–10 and S0–S5. M0–M2 preserve bootstrap and semantic correctness. M3–M5 specify memory/concurrency/ABI and review backend feasibility ADR. M6–M9 bounded native experiments and benchmarking, only after reviewed prerequisites. M10 document native portability and self-hosting feasibility. M11 ships native capabilities only if independently qualified; Wasm/reference path remains mandatory. Full native production parity, self-hosting, Rust retirement (S3–S5), broad OS/embedded support and competitive targets remain post-1.0 unless explicitly approved and qualified. No immediate rewrite. Systems planning and documented feasibility/limitations do not imply a native backend is implemented.

## 6. Launch scope boundary
Mandatory: usable versioned language and supported subset, Wasm/reference execution, secure package workflow, CLI/formatter/LSP/editor, essential stdlib and HTTP path, actual local model invocation, bounded AI governance, CPU training, collective/discovery/lab foundations with reference demos, documentation and verified release artifacts. Research APIs may be explicitly experimental and separately versioned; stable language claims must not imply stability of research features. Excluded as mandatory: full Rust replacement, production native/mobile/OS targets, standalone IDE, Next.js-scale framework, large hosted registry, distributed frontier training, AGI/ASI achievement, unrestricted recursive improvement.

## 7. Strict progression and synchronization
1. Freeze scope, prerequisite identities and acceptance matrix before implementing.
2. Use dedicated branches, review exact diff, run focused tests and canonical bash scripts/ci.sh with pinned tools, capture raw exit codes and passed/failed/ignored counts. Security and compatibility regressions block progression.
3. Commit and push coherent verified checkpoints, verify remote SHA/tree, open/update draft PR; partial work can be preserved honestly as PARTIAL/BLOCKED. No direct main push, history rewrite, force push, deletion or unauthorized merge/release.
4. Obtain actual hosted Linux/macOS/Windows results for the candidate. A cancelled, skipped or unavailable mandatory job is not PASS. Earlier-commit results do not transfer silently.
5. Independent reviewer reproduces and records findings. Implementer cannot self-certify. A mandatory open gate means NO_GO for closure; CONDITIONAL_GO permits only named non-conflicting work. GO requires all mandatory gates qualified and authorized.
6. Update milestone register, acceptance matrix, evidence and handoff; freeze candidate identity. If documentation changes create a new commit, distinguish evidence-bearing source SHA and successor; qualify final release SHA itself.
7. New features or changed scope require explicit founder amendment; schedule can slip but no lowered acceptance standards. No numerical progress without an enumerated gate denominator. Sanitize public evidence; retain raw logs separately as appropriate.

## 8. Current admission state
M0: author-reported local pass (200 passed, 0 failed, 2 ignored) on PR #5 tip 76e84143f077750f9ea3cc968cd498a3b2d5a330. Last verified run 47402715949: Ubuntu and Windows success, macOS cancelled; earlier 7607170528dd1eaa73ea90f336b5cf7e0e4686b2 passed three OS in run 47337706564. Independent qualification pending. Recheck on next session. M1 bounded audit/engineering conditional GO; M2 non-conflicting preparation only. M3 prototypes, M4–M11 not qualified. Mac candidate 15bf4dae42b4edc72c5bdaf53757b5e729161eb6 remains unverified/inaccessible per last report; do not block unrelated work or claim it integrated. Production NO_GO. Governance PR #6 is documentation-only, not an engineering qualification.

## 9. Launch execution order
RC freeze -> final exact-candidate G1–G8 and applicable SYS qualification -> independent sign-off -> founder release approval -> authorized merge/tag/build/publish -> checksum/signature and clean-download verification -> launch report and incident/support ownership. If any step fails, stop publication or invoke approved rollback. First 30 days after launch: prioritize defect triage, security response, documentation and reproducibility; post-launch Systems programme begins only under separately admitted gates.
