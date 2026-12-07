# Syllog M2-EXT Projected Ownership & Initialization Specification

**Status:** Draft Specification (Companion to `RFC 0003` & `RFC 0001` — Reconciled with `c7e51de`)

## 1. Per-Place State Lattice
Every local root and projected place (`Place { local: LocalId, projections: Vec<Projection> }` where `Projection ::= Field(u32) | Downcast(u32)`) has an abstract state tracked by the mandatory MIR verifier:
- `Uninit` (declared, never initialized, or fully/partially moved/dropped)
- `Init` (all leaf components initialized)
- `Moved` (explicitly consumed; cannot be read or moved again without full re-initialization)
- `PartialInit { live_mask }` (some sibling fields `Init`, others `Uninit`/`Moved`)
- `Borrowed { kind: Shared | Mutable, loan_id }`

## 2. Mandatory MIR Verifier Transitions (Fail-Closed)
1. **Whole-local / Field Read (`CopyPlace`):** All leaf components of `Place` MUST be `Init` and not `Mutable`-borrowed.
2. **Move (`MovePlace`):** All leaf components MUST be `Init` and have zero overlapping live loans (`Shared` or `Mutable`). Marks those components `Moved` (or `PartialInit` on parent).
3. **Borrow (`Ref(kind, Place)`):** `Place` MUST be `Init`. `Mutable` conflicts with any overlapping `Shared`/`Mutable` loan; `Shared` conflicts with any overlapping `Mutable` loan.
4. **Assignment (`Assign(Place, Rvalue)`):** Assigning to a root or field overwrites only that target; if the target is non-`Copy` and currently `Init`, MIR must first emit `Drop(Place)` (no silent leak).
5. **CFG Joins:** Merge state conservatively: a component is `Init` after a join iff it is `Init` on ALL incoming paths; if `Init` on some and `Moved`/`Uninit` on others, emit conditional drop flags or reject uninitialized read.
6. **Pattern Matching & `Downcast`:** `Downcast(variant)` is valid ONLY after `SwitchInt(Discriminant(place))` has proven the active variant; payload bindings follow affine move rules.
7. **Partial Drop (`Drop(Place)`):** Dropping a partially moved root drops ONLY its remaining `Init` components; dropping an already `Moved`/`Uninit` place is rejected as invalid MIR.
8. **Function Boundaries & Returns:** Return values must be fully `Init`; all non-returned `Init` locals/fields are dropped before `Return`.
