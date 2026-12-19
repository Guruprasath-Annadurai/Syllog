# SYLLOG-FD-007 — Founder Architecture Council: SCIF-01 Provider Substitution

**Recorded:** 2026-12-19
**Authority:** Founder explicitly approved MCQ 01 A; MCQ 02 A; MCQ 03 A; MCQ 04 A; MCQ 05 A, and directed preservation of all remaining engineering and execution holds.
**Disposition:** FOUNDER_PROVIDER_SUBSTITUTION_APPROVED_QUALIFICATION_PENDING
**Controlling decisions:** FD-006 at `4e576ee664908eee2e423103229cec60334e5948`; FD-008 at `763024f0ed3f939107b5f41fd87907f4b6ca3eef`. This record supersedes only FD-006's provider selection and preserves its other controls. FD-008 remains locked; its historical statement that FD-007 was pending is superseded by this decision, without rewriting that historical record.
**Scope:** Governance only. No operational provider admission, remote dispatch, RFC acceptance, milestone closure, engineering integration, merge or release.

## 1. Approved decisions

| MCQ | Choice | Binding direction |
| --- | --- | --- |
| 01 | A | Approve GitHub Actions, Harness CI and Codemagic as the target SCIF-01 configuration, subject to provider-specific qualification. Harness replaces CircleCI as secondary; Codemagic replaces AppVeyor as tertiary. |
| 02 | A | GitHub Actions remains primary; GitHub remains authoritative for repository integration. Preserve required native branch-protection checks and their authorized source. |
| 03 | A | Enforce verified free-plan admission, quota and billing controls. Unknown or exhausted allowance or uncertain billing blocks execution. Budget remains INR 0 additional spend. |
| 04 | A | Permit qualified read-only integration within documented and authorized interfaces. Remote dispatch requires separate explicit authority and admission; no automatic remote builds, cancellation or modification of remote workloads. |
| 05 | A | Preserve every M2, RFC and independent qualification gate. FD-007 does not unlock M3. |

## 2. Implementation and operational boundaries

- Preserve the single canonical verification engine, identical mandatory gate requirements, exact candidate identity, pinned toolchains, per-platform evidence and distinction between source, security, infrastructure and unknown failures.
- Apply the FD-006 infrastructure-aware bounded failover policy, deduplication, reservations, cancellation and bounded retries. Provider order is not proof of availability or platform coverage. Use only independently qualified OS/architecture tuples; unknown states fail closed.
- No remote dispatch or operational failover authorization is granted by this decision. No paid infrastructure, premium runners, billing activation, quota evasion or unapproved purchases. Verify current account-level free eligibility, billing controls, runner availability and quota units before any later dispatch decision.
- Read-only candidate integration must use actual documented interfaces, least privilege and authorized credentials. Do not misrepresent dry-run fixtures or local contract tests as live provider evidence. Do not expose credentials in source, prompts, receipts or reports. No privileged untrusted PR execution.
- Secondary/tertiary evidence does not substitute for mandatory GitHub-native checks or grant merge authority. Preserve branch protection and founder-controlled integration.
- Preserve the existing M2 engineering candidate, local checkpoints, raw evidence and open draft PRs. No automatic push, merge, release, force push or milestone closure.

## 3. Qualification state at ratification

Kilo reports local SCIF-01 progress (310 Rust tests, 23 SCIF Python tests, 21 provider contract tests, 15 HOST gates and 12 mandatory SCIF gates). These are author-reported results; suites may overlap. The reported local candidate `f9bf8b17e4c6d63752b28a7258887b0b59f61f15` and tree `c8f68f6690a47a38fb4f720c8c11ddb5540dc937` are not independently authenticated by this record. Live provider qualification, billing admission, exact-candidate hosted verification, independent acceptance, full M2 acceptance reconciliation and remaining standard-library work are not waived. Historical provider pilot evidence does not automatically transfer to a successor.

## 4. Preserved authority and holds

- M0/M1 closed under existing governance; M2 ACTIVE; M3 LOCKED; public release NOT_AUTHORIZED.
- All 21 M2 gate families remain mandatory. RFC 0003–0006 formal review, required approvals and founder ratification remain binding; E1–E5 implementation remains unadmitted until the applicable requirements are met. Elapsed time alone is not approval.
- FD-008 remains LOCKED: seven pillars, SIC, SUIRF v1.0 evaluation contract (not a proven ASI construction formula), INT-01–12 and independent scientific/security assurance preserved. No future intelligence research implementation authorized by FD-007.
- Master Architecture v1.1 and Master Roadmap v2.0 remain controlling pending formal successor reconciliation. H2 2028 launch target remains readiness-dependent.
- Independent SCIF-01 qualification before operational reliance remains mandatory. Founder approval of a target configuration is not operational qualification.

## 5. Record boundary

All five choices approved. FD-007 is ratified for strategic provider selection and the specified qualified read-only scope. No engineering or execution hold is lifted except replacement of the previously approved target provider names and removal of the pending founder-selection decision. All other FD-006 controls and FD-008 restrictions remain in force.
