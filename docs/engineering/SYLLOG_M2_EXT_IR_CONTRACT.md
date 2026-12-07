# Syllog M2-EXT Intermediate Representation Contract

**Status:** Review-Ready Normative Companion (`RFC 0003`–`0006`)

---

## 1. Single Authoritative Semantic Contract
`Source -> Pest Parser -> AST -> Semantic -> HIR -> MIR -> Mandatory MIR Verifier (SYL3102 / SYL8101–8104) -> {Interpreter | Wasm Codegen -> Sandbox}`.

## 2. Independent MIR Verifier Trust Boundary (`MUST`)
The MIR verifier **MUST NOT** trust frontend ownership success or compiler-generated layout metadata. It **MUST** independently reject:
1. Invalid `LocalId`, duplicate `DefId`, or invalid `AggregateLayout` (`SYL8101`).
2. Out-of-range `Field(idx)` or `Downcast(variant)` without a dominating `SwitchInt(Discriminant(place))` (`SYL8102`).
3. `CopyPlace` on an affine type (`SYL8103`).
4. Uninitialized read, use-after-move, double-drop, move-while-borrowed, aliasing violation, overlapping call arg/ret destinations, or leaked drop obligation (`SYL8104` / `SYL3102`).

## 3. Proposed MIR Operations (Pending Stage Admission)
| Construct | Stage | Operands / Fields | Verifier Invariant |
|---|---|---|---|
| `MirProgram::layouts` | E1 | `BTreeMap<DefId, AggregateLayout>` | Checked size/align, `<= MAX_AGGREGATE_BYTES` |
| `Place` | E1 | `local, projections: Vec<Field(u32) \| Downcast(u32)>` | Valid field/variant index |
| `Rvalue::Aggregate` | E1 | `AggregateKind, Vec<Operand>` | Exact field count/types, all operands `Init && Live` |
| `Rvalue::Discriminant` | E1 | `Place` | Enum layout, tag `Init` |
| `Statement::Drop` | E1 | `Place` | At least one `Init && Live` component |
| `Statement::ArenaOp` | E2 | `ArenaAlloc / ArenaReset / BufOp` | Valid arena scope, checked `U64` capacity |
| `Terminator::HostCall` | E3 | `io_read / io_write, cap_place, ptr, len` | Affine `IoCapability` valid, effect permitted |
| `Terminator::Poll` | E4 | `frame: Place, ready_bb, pending_bb` | Valid `AsyncFrame`, no borrows across yield |
