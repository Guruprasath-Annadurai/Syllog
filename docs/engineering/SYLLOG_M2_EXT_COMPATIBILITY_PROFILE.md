# Syllog M2-EXT Versioned Compatibility Profile Specification

**Status:** Draft Proposal (Pending Formal Review — `SYLLOG-FD-004`)
**Governance Reference:** [docs/governance/versioning.md](file:///Users/ag/syllog-m2-mac-qualification/docs/governance/versioning.md)

---

## 1. Profile Selection & Separation
To preserve the qualified `0.1` frozen executable profile (`docs/syllog-0.1-executable-profile.md`) without silently altering accepted or rejected behavior:

| Profile Identifier | Meaning | Default? | Behavior on `struct` / Payload `enum` / `alloc` / `io` / `async` |
|---|---|---|---|
| `syllog-0.1-core` | Frozen M0/M1/M2 scalar + unit-enum profile | Yes (when omitted in `Syllog.toml`) | **Fail-closed:** `SYL9001` / `SYL9002` rejects structs, payload enums, `alloc`, `io`, `async` (preserves all existing negative tests). |
| `syllog-0.2-ext` *(Proposed)* | Extended M2-EXT executable profile (staged admission E1–E5) | Opt-in via `[package] profile = "syllog-0.2-ext"` | Admits only ratified & independently qualified E1–E4 features (`E1` aggregates, `E2` collections, `E3` bounded I/O, `E4` async). |
| `experimental` | Frontend-only / unratified declarations | Explicit flag / `compile_package` only | Type-checked and ownership-checked only; never lowered to Wasm or interpreter execution. |
| `native-s1` | Future S1/S2 native backend features | Locked (Post-M2) | Rejected in `0.1` and `0.2-ext` Wasm targets. |

## 2. Compiler Capability Reporting, Artifacts & Lockfiles
- **Compiler reporting:** `syllog inspect capabilities --json` emits `schema_version: 1`, `supported_profiles: ["syllog-0.1-core"]` (and `"syllog-0.2-ext"` only per ratified/admitted stage).
- **Artifact metadata:** Wasm custom section / capability manifest records `profile_id` and `abi_version`. `syllog-runtime` rejects artifacts declaring an unsupported or higher profile version before instantiation (fail-closed).
- **Package & Lockfile compatibility:** `Syllog.lock` format `1` remains compatible; packages targeting `syllog-0.2-ext` cannot be consumed by `syllog-0.1-core` targets if they export E1–E4 types in public APIs (enforced by `syllog-workspace` with explicit diagnostic).
- **Diagnostic stability:** Existing `SYL*` codes retain their exact meanings within `edition = "2026"`. Patch releases (`0.1.x`) never change accepted/rejected program behavior.
