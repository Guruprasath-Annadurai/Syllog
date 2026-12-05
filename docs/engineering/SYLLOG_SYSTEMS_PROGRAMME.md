# Syllog Systems — Founder Decision and Engineering Programme

**Decision:** SYLLOG-FD-002 | **Master architecture:** v1.1 | **Status:** FOUNDER_APPROVED_STRATEGY / IMPLEMENTATION_PROPOSED

## Founder decisions
All four selections are A: establish Syllog Systems as pillar seven; progressively replace Rust through compiler self-hosting; compete in systems programming and advanced AI; preserve M0–M11 and phase systems capabilities in gradually. This supersedes six-pillar strategic language prospectively, not historical evidence. The original six pillars, launch gates, Antigravity implementation role, separate independent qualification, zero-budget constraint, and GitHub synchronization policy remain in force.

## Architecture and scope
Syllog Systems provides shared native compilation, resource and memory semantics, concurrency, ABI and FFI, systems libraries, performance tools, and compiler bootstrapping. Keep a single language specification and verified IR. Evaluate backend options with an ADR; no backend is selected here. Explicitly separate native trust boundaries from Wasm; native code has no automatic sandbox guarantee. Keep low-level operations explicitly scoped and reviewable; no weakening of current Rust bootstrap safety policies. External dependencies may remain where necessary and must be inventoried; self-hosting is not proof of dependency independence.

## Acceptance register
All rows PROPOSED. Freeze workloads and thresholds before measuring; use equivalent workloads, hardware, optimization and toolchains; publish raw results and limitations.

| Gate | Objective | Required evidence |
|---|---|---|
| SYS-01 | Memory safety | Specified ownership/resource guarantees, negative conformance, adversarial tests and independent soundness review |
| SYS-02 | Native performance | Matched optimized Rust reference workloads; competitive measured throughput and latency |
| SYS-03 | Compilation speed | Reproducible cold/warm/incremental benchmarks; proposed 2x speed target on predeclared development workloads, not a prediction |
| SYS-04 | Developer simplicity | Controlled task-completion study, errors and completion time versus appropriate Rust baseline |
| SYS-05 | Resource efficiency | Peak memory, CPU and resource cleanup benchmarks under equivalent workloads |
| SYS-06 | Concurrency | Defined memory model, race/aliasing rejection and synchronization/cancellation stress tests |
| SYS-07 | Portability | Actual native builds and execution on supported Linux, macOS and Windows targets |
| SYS-08 | Interoperability | Versioned C ABI and tested Rust/Python integration paths, explicit FFI ownership and error contracts |
| SYS-09 | Self-hosting | Stage-0 builds Syllog-written compiler; stage-1 rebuilds stage-2; repeatable artifacts or explained nondeterminism, independent differential conformance and bootstrap provenance |
| SYS-10 | Reliability | Independently qualified reference applications, resource tests, security review and documented support boundaries |

## Execution stages
- S0 (current): Rust bootstrap; preserve working compiler and M0/M1 gates.
- S1: Native feasibility and memory/concurrency/ABI specification; review ADR and RFCs before normative changes.
- S2: Implement and verify limited native backend and systems libraries, with interpreter/Wasm/native parity on the supported intersection.
- S3: Implement selected non-critical compiler/tooling components in Syllog and compare behavior against Rust references.
- S4: Bootstrap Syllog-written compiler with stage-0; repeatedly self-compile, verify artifacts, test failure paths and have independent reviewer reproduce.
- S5: Audit build/runtime/toolchain dependencies; migrate supported builds only after compatibility, security, performance, recovery and independent review. Retain historical Rust compiler as recovery/reference.

## Roadmap and governance
M0–M2 preserve current foundation work; M3–M5 systems design and feasibility; M6–M9 bounded prototypes; M10 native and bootstrap feasibility; M11 release independently qualified supported features. Full self-hosting and Rust retirement are post-1.0 goals. H2 2028 remains a readiness-dependent planning target. No immediate rewrite, no mandatory native production feature added to 1.0, no automatic Rust retirement, no unsupported AGI/ASI claims, no paid infrastructure or unapproved training. Each engineering slice follows the existing exact-candidate evidence, commit/push, draft PR, hosted CI and independent qualification policy. No direct main changes or unapproved merge/release.

## Current disposition
Systems architecture approved; all technical gates unqualified. M0/M1 work continues unchanged. The unavailable Mac candidate remains unverified. The exact security tip `76e84143f077750f9ea3cc968cd498a3b2d5a330` has Ubuntu and Windows PASS and macOS CANCELLED in [run 47402715949](https://github.com/Guruprasath-Annadurai/Syllog/actions/runs/47402715949), as observed during the CTO review. Full hosted CI on this tip and independent qualification remain pending; the earlier three-OS pass belongs only to `7607170528dd1eaa73ea90f336b5cf7e0e4686b2`.
