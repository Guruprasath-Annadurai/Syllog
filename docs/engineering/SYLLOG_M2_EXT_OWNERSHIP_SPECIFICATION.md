# Syllog M2-EXT Projected Ownership & Initialization Specification

**Status:** Review-Ready Normative Companion (`RFC 0003`, Reconciled with `RFC 0001` & `c7e51de`)

---

## 1. Separated Composable State Domains (`MUST`)
MIR verification **MUST** track five orthogonal state domains per function (never collapsed into one lattice):
1. **`InitState`:** `Uninit | Init | PartialInit(bitmask)` per local and product field.
2. **`MoveState`:** `Live | Moved | PartialMoved(bitmask)` per non-`Copy` local and product field.
3. **`LoanState`:** Active loans `Loan { place: Place, kind: Shared | Mutable, end_point }` tracked independently of `InitState`.
4. **`VariantState`:** `Unknown | Known(variant_idx)` established only by `SwitchInt(Discriminant(place))`.
5. **`DropObligation`:** Compiler lowering **MUST** emit explicit `Statement::Drop(Place)` for every live non-`Copy` local/field at scope exit, overwrite, and early return. The MIR verifier **MUST NOT** silently insert missing drops; it **MUST** reject any CFG path that leaks a live obligation (`SYL8104`).

## 2. Place Projections, `Copy` Eligibility, & CFG Joins (`MUST`)
- **Projections:** `Place { local: LocalId, projections: Vec<Field(u32) | Downcast(u32)> }`. Two places overlap iff they share `local` and one projection prefix is a prefix of the other; sibling fields (`p.0`, `p.1`) are disjoint.
- **`Copy` Eligibility:** Only `()`, `Bool`, `I64`, `U64`, and unit enums are `Copy`. User `struct`s and payload `enum`s are **affine** (`!Copy`); `CopyPlace` on an affine type **MUST** be rejected (`SYL8103`).
- **Overlap & Loan Rules:** Moving or mutating a `Place` conflicts with any overlapping live `Shared` or `Mutable` loan. `Mutable` loan conflicts with any overlapping loan; `Shared` loan conflicts with any overlapping `Mutable` loan.
- **CFG Joins:** `InitState` and `MoveState` merge conservatively (a component is `Init && Live` iff `Init && Live` on all incoming edges). `LoanState` unions active loans across incoming edges. Conditional initialization on a subset of incoming edges requires compiler-emitted drop flags or explicit rejection of uninitialized read (`SYL8104`).
