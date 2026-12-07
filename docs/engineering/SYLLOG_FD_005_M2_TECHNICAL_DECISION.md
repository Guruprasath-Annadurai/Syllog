# SYLLOG-FD-005 — Founder Technical Council: M2-EXT RFC closure

**Recorded:** 2026-12-08
**Authority:** Founder explicitly approved MCQ 01–06, all Option A.
**Status:** FOUNDER_TECHNICAL_DIRECTION_APPROVED_RFC_CORRECTION_AND_REVIEW_AUTHORIZED
**Controlling authority:** Master Architecture v1.1, SYLLOG-MR-02 v2.0, FD-002, FD-003 and FD-004 (f2331aec75bfd850c790cafbb026d428550301ad).
**Engineering baseline:** PR #11, cc65943e94beedd60f8d073999ff683f3d8c4956, tree 2a868b82ac6ddbdf6b240c2cff6b97b010dc6b78. Integrated main 786bca705e6acaf188bd179410902402e828efce.
**Scope:** Governance only. Not RFC ratification, stage implementation admission, technical qualification, merge or release authorization.

## Approved decisions

| MCQ | Choice | Binding technical direction |
|---|---|---|
| 01 | A | Opt-in syllog-0.2-ext; preserve syllog-0.1-core as default, including qualified accepted and rejected behavior. |
| 02 | A | Declaration-order aggregate fields; one uniform verified memory-based aggregate ABI initially. Defer optional small-aggregate register/multi-value optimizations. |
| 03 | A | Arena-backed BoundedVec<T> and ByteBuffer first, with bounded scoped reclamation. |
| 04 | A | Explicitly authorized virtual input/output streams first; OS filesystem and network remain denied. No ambient authority. |
| 05 | A | Explicit block_on with bounded cooperative execution and no hidden task authority. |
| 06 | A | Correct specification defects; freeze revised RFC candidates; conduct mandatory formal review and obtain explicit ratification. |

## Execution and acceptance boundaries

- FD-004 remains binding. Preserve the full M2 standard-library scope. Virtual streams are actual bounded runtime I/O with explicit host authority, not fabricated I/O or permission to silently defer a mandatory requirement. Verify sufficiency against the locked roadmap.
- Antigravity may continue E0 tooling/security corrections, exact-candidate hosted qualification, RFC 0003–0006 and companion specification correction, normative contract design, and formal review preparation/opening after the review-admission criteria are met. No E1–E4 semantic or host-ABI implementation before applicable RFC acceptance and stage dependency admission.
- Correct aggregate payload-offset/size arithmetic, exact tag mappings, calling convention, initialization versus loan state, conditional drops and malformed MIR validation. Specify bounded arena reclamation and cumulative logical/physical resource distinctions; one consistent capability ABI with runtime-authenticated instance-scoped authority; explicit async state/wake/cancellation semantics and common logical metering versus engine-specific counters.
- Preserve SYL3003 frozen-profile rejection and existing diagnostic meanings; define transitive profile and ABI admission, artifact versioning and compatibility. No automatic extension through scalar-only public APIs or manifest-requested capability grants.
- Correct residual actual-host lifecycle assertions, active compiler cancellation evidence, installed binary protocol assertions, Node pinning and all-platform qualification. No PASS from missing or skipped evidence. Preserve prior successful f9e55ca hosted baseline; run 47899967716 for cc65943 reported startup_failure at recording; investigate without assuming source failure or weakening gates.
- Follow docs/governance/rfc-process.md: Draft → Review → Accepted → Implemented (or Rejected). Minimum 14 calendar days of formal review unless documented security emergency; no waiver authorized. Record actual review opening timestamp, immutable RFC and normative companion hashes, scope and earliest eligible acceptance date. Material changes must be reviewed in accordance with the policy; do not backdate or treat elapsed time as approval. Obtain Language Steering Group decisions and required Runtime/Security approvals, then explicit founder ratification of exact reviewed versions. Disclose actual reviewer independence and unavailable owners; never fabricate approvals.
- Preserve 21 M2 gate families, all prior regressions, seven pillars, S0–S5 and SYS-01–10. M0/M1 remain closed; M2 remains open; M3 remains locked. Separate implementation, local, hosted and independent evidence. Each dependent stage requires applicable accepted RFC and independent qualification of dependencies.
- Budget zero. No GPU training, TLS bypass, advisory suppression, unsafe-code weakening, private recovery publication, direct main push, force-push, unauthorized merge or release.

## Record boundary

All six decisions are approved. This records design direction and authorizes correction and formal review, not ratification of existing drafts. The review clock has not been started by this governance record. No code or RFC content is changed by this record. The H2 2028 launch target remains readiness-dependent.
