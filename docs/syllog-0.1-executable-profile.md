# Syllog 0.1 Executable Profile

**Status:** Frozen candidate for Layer 1 review. Language edition `2026`.

This document defines the closed subset accepted by `syllog check`, `syllog
build`, and `syllog run`. The parser and semantic tooling accept additional
design-level constructs for diagnostics and editor use. Acceptance by the
front end is not permission to execute: `compile_executable` applies diagnostic
`SYL3003` before MIR whenever interpreter and Wasm behavior is not equivalent.

## Exact executable subset

An executable 0.1 program may contain module and import declarations, visibility
markers, product/tagged-union type declarations, and functions. Agent, pipeline,
safety-bound, and reactive-state declarations are rejected because they have no
runtime lowering. A package entry is a zero-parameter `main` whose
result is `()`, `I64`, or `U64`.

Executable function signatures and local bindings use only:

- `()`, `Bool`, `I64`, and `U64`;
- payload-free declared enums;
- no references, strings, arrays, tuples, structs, states, `Option`, `Result`,
  provider values, or other primitive widths.

Executable statements are `let`, `return`, and expression statements. Executable
expressions are Boolean and integer literals, local references, direct function
calls, payload-free enum variants, and the following binary operators: `+`, `-`,
`*`, `/`, `==`, `<`, `&&`, and `||`. Matches are executable over `Bool` and
payload-free enums when semantic analysis proves them exhaustive. Executable
matches cannot contain guards, bindings, or payload destructuring.

The following parsed forms are not executable in 0.1 and fail closed:

- `async fn` and `await`; current state machines are experimental metadata and
  do not define source execution;
- shared or mutable reference types and borrow expressions;
- struct/state values, field access, mutation, dereference, reborrowing, pinning,
  interior mutability, `Send`, or `Sync`;
- strings, arrays, tuples, `Option`, `Result`, enum payload construction or
  extraction, unary expressions, and nested block expressions;
- source-level `spawn`, task scopes, loops, assignment, closures, traits,
  generics, `unsafe`, FFI, and native concurrency.

Some items in the last group do not parse and produce `SYL0001`. Forms which do
parse but cannot execute produce `SYL3003` with the construct's source span.
Borrowed locals retained by the experimental async-frame lowering produce
`SYL3201`. MIR construction failures produce `SYL3101`; verifier failures
produce `SYL3102`. No rejected construct is silently erased by the strict
compilation API.

## Pipeline and authority

The normative target-neutral compilation sequence is:

```text
UTF-8 source
  -> Pest parser + span-aware AST
  -> declaration validation
  -> deterministic name resolution + type checking
  -> ownership analysis + effect analysis
  -> typed, versioned HIR
  -> experimental async-frame validation
  -> closed executable-profile validation
  -> control-flow MIR
  -> MIR structural/type/affine verifier
  -> reference interpreter OR deterministic Wasm encoding
```

`compile` is the front-end tooling API. `compile_executable` is the executable
profile API. The CLI check/build/run paths use the latter for single-source
programs. Backends may consume only MIR accepted by `syllog_ir::verify`.

## Traceability matrix

Legend: **Yes** is implemented and exercised; **Gate** means explicitly rejected
before MIR; **N/A** means the construct has no runtime representation; **No** is
a Layer 1 blocker rather than a supported feature.

| Feature | Specification | Parser | Semantics | HIR | MIR | Verifier | Interpreter | Wasm | Positive tests | Negative tests | Documentation |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| UTF-8 syntax and spans | LRM §2, §14 | Yes | N/A | spans retained | N/A | N/A | N/A | N/A | parser corpus | malformed syntax | LRM |
| modules/imports/visibility | LRM §3, §14 | Yes | Yes | Yes | N/A | N/A | linked functions | linked functions | module tests | visibility/cycle tests | semantic guide |
| `()`/`Bool`/`I64`/`U64` | this profile | Yes | Yes | Yes | Yes | Yes | Yes | Yes | execution/differential | type corruption | this profile |
| payload-free enums | this profile | Yes | Yes | Yes | Yes | Yes | Yes | Yes | enum branch execution | non-exhaustive match | this profile |
| functions/calls/locals/return | this profile | Yes | Yes | Yes | Yes | Yes | Yes | Yes | compiler/runtime suites | arity/name/type errors | this profile |
| closed `match` | this profile | Yes | exhaustive | Yes | switch MIR | Yes | Yes | Yes | match conformance | missing variants | LRM §14.1 |
| supported binary operators | this profile | Yes | typed | Yes | Yes | Yes | Yes | Yes | arithmetic differential | invalid operand types | this profile |
| structs/states/fields | design-level | Yes | partial | Yes | Gate | N/A | field MIR only | No | front-end tests | `SYL3003` | feature status |
| enum payloads/`Option`/`Result` | design-level | Yes | Yes | Yes | Gate/partial | partial | partial MIR only | No | semantic tests | `SYL3003` | feature status |
| strings/arrays/tuples | design-level | Yes | partial | Yes | Gate/partial | partial | partial | No | front-end tests | `SYL3003` | this profile |
| references/borrows | experimental | Yes | whole-root partial | Yes | Gate/partial | local-only partial | value-copy model | scalar-copy model | ownership unit tests | `SYL260x`, `SYL3003` | Phase 8 ledger |
| async/await | experimental | Yes | partial | Yes | metadata only | graph verifier | synchronous MIR | metadata exports | async graph tests | `SYL2501`, `SYL3201`, `SYL3003` | Phase 7 ledger |
| agents/pipelines/safety bounds | design-level | Yes | partial | metadata | Gate | N/A | No | No | front-end tests | `SYL3003` | feature status |
| spawn/task scopes/cancellation | planned | No | No | No | No | metadata only | No | metadata only | runtime Rust tests only | No source tests | feature status |
| mutation/loops/traits/concurrency traits | planned | No | No | No | No | No | No | No | No | syntax rejection | feature status |

## Determinism and failure behavior

Name and module ordering, HIR serialization, MIR verification, core interpreter
results, and Wasm bytes are deterministic for the supported scalar subset. This
claim excludes wall clocks, scheduling, host I/O, networks, providers, and all
rejected constructs. Integer overflow and division failure trap in the reference
interpreter; differential conformance must cover any operation promoted into the
Wasm profile before it becomes normative.

## Memory-safety claim

Syllog 0.1 makes no Rust-equivalent memory-safety claim. The executable profile
currently excludes references precisely because the interpreter and Wasm backend
do not implement an equivalent address/alias/lifetime model. Existing affine
MIR validation is useful corruption resistance, not proof of source-language
memory safety, data-race freedom, `Send`/`Sync`, pinning, or safe interior
mutability.
