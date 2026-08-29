# ADR 0003: Separate Front-End Acceptance from Executable Conformance

## Status

Accepted for the Syllog 0.1 Layer 1 candidate.

## Context

The parser and type checker accept constructs that MIR or the Wasm backend do
not execute. The prior `syllog check` path stopped after effects, so a program
could be reported valid and fail later in `build` or, for prototype async,
execute without the source-level suspension semantics implied by its syntax.

## Decision

Keep `compile` as the compatibility-preserving front-end tooling API. Add
`compile_executable` and a closed executable-profile gate. The CLI check/build/run
single-source paths use the strict API. Parsed but unsupported HIR emits stable
diagnostic `SYL3003`; unsafe experimental async frames emit `SYL3201`. Successful
strict compilation records HIR, async, executable-profile, MIR-lowering, and
MIR-verification phases.

## Alternatives considered

- Shrink the parser immediately. Rejected because editor diagnostics and design
  fixtures already depend on the broader AST, and this would be needlessly
  source-breaking.
- Let every backend reject independently. Rejected because `check` would remain
  misleading and interpreter/Wasm divergence would persist.
- Treat prototype async metadata as executable async. Rejected because counting
  await points is not source-level suspension, cancellation, or drop semantics.

## Consequences

Previously accepted `syllog check` inputs may now fail with an actionable
executable-profile diagnostic. Front-end library users retain existing behavior.
Each future promotion must remove a gate only after specification, MIR,
verification, interpreter/Wasm differential tests, and documentation exist.

## Security impact

The compiler fails closed before backend execution. Reference and async syntax
cannot be used to imply aliasing, lifetime, cancellation, or race guarantees
that the runtime does not enforce.

## Compatibility

This changes CLI checking behavior but not grammar, AST, HIR schema, MIR schema,
artifact format, manifests, or lockfiles. Migration is to rewrite the program to
the documented executable subset or continue using front-end tooling until the
feature is promoted.

## Reversal strategy

Remove an individual rejection only through an RFC and conformance evidence.
The separation between front-end and executable compilation remains even after
the current profile grows.
