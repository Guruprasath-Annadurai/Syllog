# Syllog M2 Historical Compiler Reconciliation

**Directive:** `SYLLOG-ANTIGRAVITY-M2-UNIFIED-RECOVERY-ULTRA-01`
**Authority:** `SYLLOG-FD-003` (M0/M1 closure preserved; no unapproved language changes)
**Mac Bundle:** `/Users/ag/syllog-recovery/syllog-mac-20261207-010601.bundle`
**Verified Bundle SHA256:** `048206757d2233fa9a10097229ceefe340cc59491f0aa9d1f951bf41274dcf0d`
**Uncommitted Patch:** `/Users/ag/syllog-recovery/uncommitted-20261207-010804/enterprise-complete.patch` (11 compiler files)

---

## 1. Classification of Recovered Commits & Patch

| Artifact | Summary | Classification | Rationale & Action |
|---|---|---|---|
| Commit 1 (`a325acb6b853cc1887b08c22b6215c49b9e34626`) | Package-aware CLI compilation (`frontend.rs`, `package_check.rs`, 8 files) | `SUPERSEDED_BY_VERIFIED_IMPLEMENTATION` | Superseded by `crates/syllog-workspace` unified compilation authority shared across CLI, dev-server, and LSP (`M2-G02`, `DEV-01`..`DEV-10`). |
| Commit 2 (`15bf4dae42b4edc72c5bdaf53757b5e729161eb6`) | Historical dependency remediation (`Cargo.lock`, `Cargo.toml`) | `SUPERSEDED_BY_VERIFIED_IMPLEMENTATION` | Superseded by current `Cargo.lock` + Wave J `serde_json` advisory remediation (`>=1.0.157`). |
| Commit 3 (`802b822254e4d0b8063e0e20110bca42ff57426a`) | Comparison operand typing through MIR and Wasm (`bool_test_regression.rs`, `mir_lower.rs`) | `EQUIVALENT_IMPLEMENTATION_EXISTS` | Independently implemented and verified in `syllog-m1-convergence-mega02` (`124aca6`) and preserved by `differential_conformance` + `test_inspect.rs`. |
| Commit 4 (`b68cb8a425f359260894043713716c29dbf8f875`) | Shared dev-server compilation (`syllog-build`, `dev_gates.rs`, 19 files) | `SUPERSEDED_BY_VERIFIED_IMPLEMENTATION` | Superseded by `syllog-workspace` + `syllog-dev-server` + Wave C dependency archive invalidation (`DEP-INV-01`..`DEP-INV-10`). |
| Commit 5 (`c7e51dedc26a8c5ccc6b400b223e47c2a55ec3cf`) | Projected MIR ownership verification & `docs/rfc/0002-projected-mir-initialization.md` (14 files) | `REQUIRES_RFC` / `UNIQUE_POTENTIALLY_VALUABLE` | Extends `syllog-ir::verify` and `mir_lower` with projected-place initialization tracking; deferred to post-RFC / M3+ to preserve M0/M1 closure and `RFC-A` review boundary. |
| `enterprise-complete.patch` (uncommitted, 11 files) | Experimental parser grammar, AST, async lowering, MIR lowering, and field-sensitive ownership | `REQUIRES_RFC` / `UNIQUE_POTENTIALLY_VALUABLE` | Contains unapproved grammar/AST/ownership/async changes; preserved in local recovery archive and NOT cherry-picked into M2. |

---

## 2. Privacy & Provenance Compliance

- `opencode.json` and private local agent configurations were never read, requested, or published.
- Raw historical patch code was not published into public engineering commits.
- M0/M1 conformance (`SEC-01`..`SEC-10`, `RT-01`..`RT-08`, `NET-01`..`NET-06`, `ARITH`, `AGG`, `DISC`) remains untouched and preserved.
