# SYLLOG-FD-004 — Founder Architecture Council: M2 executable foundations

**Decision recorded:** 2026-12-08
**Authority:** Founder, explicit approval of MCQ 01–06, all Option A.
**Status:** FOUNDER_ARCHITECTURE_DIRECTION_APPROVED_RFC_REFINEMENT_AUTHORIZED
**Controlling documents:** SYLLOG Master Architecture v1.1; SYLLOG-MR-02 v2.0; FD-002 and FD-003 remain in force.
**Engineering baseline:** PR #11, a6b9585ae8b6078d62734507d5ebac51c18f4ed2; integrated main 786bca705e6acaf188bd179410902402e828efce.
**Record scope:** Governance only; not an RFC ratification, code qualification, merge or release authorization.

## Decisions

| MCQ | Choice | Binding direction |
|---|---|---|
| 01 | A | Preserve mandatory M2 executable standard-library scope, including practical collections, mathematics, data, bounded I/O, testing and supported async. Deliver through staged RFC work; no scalar-only closure or silent deferral. |
| 02 | A | Prepare fixed-layout structs, tagged unions and Result/Option with strict ownership and initialization verification. |
| 03 | A | Prepare bounded typed collections with explicit capacity, memory accounting and safe lifetimes. |
| 04 | A | Prepare default-deny host I/O with explicit runtime-issued capabilities, bounded streams and cumulative quotas. |
| 05 | A | Prepare deterministic bounded cooperative state machines with cancellation and cleanup. |
| 06 | A | Refine and formally review RFCs before implementation; independently qualify every stage before dependent progression. |

## Admission and execution

- M2-EXT-01 is an internal M2 work programme, not a new formal milestone or change to the locked roadmap. M0 and M1 remain formally closed; M2 remains open; M3 and dependent implementation remain locked.
- Antigravity may remediate the existing security blocker, correct remaining M2 tooling and qualification gaps, recover evidence, refine RFC 0003–0006 and prepare stage acceptance contracts now. Preserve the current 0.1 frozen executable profile and qualified behavior. The draft RFCs are not ratified by this decision. Follow the repository RFC review process, including normal review period and explicit approval of exact revised RFCs before semantic or host-ABI implementation. No emergency waiver granted.
- Stage E1: aggregate/payload representation and projected ownership (0003). E2: bounded collections (0004), after E1 qualification. E3: bounded I/O (0005), after E1/E2 qualification. E4: bounded async (0006), after E1 and any additional validated dependencies; sequencing may be refined without bypassing dependency gates. E5: executable library integration, all M2 regressions, exact three-platform CI and separate independent qualification.
- Preserve historical Mac work; reconcile projected MIR initialization proposal and patches without publishing private backups or blindly integrating them. Separate technical and environmental qualification; no claimed access to inaccessible devices.
- Fix current serde_json advisory using verified upstream patched release compatible with pinned Rust 1.88.0; no TLS bypass or advisory suppression. Verify actual advisory IDs and patched constraints from authoritative sources. Complete installation and real host evidence; no mock-only certification. No technical PASS while required gates remain open.
- Each stage requires frozen contracts, deterministic conformance and negative tests, resource/capability controls, interpreter/Wasm parity, compatibility, exact provenance, canonical CI and separate reviewer evidence. Changes affecting frozen semantics require versioned opt-in profile and compatibility qualification; no silent patch-level behavior changes.
- Maintain all seven pillars, SYS-01–10 and S0–S5 Rust independence strategy. No expenditure, GPU training, unsafe-code weakening, direct main push, force-push, merge, release or M3 implementation. Formal M2 integration requires subsequent founder authorization after independent qualification.

## Founder authorization boundary

All six A selections are explicitly approved. This record authorizes the architecture direction and design/refinement programme plus already authorized M2 remediation, not unconditional implementation of draft RFCs. Record exact revised RFC hashes, review evidence and explicit subsequent ratification before implementation. Preserve all 21 M2 gate families and distinguish implementation, local tests, hosted CI and independent qualification. The H2 2028 target remains readiness-dependent.
