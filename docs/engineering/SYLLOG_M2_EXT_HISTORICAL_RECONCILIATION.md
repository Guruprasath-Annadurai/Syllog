# Syllog M2-EXT Historical Compiler Reconciliation

**Directive:** `SYLLOG-M2-EXT-ARCHITECTURE-ULTRA-MEGA-01` (`SYLLOG-FD-004`)
**Local Historical Commit:** `c7e51dedc26a8c5ccc6b400b223e47c2a55ec3cf` (`tree 5f4cd234e1d1e0ad9f312ecfd0760330597dc1c5`) — *Add projected MIR ownership verification* (exists in local `layer-1-language-core` / recovery bundle only; NOT in current remote `antigravity/syllog-m2-developer-ecosystem-mega01`).
**Local Bundle:** `/Users/ag/syllog-recovery/syllog-mac-20261207-010601.bundle` (SHA256 `048206757d2233fa9a10097229ceefe340cc59491f0aa9d1f951bf41274dcf0d`).

---

## 1. Projected MIR Ownership & Partial Initialization Comparison

| Aspect | Historical `c7e51de` / `RFC 0002` (Local Only) | Current Remote `f9e55ca` (`RFC 0001` Front-End) | M2-EXT Target (`RFC 0003` / Stage E1) |
|---|---|---|---|
| **Place Representation** | `Operand::CopyPlace(Place)` & `MovePlace(Place)` (1-level product field only) | Front-end `ownership.rs` tracks nested `PlacePath` for borrows & moves; MIR has whole-local only | Extend MIR `Place` with `Field(u32)` and `Downcast(u32)` for nested structs and enum payloads |
| **Aggregate Layouts** | `MirProgram` carries `DefId`-keyed layout table (1 variant discr=0 for products) | Not yet in executable MIR (`compile_executable` rejects structs/payload enums) | Deterministic `AggregateLayout` table for both structs and tagged unions (`Result<T, E>`, `Option<T>`) |
| **Partial Moves & Drops** | Definite-init per scalar/field; partial-root drop drops only live fields | Front-end `SYL2602` rejects overlapping ancestor/descendant moves; no partial-drop MIR | Mandatory MIR verifier tracks per-component init/moved/borrowed state across CFG joins and emits partial drops |
| **Borrow Tracking** | Deferred in `RFC 0002` | Non-lexical block-scoped shared/mutable loans in `ownership.rs` (`SYL2603`, `SYL2605`) | Preserve front-end loan checks and enforce no-alias / no-move-while-borrowed invariants in MIR verifier |
| **Disposition** | `UNIQUE_POTENTIALLY_VALUABLE` / `REQUIRES_RFC` | Qualified M0/M1 baseline (`AGG-01`..`10`, `DISC-01`..`13`) | Architectural input for `RFC 0003` (`E1`); NOT cherry-picked without formal RFC ratification |

## 2. Uncommitted Compiler Patch (`enterprise-complete.patch`)
- Reviewed locally across 11 compiler files (`syllog-parser`, `syllog-semantic`, `syllog-ir`, `syllog-compiler`).
- Contains experimental grammar/AST/async-lowering/ownership extensions; classified `REQUIRES_RFC`.
- Private configuration (`opencode.json`) and raw patch contents are excluded from publication.
