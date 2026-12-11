# SYLLOG-FD-006 — Founder Architecture Council: SCIF-01

**Recorded:** 2026-12-11
**Authority:** Founder explicitly approved MCQ 01–06, all Option A.
**Status:** FOUNDER_CI_ARCHITECTURE_APPROVED_IMPLEMENTATION_AND_QUALIFICATION_AUTHORIZED
**Controlling authority:** Master Architecture v1.1, SYLLOG-MR-02 v2.0, FD-002–005. This supplements, not replaces, existing decisions.
**Engineering baseline:** draft PR #12, 08fdc21dbd61d35bb3cb1b1ed53ef582f232099a, tree d29ea5e32bb7ec89434fa4e8be94fa57701d6dc1; integrated main 786bca705e6acaf188bd179410902402e828efce. Hosted run 48617565920: three platform jobs succeeded. Native founder evidence: 285 passed, 0 failed, 2 ignored; parser checkpoint mutation A/B/C exit 0/101/0.
**Scope:** Governance only; no operational provider qualification, RFC ratification, milestone closure, integration or release authorization.

## Approved decisions

| MCQ | Choice | Binding direction |
|---|---|---|
| 01 | A | GitHub Actions primary; CircleCI secondary; AppVeyor tertiary. GitHub authoritative for repository and integration. |
| 02 | A | One canonical verification engine with three adapters; identical mandatory acceptance requirements. |
| 03 | A | Infrastructure-aware, bounded failover; classify source/security failures separately; no routine triple execution. |
| 04 | A | Hard zero additional spend; fail closed when free eligibility, quota or billing controls cannot be established. |
| 05 | A | GitHub authoritative; founder-controlled integration only; no automatic merge or release. |
| 06 | A | Independent SCIF-01 qualification before operational adoption. |

## Execution boundaries

- SCIF-01 is an M2 enabling infrastructure programme, not a new milestone or a substitute for any of the 21 M2 gate families. Preserve M0/M1 closed, M2 active, M3 locked; seven pillars, S0–S5, SYS-01–10, FD-004/005 and formal RFC review rules remain binding.
- Preserve exact recovery candidate and existing draft PRs. Implement on a separate scoped branch based on the authenticated engineering candidate. No direct main writes, force pushes, automatic integration, release, or unrelated compiler/RFC changes.
- Retain scripts/ci.sh and installation/editor gates as canonical; all providers must prove the same source/tree, pinned Rust 1.88.0, cargo-deny 0.20.2, Node 24.24.0 and platform/architecture identities. Actual VS Code host qualification remains distinct from unit tests.
- A proposed configurable 10-minute queue threshold may initiate controlled failover only with authenticated infrastructure evidence, per-platform deduplication, quota admission, cancellation and bounded retries. Never bypass source, dependency-policy or security failures. Unknown failure is non-passing. Conflicting results hold acceptance.
- The controller must be usable outside GitHub Actions; initially use founder-operated dispatch if reliable automatic control and atomic coordination cannot be established at zero cost. No claim of continuous availability or automatic failover without live evidence.
- Free account enrollment, provider billing controls, runner availability, architecture (especially AppVeyor macOS ARM64), job limits and data-handling permissions must be verified before dispatch. Unknown or exhausted capacity is BLOCKED, not PASS. AppVeyor may cover only qualified OS/architecture tuples. No new paid services or unapproved purchases.
- Untrusted PRs run without privileged credentials or self-hosted access. Least privilege, scoped identities, isolated caches, exact commit checkout, evidence hashes, independent provider readback and no secrets in logs. No secondary provider may grant merge authority.
- Prove controlled fallback and negative controls, including infrastructure outage, quota exhaustion, source failure, stale SHA, duplicate dispatch, conflicting results and restoration; distinguish simulated policy tests from actual hosted qualification. Require independent review of exact candidate and scope before enabling operational reliance.
- Keep historical dependency warnings and stale Kilo records visible for separate reconciliation. No waiver of actual host, RFC owner approvals, mandatory review clock or M2 independent acceptance.

## Record boundary

All six choices approved. Account onboarding and live failover remain unverified. This record establishes direction only; it does not claim a three-provider operational system or authorize milestone closure. H2 2028 launch remains readiness-dependent.
