# Syllog Master Architecture

**Version:** v1.1 — founder-approved strategic architecture (SYLLOG-FD-002).

**Status:** Authoritative target architecture for the seven approved
pillars. This document does not replace the implemented architecture in
[`docs/architecture.md`](../architecture.md); it defines the target structure and
the boundary between what exists today and what is still proposed.

**Baseline:** `main` at `1a6fe3074d6545abe367997a9ef05ed468d00512`
(tree `9173d8c9c3566f8375a35bb1a92b14f0236e8f8b`).

**Workstream:** `opencode/syllog-omega-win-02-security` (incorporating the
`opencode/syllog-omega-win-01` foundation baseline under
`SYLLOG-ANTIGRAVITY-TAKEOVER-01`). The original Mac OMEGA-01 candidate
(`15bf4dae42b4edc72c5bdaf53757b5e729161eb6`) remains absent from GitHub and
unverified; nothing in this document promotes Mac work to verified status.

**Date:** 2026-12-04.

## 1. Purpose and non-claims

Syllog is an experimental programming language and bounded runtime for
capability-aware AI components. The architecture has one purpose: make the path
from source to reproducible, policy-constrained execution inspectable at every
boundary.

This proposal preserves the approved strategic goals:

- easier general-purpose programming;
- accessible AI model training;
- advanced intelligence research;
- collective-intelligence systems;
- controlled algorithm discovery;
- reproducible research toward AGI and ASI;
- safe, competitive systems programming and progressive compiler independence.

It does **not** claim that AGI or ASI has been achieved. It does not claim
production readiness, Rust-equivalent memory safety, formal verification, or
safe autonomous self-improvement. Those claims require the independent gates in
[`SYLLOG_LAUNCH_ACCEPTANCE.md`](SYLLOG_LAUNCH_ACCEPTANCE.md).

## 2. The seven pillars

| Pillar | Mission | Current repository evidence | Truthful status |
| --- | --- | --- | --- |
| **1. Syllog Language** | A coherent, statically inspectable language from source through interpreter and Wasm | Parser, semantic analysis, HIR/MIR, interpreter, Wasm backend, runtime, CLI, project/package tooling | **PARTIAL / EXPERIMENTAL** |
| **2. Syllog Train** | Accessible, reproducible model training on bounded datasets | No training crate or training artifact format | **PROPOSED** |
| **3. Syllog AI** | Typed models, tools, agents, budgets, capabilities, and provider portability | Provider adapters, proxy pipeline prototypes, typed declarations, effect/capability checks | **PARTIAL / PROTOTYPE** |
| **4. Syllog Collective** | Governed collective-intelligence systems with auditable coordination | No collective runtime | **PROPOSED** |
| **5. Syllog Discovery** | Controlled algorithm discovery with sandboxing, evaluation, and promotion gates | No discovery engine; `evo`/`asi_loop` explicitly post-1.0 | **PROPOSED** |
| **6. Syllog Lab** | Reproducible research environment for experiments, evidence, and review | No lab runner or experiment store | **PROPOSED** |
| **7. Syllog Systems** | Safe native systems programming, native execution and eventual compiler self-hosting | Existing Rust bootstrap compiler, verified IR and Wasm/reference execution; native backend and self-hosting not qualified | **PROPOSED** |

“Proposed” means no implementation exists in the baseline. A proposal is not a
milestone completion.

## 3. Current implemented spine

The only implemented end-to-end path is the compiler/runtime spine:

```text
.syl source
  -> Pest parser + span-aware AST                 syllog-parser
  -> domain validation                            syllog-compiler
  -> symbols, names, types                        syllog-semantic
  -> limited ownership/effect checks              syllog-semantic/compiler
  -> typed HIR                                    syllog-compiler
  -> MIR + mandatory verifier                     syllog-ir
  -> reference interpreter                        syllog-interpreter
     or deterministic Wasm emission               syllog-codegen-wasm
  -> bounded Wasmtime execution                   syllog-runtime
```

Supporting crates:

| Crate | Current responsibility | Boundary |
| --- | --- | --- |
| `syllog-cli` | `new`, `add`, `fetch`, `vendor`, `publish`, `check`, `dev`, `test`, `inspect`, `build`, `run`, `schema` | `check` and `dev` are not yet package-wide; several framework commands are absent |
| `syllog-project` | Strict `Syllog.toml` discovery and validation | Bootstrap manifest schema |
| `syllog-package` | Resolver, lockfile, content-addressed cache, vendoring | No hosted registry service; large-graph maturity incomplete |
| `syllog-registry-client` | Signed archive protocol, Ed25519 identity, HTTPS client, local contract registry | Protocol/client only, not a production registry |
| `syllog-dev-server` | Debounced target rebuild loop and structured events | Single-file compilation; not a package-aware service |
| `syllog-proxy` | Provider ABI, streaming, pipelines, retries, circuits, cancellation | Not connected to compiled `.syl` pipelines |
| `syllog-provider-*` | OpenAI, Anthropic, and local provider adapters | Live tests are opt-in and credential-dependent |
| `syllog-spec-tests` | Governance and language conformance contracts | Corpus, property, and fuzz depth incomplete |

The historical root `src/` tree is not a Cargo workspace member and is not part
of the active architecture.

## 4. Pillar 1 — Syllog Language

### 4.1 Implemented

- Pest grammar is the single source of syntax authority.
- Span-aware diagnostics with human and JSON schema v1 rendering.
- Name/type resolution, algebraic types, match exhaustiveness, pipeline
  contracts, limited affine ownership, borrow/region checks, and effect bounds.
- Typed HIR and verified MIR for the executable subset.
- Reference interpreter and deterministic Wasm emission.
- Wasmtime sandbox with fuel, memory, host-import denial, and effect manifests.
- Package-aware `build`/`run` over a module tree, including locked dependency
  sources from cache or vendor directories.
- Project manifests, lockfiles, package archives, and signed registry contracts.

### 4.2 Required target architecture

1. **One semantic compilation service.** A shared package-compilation API must
   accept a project root or target, discover all package sources, load verified
   dependencies, run the full front end, and return a deterministic
   `PackageCompilation`. The CLI, dev server, test runner, and future LSP must
   consume the same contract.
2. **Stable incremental database.** The compiler database must expose
   content-addressed parse, resolve, type-check, and link queries. Shared source
   edits must invalidate dependents, not unrelated targets.
3. **Exact diagnostic provenance.** Every diagnostic must carry the
   project-relative file, phase, and source range, including diagnostics emitted
   from linked modules and dependency sources.
4. **Frozen language 0.1 profile.** Syntax accepted by the parser but not
   executable must be explicitly rejected or documented as non-executable.
5. **Backend contract.** Interpreter and Wasm must agree on the frozen subset;
   MIR verification is mandatory before either backend runs.

### 4.3 Current gaps

- `syllog check` compiles a single file, not the package graph.
- `syllog dev` fingerprints and compiles target files individually.
- No stable LSP/UTF-16 adapter.
- Ownership/borrowing is a safe subset, not Rust-equivalent.
- Async source execution and native backends are incomplete.
- The standard library is a minimal bootstrap surface.

## 5. Pillar 2 — Syllog Train

### 5.1 Status

**PROPOSED. No training implementation exists in the baseline.**

### 5.2 Target architecture

```text
dataset manifest -> deterministic preprocessing -> training plan
  -> bounded trainer -> checkpoint -> evaluation -> promotion evidence
```

Proposed components:

| Component | Responsibility |
| --- | --- |
| `syllog-train` facade | Stable API for plans, runs, checkpoints, and evaluation |
| Dataset manifest | Versioned, content-addressed dataset identity, license, provenance, and split rules |
| Preprocessing | Deterministic, sandboxed transforms with recorded parameters and output hashes |
| Training plan | Model spec, hyperparameters, seed, resource budget, and stop conditions |
| Trainer | CPU reference backend first; optional accelerator backend behind an explicit feature |
| Checkpoint format | Versioned model/optimizer state, plan hash, dataset hash, and resumability metadata |
| Evaluation harness | Held-out evaluation, contamination checks, reproducibility report |
| Artifact store | Content-addressed local store; optional registry publication with signatures |

### 5.3 Boundaries

- Training code is not part of the compiler trust boundary. It consumes
  versioned data and produces versioned artifacts.
- Untrusted datasets must never execute arbitrary code during preprocessing.
- Resource budgets (CPU, memory, disk, time) are mandatory and enforced.
- No paid infrastructure is required for the reference path; CPU-first training
  and small deterministic fixtures are the acceptance baseline.
- Checkpoints must not contain credentials or unredacted personal data.

### 5.4 Dependencies

Pillar 1 (language/runtime for typed training components), package and artifact
formats, and the evaluation/provenance contracts in Pillar 6.

## 6. Pillar 3 — Syllog AI

### 6.1 Implemented prototype

- Typed agent/pipeline declarations parse and type-check.
- Provider ABI and registry snapshots.
- Bounded streaming OpenAI, Anthropic, and local adapters.
- Pipeline execution with retries, deadlines, circuit breakers, cancellation,
  and lifecycle events.
- Effect/capability inference and Wasmtime enforcement for the compiled subset.

### 6.2 Target architecture

```text
typed model/tool/agent declarations
  -> capability and budget planning
  -> provider-neutral execution graph
  -> evidence/provenance record
```

Required contracts:

- **Model contract:** provider, model identifier, context/output limits,
  modalities, determinism class, and cost/rate metadata.
- **Tool contract:** typed input/output, effect set, timeout, retry policy, and
  authorization boundary.
- **Agent graph:** explicit nodes, edges, fan-out bounds, cancellation, and
  human-approval points.
- **Budget policy:** tokens, wall time, memory, network destinations, and
  monetary cost where applicable.
- **Evidence record:** inputs, declared capabilities, provider responses,
  lifecycle events, and artifact hashes, with secrets excluded.

### 6.3 Current gaps

- `.syl` agent declarations are not lowered into an executable provider graph.
- Provider prototypes are Rust APIs, not a stable compiled ABI.
- No production secret store, keychain, or workload identity.
- No live-provider qualification in this workstream.

## 7. Pillar 4 — Syllog Collective

### 7.1 Status

**PROPOSED. No collective runtime exists.**

### 7.2 Target architecture

Collective intelligence is treated as a governed distributed-systems problem,
not as an emergent property to be assumed.

Proposed components:

| Component | Responsibility |
| --- | --- |
| Identity | Cryptographic participant identity, namespace, and revocation |
| Task protocol | Versioned task proposal, claim, result, and dispute messages |
| Evidence graph | Content-addressed claims, sources, evaluations, and provenance |
| Coordination | Bounded fan-out, quorum, deadlines, and deterministic merge rules |
| Governance | Human approval, conflict resolution, audit, and stop control |
| Isolation | Per-participant capability and resource policy |

### 7.3 Security requirements

- Sybil, collusion, prompt-injection, data-poisoning, and replay threats require
  explicit threat models and adversarial tests.
- No participant may grant itself capabilities or approve its own promotion.
- Collective output must retain source attribution and disagreement, not only a
  consensus summary.
- A collective stop control must be independent of the participants it stops.

## 8. Pillar 5 — Syllog Discovery

### 8.1 Status

**PROPOSED. `evo` and `asi_loop` are not implemented and remain post-1.0
research topics.**

### 8.2 Target architecture

```text
candidate representation
  -> isolated evaluation
  -> reproducible experiment record
  -> independent review
  -> bounded promotion or rejection
```

Required controls:

- Candidates run in the same fuel/memory/capability sandbox as untrusted Wasm.
- Every candidate has a content hash, generator identity, evaluation plan, and
  complete result record.
- Promotion requires independent review, a rollback artifact, and a documented
  stop condition.
- No stable channel permits autonomous self-modification or unreviewed
  recursive optimization.
- Discovery results are evidence, not claims of AGI/ASI.

## 9. Pillar 6 — Syllog Lab

### 9.1 Status

**PROPOSED. No lab runner or experiment store exists.**

### 9.2 Target architecture

| Component | Responsibility |
| --- | --- |
| Experiment spec | Versioned objective, inputs, environment, budget, and acceptance criteria |
| Runner | Local-first execution with pinned toolchain and isolated workspaces |
| Artifact store | Content-addressed datasets, checkpoints, logs, and reports |
| Evaluation | Deterministic metrics, baselines, ablations, and contamination checks |
| Review | Independent reproduction, sign-off, and publication decision |
| Dashboard/reporting | Human-readable evidence, not a substitute for raw artifacts |

The Lab is the reproducibility layer used by Train, AI, Collective, and
Discovery. It must be usable without paid services and must fail closed when a
required artifact or environment is missing.

## 9A. Pillar 7 — Syllog Systems

**Status:** `PROPOSED`. The Rust bootstrap compiler remains authoritative until a qualified successor exists. Syllog Systems is shared infrastructure, not a second language or a replacement for the six existing pillars.

Required architecture: documented memory/resource and concurrency semantics; native target and ABI contracts; safe FFI boundaries; native runtime and standard-library foundations; verified backend parity; reproducible bootstrapping; signed artifacts, rollback and independent qualification. Native execution must not inherit Wasm sandbox claims without equivalent evidence. Select a backend through a reviewed feasibility ADR, not by assumption.

Migration: Rust stage-0 compiler -> native feasibility -> Syllog-written components -> compiler in Syllog -> repeated self-compilation and independent comparison -> operational independence for supported builds. Retain the Rust bootstrap and recovery path. Full self-hosting and Rust retirement are post-1.0 objectives, not launch blockers. All support claims must be scoped to independently verified targets. See [SYLLOG_SYSTEMS_PROGRAMME.md](SYLLOG_SYSTEMS_PROGRAMME.md).

## 10. Cross-pillar contracts

1. **Version everything at a boundary.** Source editions, diagnostics, manifest,
   lockfile, package archive, provider ABI, artifact manifest, training plan,
   checkpoint, experiment spec, and evidence record each carry an integer
   version.
2. **Content addressing.** Archives, checkpoints, datasets, experiment outputs,
   and release artifacts are identified by SHA-256 over canonical bytes.
3. **Capability manifests.** Static effects and runtime grants must agree; a
   mismatch fails closed before execution.
4. **Evidence records.** Every qualification claim points to a command, exit
   code, commit, tree, toolchain, and artifact hash.
5. **No circular crate dependencies.** The allowed direction is:
   parser -> semantic -> compiler -> backends/runtime/CLI; project/package
   primitives are leaves; higher-level pillars depend on the language spine, not
   the reverse.
6. **No silent fallback.** Unsupported versions, missing dependencies, and
   unavailable artifacts produce explicit errors.

## 11. Security and trust boundaries

- `.syl` source, manifests, lockfiles, package archives, provider responses,
  datasets, checkpoints, and Wasm modules are untrusted inputs.
- The parser and semantic pipeline must reject invalid input without panicking.
- MIR must pass the verifier before interpretation or code generation.
- Wasm execution is bounded by fuel, memory, host imports, and effect policy.
- Package signatures authenticate bytes, not safety or maintainer intent.
- Credentials belong only in process environment or a future secret provider;
  they must never enter source, artifacts, diagnostics, logs, or checkpoints.
- Registry and training services are not trusted merely because they are
  remote; every downloaded artifact is verified locally.

## 12. Deployment topology

The reference topology is local-first:

```text
developer workstation
  -> pinned Rust toolchain
  -> local project + lockfile + cache/vendor
  -> local compiler, dev server, sandbox
  -> optional registry client
  -> optional CI runners
```

Hosted services are optional accelerators, not correctness dependencies. A
future registry, training service, or collective coordinator must be replaceable
by a local contract implementation for testing.

## 13. Architecture decision records required

The following changes require an ADR or RFC before implementation:

- package-wide compilation service API and event protocol changes;
- incremental query/database semantics;
- training plan, checkpoint, and dataset formats;
- provider/agent/tool ABI changes;
- collective identity, task, and evidence protocols;
- discovery candidate and promotion formats;
- lab experiment and artifact formats;
- native backend, memory/concurrency model, ABI/FFI, bootstrap trust and any change to the seven-pillar strategy.

## 14. Current architecture verdict

The language spine is real, tested in part, and intentionally narrow. Train,
Collective, Discovery, Lab, and Systems are architecture proposals, not implementations.
Syllog AI has working provider/pipeline prototypes but no compiled end-to-end
agent graph. The correct description of the baseline is:

> An experimental compiler and bounded runtime with package, registry, and
> provider prototypes, plus an approved architecture for seven pillars that are
> not yet complete.

No statement in this document is an independent qualification.
