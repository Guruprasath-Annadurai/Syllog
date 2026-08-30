# RFC 0001: Field-Sensitive Affine Places

## Status

Draft, with an experimental front-end implementation on the Layer 1 development
branch. Owner: Language Steering Group. The semantics cannot be promoted into
the executable Syllog 0.1 profile before the required review period and backend
evidence are complete.

## Motivation

Whole-aggregate ownership rejects independent use of sibling fields and cannot
model safe, useful systems programs. Syllog needs deterministic rules for
partial moves and projected loans before references can enter the executable
profile.

## Decision

A place is a local root followed by zero or more named-field projections. Two
places overlap exactly when they have the same root and either projection list
is a prefix of the other. Sibling projections therefore do not overlap.

Consuming a non-`Copy` place marks that move path unavailable. A later access is
invalid when its path is an ancestor or descendant of a moved path. This permits
moving `pair.left` and then `pair.right`, while rejecting a second move of
`pair.left` and rejecting a move of `pair` after either field moved. Consuming a
`Copy` projection does not move it.

A mutable loan conflicts with every overlapping live loan. A shared loan
conflicts only with an overlapping mutable loan. Moving a place conflicts with
every overlapping live loan. Non-lexical loan end points are the final uses of
the reference binding within the current block.

Control-flow joins conservatively union moved paths: a path moved on any branch
is unavailable after the join. This RFC does not specify dereference
projections, array indexes, user-defined `Copy`, assignment, partial drop,
reborrow parent suspension, or general lifetime solving.

Constructor patterns introduce arm-local variables with the declared payload
types. Each payload variable follows the same affine rules as a `let` binding;
moving it twice is invalid. Pattern bindings shadow outer locals only for their
arm and cannot alter the outer local's ownership state. Destructuring still
requires partial-drop MIR before it can enter the executable profile.

## Interfaces and grammar

No grammar or public AST schema changes. The ownership pass derives place paths
from existing identifier and field expressions. Existing diagnostics retain
their meanings:

- `SYL2602`: use or borrow of a moved or partially moved overlapping place.
- `SYL2603`: overlapping mutable/shared loan conflict.
- `SYL2605`: move of a place overlapping a live loan.

## Alternatives

Keeping whole-aggregate ownership was rejected because it forbids sound sibling
operations. Treating all fields independently without ancestor checks was
rejected because it would permit use of a partially moved aggregate. A full
Rust-compatible place and region model in one change was rejected because the
current grammar has no dereference, indexing, assignment, or loop constructs to
give those rules observable source semantics.

## Conformance tests

Required semantic tests cover sibling non-`Copy` moves, repeated field moves,
partial-aggregate moves, disjoint mutable loans, root/field overlap, and moves
through live field loans, conservative branch joins, affine match payloads,
nested constructors, and pattern shadowing. Promotion additionally requires
partial-drop MIR, interpreter/Wasm differential tests, and fuzzing.

## Compatibility

Affected edition: experimental Syllog 0.1 front end. Programs previously
rejected solely because sibling fields were treated as one place may now pass
front-end analysis. The closed executable profile remains unchanged and still
rejects field expressions with `SYL3003`; there is no runtime, ABI, artifact,
manifest, or lockfile change.

## Security impact

Prefix overlap is fail-closed for every place form currently representable.
Unknown projected types are treated as affine. The feature must not support a
memory-safety claim until partial-drop elaboration, lifetime solving, mutation,
concurrency rules, MIR verification, and backend agreement are independently
verified.

## Rollout

Land the semantic implementation and adversarial tests behind the existing
front-end/executable-profile boundary. After RFC acceptance and full MIR/backend
evidence, remove only the corresponding field-expression executable gate.

## Rollback

Revert to whole-root ownership analysis while retaining `SYL2602`, `SYL2603`,
and `SYL2605`. No serialized format or public runtime state requires migration.
