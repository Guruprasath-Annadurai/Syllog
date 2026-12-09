# SYLLOG_KILO03_BASELINE_PROVENANCE

**Date:** 2026-12-09
**Kilo Agent:** Kilo 03
**Workspace:** /Users/ag/syllog-kilo03

## 1. Authoritative Repository

- **Remote**: https://github.com/Guruprasath-Annadurai/Syllog
- **Integrated Main**: 786bca705e6acaf188bd179410902402e828efce
- **PR #11**: https://github.com/Guruprasath-Annadurai/Syllog/pull/11 (points to baseline)

## 2. Kilo Authorized Branch

- **Branch Name**: kilo/syllog-m2-convergence-01
- **Local HEAD**: 0f2386323783e07a3b2bb49a12257e951eded612
- **Local Tree**: 099d1d8bab7353fa8f7d9d366106c1c6f3e5e7eb
- **Remote Branch**: Verified at same commit (0f2386323783e07a3b2bb49a12257e951eded612)

## 3. Baseline Commit Ancestry

```
0f23863 docs(m2-ext): record immutable RFC review manifest and open 14-day review
862c64c docs(m2-ext): freeze normative RFC 0003-0006 review candidate under FD-004 and FD-005
e7f8089 fix(m2-ext): add compiler cancellation checkpoints, instrumented VS Code host tests, and strict install check
cc65943 docs(m2-ext): refine RFC 0003-0006 and add FD-004 architecture, threat model, and stage matrices
ea01a5a test(m2): add SEC-EXT JSON test, real VS Code HOST-03/08/12-15, LSP latency, and CI clean install
f9e55ca fix(security): update serde_json to 1.0.157
a6b9585 feat(m2): add concurrent LSP cancellation, dep invalidation, VS Code host suite, RFCs, and Mac qualification
5dcd69f feat(m2): close CTO findings (executable core/scalar, module graph, AST fmt, LSP URIs, ProcessExecution)
209caee docs(m2): record PR #11 and 3-OS hosted CI run 47642900469 evidence
...
786bca7 Merge pull request #10 from Guruprasath-Annadurai/antigravity/syllog-m0-m1-closure-evidence
```

## 4. Historical Candidate Verification

| Candidate | Commit | Purpose | Verified |
|-----------|--------|---------|----------|
| M0/M1 Qualified | 337a2431275a18f20e4234aacd93ddd000ae5952 | M0/M1 formal closure | ✅ |
| M0/M1 Independent Review | 666f8f99fbd0ac5b3f22719ee2a2e14637e7e60f | IQ-02 evidence | ✅ |
| Integrated Main | 786bca705e6acaf188bd179410902402e828efce | Post-M1 integration | ✅ |
| Historical M2 | 209caee3a48fc0c4504a4a3f4ca631f0bf6f8a62 | Early M2 work | ✅ |
| M2 Mac-Qualified | 5dcd69fb74cd8a6971454185cbc9f5f09064c125 | Native Mac evidence | ✅ |
| Antigravity Tooling | a6b9585ae8b6078d62734507d5ebac51c18f4ed2 | Concurrent LSP, RFCs | ✅ |
| Security Correction | f9e55ca208352d6b9bb2b99b5c1bda3803e999ab | serde_json 1.0.157 | ✅ |
| Architecture Refinement | cc65943e94beedd60f8d073999ff683f3d8c4956 | RFC refinement | ✅ |
| RFC Frozen | 862c64c3de2e0ece80638659905e4556e41dbe8e | Review candidate | ✅ |
| Manifest Successor | 0f2386323783e07a3b2bb49a12257e951eded612 | Current baseline | ✅ |

## 5. Antigravity Branch Status

- **Branch**: antigravity/syllog-m2-developer-ecosystem-mega01
- **HEAD**: 0f2386323783e07a3b2bb49a12257e951eded612 (same as Kilo baseline)
- **Status**: No divergent work detected at baseline commit

## 6. Founder Governance Records

| Record | Commit | Document | Status |
|--------|--------|----------|--------|
| FD-004 | f2331aec75bfd850c790cafbb026d428550301ad | SYLLOG_FD_004_M2_ARCHITECTURE_DECISION.md | Retrieved from history |
| FD-005 | 9f03c9b584a2a2e52a0931be3575394360a6b379 | SYLLOG_FD_005_M2_TECHNICAL_DECISION.md | Retrieved from history |

**Note**: Both documents absent from current workspace tree. Will be restored via documentation-only commit to maintain governance traceability.

## 7. Frozen Review Candidate

- **Commit**: 862c64c3de2e0ece80638659905e4556e41dbe8e
- **Tree**: d5160167e0cbb6a47fd7ac51378708bb3b6a74d8
- **Review Opened**: 2026-12-07T19:45:00Z
- **Earliest Acceptance**: 2026-12-21T19:45:00Z
- **Status**: Review period active (14 calendar days minimum)

## 8. Workspace Integrity

- **Cargo.lock SHA-256**: f6fe84bbe70ff59e8af157e83b6816c69c9ed40e3aac9b8c8fa999e24e8fa975 (matches historical security baseline)
- **No uncommitted changes**: Clean working tree at baseline
- **No untracked files**: Only Kilo-generated reports added

## 9. Provenance Chain

```
Founder Decisions (FD-004, FD-005)
    ↓
RFC 0003-0006 Draft Refinement (cc65943)
    ↓
Compiler Cancellation & Tooling (e7f8089)
    ↓
Formal Review Freeze (862c64c)
    ↓
Review Manifest Recorded (0f23863) ← KILO BASELINE
    ↓
Kilo Convergence Work (this session)
```

All historical candidates preserved. No history rewritten. No branches deleted. Baseline authenticated.