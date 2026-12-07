# Syllog M2-EXT Intermediate Representation Contract

**Status:** Draft Specification (Pending Formal Ratification)

## 1. Single Authoritative Semantic Contract
`Source -> Parser -> AST -> Semantic -> HIR -> MIR -> Mandatory MIR Verifier -> {Interpreter | Wasm Codegen -> Sandbox}`.
No backend (interpreter or Wasm) may bypass `syllog-ir::verify` or implement divergent ownership/layout rules.

## 2. Proposed MIR Extensions
| MIR Construct | Operands / Fields | Verifier Rule | Failure / Trap |
|---|---|---|---|
| `MirProgram::layouts` | `BTreeMap<DefId, AggregateLayout>` | No duplicate `DefId` or discriminant; `size <= MAX_AGGREGATE_BYTES` | Invalid MIR (`SYL8001`) |
| `Place` | `local: LocalId, projections: Vec<Field(u32) \| Downcast(u32)>` | Field index `< variant.fields.len()`; `Downcast` guarded by `Discriminant` | Invalid MIR (`SYL8002`) |
| `Rvalue::Aggregate` | `AggregateKind, Vec<Operand>` | Operand count and types match layout; all operands initialized/moved cleanly | Invalid MIR (`SYL8003`) |
| `Rvalue::Discriminant` | `Place` | Target place has enum layout and tag is `Init` | Invalid MIR (`SYL8004`) |
| `Statement::Drop` | `Place` | Target place has at least one `Init` component (partial-drop allowed) | Invalid MIR (`SYL8005`) |
| `Statement::BufAlloc / BufOp` | `cap: Operand, elem_ty, op` | `cap` is `U64`; cumulative memory accounting checked | `AllocError` / Trap |
| `Terminator::HostCall` | `intrinsic, args, cap: Place` | `cap` is valid affine capability token; effect permitted by manifest | `IoError::denied` / Trap |
| `Terminator::Poll` | `frame: Place, target_ready, target_pending` | Frame layout matches `AsyncFrame`; no borrows across yield | Trap on double-poll |
