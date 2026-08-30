# Layer 1 implementation ledger

Updated: 2026-08-29

## Current decision

**NO-GO.** A closed executable subset is now defined and fail-closed, but the
requested ownership and async foundations are not complete. Syllog must not make
Rust-level memory-safety or general source-async claims.

## Frozen semantics and traceability

- [x] Closed Syllog 0.1 executable profile written
- [x] Parser-to-HIR-to-MIR phase trace exposed by strict compilation
- [x] Explicit `frontend` and `executable` conformance profiles
- [x] `SYL3003` for parsed/typed constructs lacking equivalent execution
- [x] `SYL3201` for unsafe experimental async frames
- [x] Single-source and package build paths apply the target-neutral gate
- [x] Async metadata, domain metadata, references, fields, and divergent types
      fail closed instead of being silently erased
- [ ] Exact package source filenames for post-link executable diagnostics
- [ ] Parser recovery and required parser/semantic/MIR fuzz evidence
- [ ] Differential corpus for every operation in the closed profile

## Ownership and borrowing

- [x] Whole-local affine moves, lexical borrow conflicts, selected region
      checks, conservative match joins, MIR use-after-move/double-drop
      verification, and drop insertion remain tested
- [x] Experimental named-field move paths with conservative branch union
- [x] Experimental named-field shared/mutable loans with prefix overlap
- [ ] Independently initialized projections and partial initialization
- [ ] Reborrow parent/child loan suspension and restoration
- [ ] General region constraints, lifetime solving, variance, and subtyping
- [ ] Loop source syntax and ownership fixed-point analysis
- [x] Arm-local affine match payload bindings, including nested constructors
- [ ] Partial-drop MIR elaboration for destructured values
- [ ] Dereference, assignment, and mutation-through-reference semantics
- [ ] Defined and enforced `Send`/`Sync` rules
- [ ] Pinning and self-reference rules
- [ ] Interior-mutability primitives with explicit synchronization invariants
- [ ] Thread/task race-safety model and adversarial evidence

## Async semantics

- [x] `async fn`/`await` parse and receive front-end diagnostics
- [x] Experimental transition graphs are structurally verified
- [x] Strict execution rejects the prototype rather than erasing suspension
- [ ] General source expression/control-flow lowering into state machines
- [ ] Precise per-suspension liveness and frame layout
- [ ] Source `spawn`, task handles, and nested structured scopes
- [ ] Cancellation propagation, panic, and exactly-once drop elaboration
- [x] Front-end rejection of live and direct field borrows across each `await`
- [ ] Pinned-frame/self-reference rules
- [ ] Interpreter execution of suspend/resume/cancel semantics
- [ ] Wasm execution with resumable values, child tasks, cancellation, and drops
- [ ] Interpreter/Wasm async differential and fault-injection corpus

## Claim boundary

The frozen scalar profile is evidence that unsupported behavior fails early; it
is not completion of ownership or async. Promotion requires specification,
source diagnostics, HIR/MIR semantics, verifier invariants, interpreter and Wasm
agreement, positive/negative/adversarial tests, and updated traceability rows.
