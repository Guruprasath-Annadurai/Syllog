# Syllog M2 Founder RFC Decision Brief

**Directive:** `SYLLOG-ANTIGRAVITY-M2-UNIFIED-RECOVERY-ULTRA-01`
**Authority:** `SYLLOG-FD-003` (`SYLLOG MASTER ARCHITECTURE v1.1`, `SYLLOG-MR-02 v2.0`)
**Status:** Awaiting Founder Decision (Implementation NOT started; M3 remains LOCKED)

---

## 1. Blocked M2 Scope Requiring Architecture Authorization

While `library/core` (`syllog-core 0.1.0`) and `library/scalar` (`syllog-scalar 0.1.0`) are fully executable in both the interpreter and Wasm32, four standard-library packages remain **frontend-only**:
- `library/alloc` (requires `struct`, `Result<T, E>`, bounded linear-memory buffer)
- `library/io` (requires `struct`, `Result<T, E>`, capability-gated host I/O ABI)
- `library/async` (requires `AsyncFrame` state-machine lowering & cooperative poll)
- `library/provider` (primarily M3 scope; requires `struct`, `String`, `Result<T, E>`, proxy ABI)

Per Section 22 & Section 41, implementing these requires formal RFC approval (`RFC-A`..`RFC-D` in `docs/rfc/0003`..`0006`).

---

## 2. Founder Decision Alternatives

| Option | Description | Technical / Security / Compatibility / Milestone Implications | Advantages | Disadvantages |
|---|---|---|---|---|
| **Option 1 (Recommended): Defer `alloc`/`io`/`async` execution to M3/post-RFC & close M2 with executable `syllog-core` + `syllog-scalar`** | Keep M2 executable profile strictly at scalar + unit enums (`0.1` frozen semantics), ratify `RFC-A`..`RFC-D` as M3 entry design inputs, and clearly classify `alloc`/`io`/`async`/`provider` as frontend-only until RFCs are implemented. | Zero risk of destabilizing M0/M1 `SEC-01`..`SEC-10`, `AGG-01`..`AGG-10`, `DISC-01`..`DISC-13`, or Wasm sandbox isolation; preserves 0.1 compatibility. | Preserves clean M0/M1/M2 security boundary; avoids rushing unreviewed ABI/ownership changes; M2 developer ecosystem (LSP, dev-server, fmt, pkg, VS Code host, clean install) is complete. | `M2-G13` remains `PARTIAL` with respect to collections, bounded I/O, and async execution until M3. |
| **Option 2: Authorize `RFC-A` (`0003`) + `RFC-B` (`0004`) inside an M2-Ext phase before M3** | Approve `RFC-A` (aggregates/payload enums) and `RFC-B` (bounded linear-memory `ByteBuffer`) for implementation in M2 before opening M3, leaving `RFC-C` (`io`) and `RFC-D` (`async`) for M3. | Requires extending `syllog-ir`, `syllog-compiler`, `syllog-interpreter`, and `syllog-codegen-wasm` with linear-memory stack frames and partial-drop MIR; adds ~2-3 weeks of compiler + differential conformance work. | Delivers executable `Result<T, E>` and `ByteBuffer` within M2. | Delays M2 closure and requires full re-qualification of M0/M1 differential conformance. |
| **Option 3: Authorize all four `RFC-A`..`RFC-D` in M2** | Implement aggregates, bounded allocation, capability-gated host I/O ABI, and async state-machine lowering before M2 closure. | Expands Wasm `Sandbox` host-import surface (`SEC-01`..`SEC-10` audit required) and introduces async state-machine lowering. | Achieves 100% executable `library/*` (except `provider`). | High scope/schedule risk; blurs M2 ecosystem boundary with M3 runtime/language features. |

**Recommended Option:** **Option 1** — Ratify `RFC-A`..`RFC-D` as approved architecture specs for M3, preserve M2's frozen 0.1 executable profile (`syllog-core` + `syllog-scalar`), and close M2 on its verified developer ecosystem deliverables.
