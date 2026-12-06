# SYLLOG-FD-003 — Founder M0/M1 Closeout and Conditional M2 Admission

**Date:** 2026-12-06  
**Authority:** Founder explicit approval in project conversation  
**Controlling architecture:** v1.1  
**Controlling roadmap:** SYLLOG-MR-02 v2.0  
**Budget:** zero  
**Status:** APPROVED — integration authorized; execution and post-merge qualification pending

## 1. Founder decisions

Founder instruction: "Syllog founder closeout decision: MCQ 1: A, MCQ 2: A, MCQ 3: A. Record my decisions and prepare the authorized Antigravity execution directive."

| Decision | Selection | Binding effect |
| --- | --- | --- |
| MCQ 1 — Engineering integration | A | Approve protected integration of qualified PR #7 into main. |
| MCQ 2 — Qualification evidence | A | Permanently preserve independent qualification records and historical candidates. |
| MCQ 3 — M2 admission | A | Automatically authorize M2 after successful integration and post-merge qualification, without another founder approval. |

## 2. Exact authorization boundary

- Engineering PR #7: `337a2431275a18f20e4234aacd93ddd000ae5952`; reported tree `490134c2e9325b94a8815fe28b2c5b749d3b8195`.
- Previously verified main baseline: `1a6fe3074d6545abe367997a9ef05ed468d00512`.
- Engineering hosted CI run `47636362773`: Ubuntu, macOS and Windows success, independently checked through GitHub.
- Historical IQ-01 evidence PR #8: `72a679100548b681f11fb48e0f527de90a29ffd2`.
- IQ-02 closeout evidence PR #9: `666f8f99fbd0ac5b3f22719ee2a2e14637e7e60f`; reported tree `4ac182dc308d4fb73d70f58f04564919c0e8e5fb`.
- Independent AI reviewer reports 16/16 M1 gates, 25/25 M0 security contracts, 248 passing workspace tests, 0 failures, 2 ignored live-provider tests, and both historical IQ defects resolved. This is scoped technical evidence, not external human security certification.

## 3. Integration execution contract

Reverify immutable identities, current main, ancestry, required checks, protection, conversations, mergeability, and security advisory policy before integration. If the engineering head or baseline changes, stop and obtain exact-candidate requalification and renewed authorization as applicable. Mark PR #7 ready; use only an allowed protected merge method, binding the request to its approved head SHA. Never bypass protection or use direct main pushes. Prefer history-preserving merge if permitted; verify resulting main content tree equals approved engineering tree. A divergent integrated tree requires requalification before closure.

After integration, run the canonical pinned Rust 1.88.0 / cargo-deny 0.20.2 verification on the exact resulting main commit and obtain fresh successful Ubuntu, macOS and Windows hosted gates. Preserve two ignored provider tests as disclosed, not passes. If any required gate fails or is unavailable, halt M2 and record the blocker; do not rewrite main.

## 4. Permanent evidence and closure

Keep the original qualification and engineering commits immutable. Preserve remote historical refs and evidence PR URLs; do not delete branches. Verify ancestry and unique work in PRs #4, #5, #6 before superseding; preserve any unreconciled work. PRs #8 and #9 contain separate review evidence, not automatically superseded by engineering code integration. Archive their exact evidence, including the locked harness, through a dedicated evidence-only archival record/PR linked from the controlling milestone register. Do not merge an unqualified harness or move product source under the guise of archiving. Keep review refs reachable and verify archival readback before closing any historical PR. Use a separate closure-only PR for milestone records and evidence index; verify its diff, protected checks and resulting main. Formal closure requires evidence of the engineering integration, exact post-merge qualification and durable evidence preservation. Distinguish engineering commit identity from documentation-only successor identities.

## 5. Automatic M2 admission

Only after the integration and formal closure conditions above succeed, M2 implementation is authorized without another founder decision. Branch from verified integrated main. Follow the locked M2 scope: one shared package/dependency/compilation service for check/build/run/test/inspect/dev and LSP; DEV-01–10, dependency integrity, cross-file diagnostics, bounded invalidation, truthful lifecycle events, idempotent formatter, LSP/editor integration, secure lock/cache/vendor workflow, clean installation, practical executable standard library, learning materials and three nontrivial application fixtures. Freeze acceptance before implementation, preserve existing semantics and apply RFC/edition process for language changes. Unsupported features remain explicit. Commit and push verified checkpoints to authorized branches and draft PRs; obtain exact-candidate CI and separate independent qualification. No M3 implementation, release, immediate Rust rewrite, unauthorized model training or paid infrastructure.

## 6. Residual limitations

The review is AI-conducted; external human certification has not occurred. The direct MIR reference ABI is a scalar-copy model excluded from the 0.1 executable source profile. The inaccessible Mac candidate `15bf4dae42b4edc72c5bdaf53757b5e729161eb6` remains unverified. The separately locked challenge harness resolves some transitive dependency versions differently from the product workspace; its evidence supplements rather than replaces exact-candidate workspace qualification. The logo remains unapproved.

**Current decision:** FOUNDER_M0_M1_INTEGRATION_APPROVED_M2_CONDITIONALLY_AUTHORIZED.  
**Formal closure:** pending execution and verification. No merge performed by this record.
