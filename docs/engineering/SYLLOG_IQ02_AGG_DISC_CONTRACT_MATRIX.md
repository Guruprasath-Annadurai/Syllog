# Syllog IQ-02 Authoritative `AGG` & `DISC` Contract Matrix

**Reviewed Candidate Commit:** `337a2431275a18f20e4234aacd93ddd000ae5952`  
**Reviewed Candidate Tree:** `490134c2e9325b94a8815fe28b2c5b749d3b8195`  
**Date:** 2026-12-06

---

## 1. Original `AGG-01`–`AGG-10` Contracts (Reconciled Against Renumbered Impl Tests)

| Authoritative ID | Normative Contract | Impl Test Mapping | IQ-02 Independent Fixture | Result |
| --- | --- | --- | --- | --- |
| `AGG-01` | Same discriminant, different payloads: Interp `false`, Wasm reject | Renumbered `AGG-02` (`differential_conformance.rs`) | `iq02_challenge` `agg01` | `PASS` |
| `AGG-02` | Same discriminant, identical payloads: Wasm explicit reject | Not covered separately in impl | `iq02_challenge` `agg02` (`UnsupportedOperation`) | `PASS` |
| `AGG-03` | Different discriminants with payloads: Wasm explicit reject | Not covered separately in impl | `iq02_challenge` `agg03` (`UnsupportedOperation`) | `PASS` |
| `AGG-04` | Payload-free enum equality (identical discriminants) -> `true` in both | `AGG-07`–`AGG-08` | `iq02_challenge` `agg04` (`1`) | `PASS` |
| `AGG-05` | Payload-free enum equality (different discriminants) -> `false` in both | `diff_unit_and_enum_equality_and_unit_return` | `iq02_challenge` `agg05` (`0`) | `PASS` |
| `AGG-06` | Nested aggregate payloads explicitly rejected | `AGG-04` | `iq02_challenge` `agg06` + `differential_conformance.rs` `agg_04` | `PASS` |
| `AGG-07` | Payload-bearing aggregates through calls/returns/assigns rejected | Assign only (`AGG-01`) | `iq02_challenge` `agg07` (`Call`+`Return`) | `PASS` |
| `AGG-08` | Source-level payload-bearing enum & struct rejected (`SYL3003`) | `AGG-10` (enum only) | `iq02_challenge` `bad_struct` (`SYL3003`) | `PASS` |
| `AGG-09` | Supported interpreter aggregate functionality unchanged | `AGG-02` | `iq02_challenge` `agg01`–`agg03`, `agg07` | `PASS` |
| `AGG-10` | No successful Wasm artifact silently loses aggregate payload info | `AGG-01`–`AGG-04` | `iq02_challenge` + `differential_conformance.rs` | `PASS` |

## 2. Original `DISC-01`–`DISC-13` Contracts

| ID | Normative Contract | Evidence (`verification.rs` / `differential_conformance.rs` / `iq02_challenge`) | Result |
| --- | --- | --- | --- |
| `DISC-01` | Reject `I64` discriminant | `verification.rs` `DISC-01` + `iq02_challenge` (`TypeMismatch`) | `PASS` |
| `DISC-02` | Reject `U64` discriminant | `verification.rs` `DISC-02` + `iq02_challenge` (`TypeMismatch`) | `PASS` |
| `DISC-03` | Reject `Unit` discriminant | `verification.rs` `DISC-03` + `iq02_challenge` (`TypeMismatch`) | `PASS` |
| `DISC-04` | Reject `String` discriminant | `verification.rs` `DISC-04` + `iq02_challenge` (`TypeMismatch`) | `PASS` |
| `DISC-05` | Reject `Reference` discriminant | `verification.rs` `DISC-05` (`TypeMismatch`) | `PASS` |
| `DISC-06` | `Bool(false)` produces `0` | `differential_conformance.rs` `DISC-11` (`U64(0)`) | `PASS` |
| `DISC-07` | `Bool(true)` produces `1` | `differential_conformance.rs` `DISC-11` (`U64(1)`) | `PASS` |
| `DISC-08` | Valid payload-free aggregate discriminant | `differential_conformance.rs` `DISC-12` (`U64(3)`) | `PASS` |
| `DISC-09` | Reject undefined, moved, or corrupted locals | `iq02_challenge` `disc09_undef` (`UseBeforeDefinition`), `disc09_moved` (`UseAfterMove`), `disc09_oob` (`InvalidLocal`) + `verification.rs` | `PASS` |
| `DISC-10` | Reject incorrect result types | `iq02_challenge` `disc10` (`TypeMismatch`) + `verification.rs` `DISC-06`–`DISC-07` | `PASS` |
| `DISC-11` | Interpreter rejects invalid MIR (`InvalidMir`) | `differential_conformance.rs` `DISC-08`–`DISC-10` + `iq02_challenge` | `PASS` |
| `DISC-12` | Wasm codegen rejects invalid MIR (`InvalidMir`) | `differential_conformance.rs` `DISC-08`–`DISC-10` + `iq02_challenge` | `PASS` |
| `DISC-13` | Preserve Boolean and enum `match` (`SwitchInt`) behavior | `differential_conformance.rs` `DISC-13` (`I64(77)`) | `PASS` |
