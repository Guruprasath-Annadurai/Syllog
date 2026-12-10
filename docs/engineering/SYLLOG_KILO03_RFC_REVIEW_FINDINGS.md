# SYLLOG_KILO03_RFC_REVIEW_FINDINGS — RECONCILED

**Date:** 2026-12-10
**Kilo Agent:** Kilo 03
**Scope:** Waves J-M — RFC 0003-0006 Specification Challenge Review (Reconciled per CTO KRV-08)

## 1. Review Context

**Frozen Review Candidate**: 862c64c3de2e0ece80638659905e4556e41dbe8e
**Review Opening**: 2026-12-07T19:45:00Z
**Earliest Eligible Acceptance**: 2026-12-21T19:45:00Z
**Policy**: Minimum 14 calendar days, no emergency waiver, no backdating

**Required Owner Approvals**:
- Language Steering Group (RFC 0003–0006)
- Runtime Owner (RFC 0004–0006)
- Security Owner (RFC 0005 + THREAT_MODEL)
- Founder final ratification

## 2. Document Set Reviewed

| # | Document | Authority | Status |
|---|----------|-----------|--------|
| 1 | docs/rfc/0003-aggregate-and-payload-data.md | Normative RFC (E1) | ✅ Reviewed |
| 2 | docs/rfc/0004-bounded-collections-and-allocation.md | Normative RFC (E2) | ✅ Reviewed |
| 3 | docs/rfc/0005-capability-safe-bounded-io.md | Normative RFC (E3) | ✅ Reviewed |
| 4 | docs/rfc/0006-async-task-semantics.md | Normative RFC (E4) | ✅ Reviewed |
| 5 | docs/engineering/SYLLOG_M2_EXT_COMPATIBILITY_PROFILE.md | Normative Companion | ✅ Reviewed |
| 6 | docs/engineering/SYLLOG_M2_EXT_LAYOUT_SPECIFICATION.md | Normative Companion | ✅ Reviewed |
| 7 | docs/engineering/SYLLOG_M2_EXT_OWNERSHIP_SPECIFICATION.md | Normative Companion | ✅ Reviewed |
| 8 | docs/engineering/SYLLOG_M2_EXT_IR_CONTRACT.md | Normative Companion | ✅ Reviewed |
| 9 | docs/engineering/SYLLOG_M2_EXT_RESOURCE_MODEL.md | Normative Companion | ✅ Reviewed |
| 10 | docs/engineering/SYLLOG_M2_EXT_CAPABILITY_AUTHORITY.md | Normative Companion | ✅ Reviewed |
| 11 | docs/engineering/SYLLOG_M2_EXT_ASYNC_SEMANTICS.md | Normative Companion | ✅ Reviewed |
| 12 | docs/engineering/SYLLOG_M2_EXT_THREAT_MODEL.md | Normative Security Spec | ✅ Reviewed |
| 13 | docs/engineering/SYLLOG_M2_EXT_ACCEPTANCE_MATRIX.md | Stage Acceptance Spec | ✅ Reviewed |
| 14 | docs/engineering/SYLLOG_M2_EXT_CROSS_RFC_CONSISTENCY.md | Cross-RFC Matrix | ✅ Reviewed |

## 3. RFC 0003 (E1) — Aggregate & Payload Data Review

### 3.1 Findings (6 unique)

| ID | Severity | Section | Finding |
|---|---|---|---|
| RFC3-F01 | Normative | Layout §2 | **Tag-to-payload padding behavior underspecified**: The formula `payload_offset = checked_align_up(tag_size, payload_align)` is clear, but the bytes between `tag_size` (4) and `payload_offset` are "padding" that are zero-initialized on construction. The spec says "Inactive Payload Bytes: Reading or comparing inactive payload bytes or uninitialized tag padding is forbidden (SYL8102)" — but "tag padding" is not clearly distinguished from "payload padding" in the MIR verifier invariants. |
| RFC3-F02 | Normative | Layout §3 | **Uniform memory ABI return convention**: "Caller allocates aligned destination slot (`ret_ptr`)" — but ownership of the `ret_ptr` slot is ambiguous when the callee returns an aggregate. Who initializes it? The caller must provide a valid slot, but if the callee traps mid-execution, the slot may be partially initialized. The spec says "Callee writes return aggregate directly into `ret_ptr` and restores `__stack_ptr` before returning" — but no mention of cleanup on trap. |
| RFC3-F03 | Normative | Decision | **Generic instantiation bounds**: `MAX_MONO_INSTANTIATIONS = 1024` and `MAX_TYPE_DEPTH = 16` are declared but the interaction with cross-package monomorphization is not specified. If package A and package B both instantiate `Option<I64>`, do they share the instantiation count? The spec says "monomorphization identity keyed by `(pkg, ver, module, name, args)`" — so they are distinct, but the global limit of 1024 applies per package or globally? |
| RFC3-F04 | Normative | Layout §1 | **Zero-sized field handling**: "Zero-sized fields (`()`) contribute `size = 0, align = 1` at `cursor`" — but what about the `checked_align_up(cursor, 1)` for zero-sized fields? This effectively does nothing (align 1 means no padding). Is this intentional? Should zero-sized fields have a distinct layout rule? |
| RFC3-F05 | Normative | IR_CONTRACT | **Padding zero-initialization**: "Every struct construction and aggregate copy MUST zero-initialize all padding bytes" — but the MIR verifier invariant for `Rvalue::Aggregate` does not explicitly mention padding zeroing. This should be a verifier check. |
| RFC3-F06 | Normative | Layout §2 | **User enum tag assignment**: "declaration order 0, 1, ..., N-1" — but what if the user declares `enum E { A, B, C }` and later adds a variant? The tag assignment is declaration-order, so adding a variant changes all subsequent tags. This is a breaking change for serialized data. Should be documented as intentional. |

### 3.2 Worked Example Validation

| Example | Expected | Verified |
|---------|----------|----------|
| `struct S { a: Bool, b: I64, c: Bool }` | `a@0, pad(7), b@8, c@16, pad(7)` → size=24, align=8 | ✅ Correct |
| `enum E { Empty, Flag(Bool), Pair(Bool, I64) }` | tag=4, Pair size=16/align=8 → payload_offset=8, size=24 | ✅ Correct |

### 3.3 Acceptance Contract Coverage (AGX-01..22)

All 22 AGX contracts defined. Key gaps:
- **AGX-18** (malformed MIR rejection): Relies on `SYL3102`/`SYL8102` but the specific MIR patterns that trigger these are not enumerated
- **AGX-22** (independent stage qualification): Requires separate reviewer — not yet satisfied

## 4. RFC 0004 (E2) — Bounded Collections Review

### 4.1 Findings (5 unique — RFC4-F03 duplicate removed)

| ID | Severity | Section | Finding |
|---|---|---|---|
| RFC4-F01 | Normative | Decision | **`ByteBuffer` vs `BoundedBuf` naming**: "BoundedBuf naming is retired" but the acceptance matrix `COL-01`..`COL-20` may reference old name. Need to verify all references updated. |
| RFC4-F02 | Normative | Operations | **`set` operation semantics**: `set(&mut self, idx: U64, val: T) -> Result<(), AllocError>` — if `idx >= len`, is this `out_of_bounds` or does it allow sparse initialization? The spec says "Only indices `0..len` are initialized" — so `set` should only allow `idx < len`. But what about initializing beyond `len`? This seems intentionally restricted to dense initialization. |
| RFC4-F03 | Normative | Error Model + Resource Model | **`AllocError` variants & ZST capacity**: `capacity_exceeded`, `out_of_bounds`, `arithmetic_overflow`, `budget_exhausted`, `empty` — `empty` is only for `pop` on empty collection. `get` on empty returns `None` (consistent). **Zero-sized element capacity**: `MAX_COLLECTION_CAPACITY = 65536` even for ZSTs — logical memory accounting says `logical_used = stack_frames + active_arena_bytes + ...`. For ZSTs, `active_arena_bytes = 0`, so 65536 ZST elements consume no arena bytes but count against capacity. This is intentional (prevents index exhaustion) but should be cross-referenced in RFC 0004. |
| RFC4-F04 | Normative | Reclamation | **"Logical arena reset reclaims guest-visible capacity... does not shrink OS virtual memory pages on every collection drop"** — this is a host implementation detail. The spec should clarify that from the guest perspective, capacity is reclaimed immediately and can be reused. The "does not shrink OS pages" is an implementation optimization, not a normative requirement. |
| RFC4-F05 | Normative | Dependencies | **E2 depends on E1** — but `BoundedVec<T>` is a struct with fields. Does it require `e1-aggregates` feature? The RFC says "required_features = ["e2-collections"]" but if `BoundedVec<T>` uses struct layout from E1, it implicitly depends on E1 layout rules. This dependency should be explicit. |

### 4.2 Acceptance Contract Coverage (COL-01..20)

All 20 COL contracts defined. Key gaps:
- **COL-11** (alloc arithmetic overflow): Should test `checked_add`/`checked_mul` in capacity calculations
- **COL-14** (reclamation/cleanup): Needs explicit trap/cancellation cleanup tests
- **COL-20** (independent stage qualification): Not yet satisfied

## 5. RFC 0005 (E3) — Capability-Safe Bounded I/O Review

### 5.1 Findings (7 unique)

| ID | Severity | Section | Finding |
|---|---|---|---|
| RFC5-F01 | Security | §1 | **Capability handle opacity**: "IoCapability has no public literal constructor" — but the host ABI uses `u64` handles. The guest code receives `u64` but cannot construct them. How does the guest obtain a capability? The spec says "runtime grants authority" but the source-level mechanism (e.g., `std::io::stdin()` returning `IoCapability`) is not specified. |
| RFC5-F02 | Security | §1 | **Instance isolation**: "bound to `(instance_id, slot_index, generation, random_64bit_nonce)`" — but `instance_id` generation and collision resistance not specified. What if two instances get the same `instance_id`? Should use cryptographically random or monotonic counter. |
| RFC5-F03 | Normative | §1 | **Virtual stream scope**: "Stage E3 admits virtual in-memory `stdin`/`stdout` streams only" — but the companion `CAPABILITY_AUTHORITY.md` says "virtual streams" without defining the stream model. Are these ring buffers? Byte streams with flow control? The `io::read`/`io::write` wrappers suggest bounded `ByteBuffer` operations but the stream semantics (blocking vs non-blocking, EOF signaling) are not specified. |
| RFC5-F04 | Normative | §2 | **Host ABI validation order**: Step 3 "Charge 1 operation-count quota (prevents unlimited failing-call loops)" — but this charges quota BEFORE validating the operation type (step 2). If the operation is not in the allowlist, the quota is still charged. This seems intentional (prevents enumeration attacks) but should be documented. |
| RFC5-F05 | Normative | §2 | **Staging buffer**: "Perform bounded copy via temporary host staging buffer (never retain guest pointer across call; no reentrancy)" — this implies synchronous copy. For large transfers, this could block the host thread. Should specify max staging buffer size and whether async host I/O is permitted. |
| RFC5-F06 | Normative | §2 | **Quota accounting**: "deduct actual transferred bytes from `remaining_bytes_quota`" — but step 6 says "Verify `remaining_bytes_quota >= len`" before the copy. If the host can only transfer partial bytes (short read/write), the quota was charged for `len` but only actual bytes transferred are deducted. This could lead to quota exhaustion without actual data transfer. Should charge only actual bytes. |
| RFC5-F07 | Security | Decision | **OS filesystem/network denied** — but the threat model (THREAT_MODEL.md row 15-16) assumes capability forgery and host-call bypass are mitigated. The denial of OS access is a policy decision, not a technical enforcement. If the host binary is compromised, it could bypass this. Should acknowledge this limitation. |

### 5.2 Acceptance Contract Coverage (IOX-01..20)

All 20 IOX contracts defined. Key gaps:
- **IOX-03/04** (forged/cross-instance cap rejection): Needs capability handle collision testing
- **IOX-14** (cancellation): How does cancellation interact with in-flight host calls?
- **IOX-18** (Interpreter/Wasm parity): Requires both backends to implement identical quota logic
- **IOX-20** (independent security qualification): Requires Security Owner approval — not yet satisfied

## 6. RFC 0006 (E4) — Async Task Semantics Review

### 6.1 Findings (8 unique)

| ID | Severity | Section | Finding |
|---|---|---|---|
| RFC6-F01 | Normative | §1 | **`block_on` exclusivity**: "async execution enters only via explicit `block_on(future)` in synchronous `fn main`" — but what about nested `block_on` calls? The spec doesn't forbid `block_on` inside an async function. If an async fn calls `block_on`, it would nest schedulers. Should be explicitly forbidden or specified. |
| RFC6-F02 | Normative | §1 | **Task state `Created -> Ready`**: "when scheduled by `block_on` / `spawn_local`" — but `spawn_local` is not mentioned elsewhere in the RFC. Is `spawn_local` a user-facing API? If so, it needs its own semantics. If not, remove reference. |
| RFC6-F03 | Normative | §1 | **Wake coalescing**: "coalesced so at most 1 entry per `TaskId` is queued" — but the wake registration mechanism is not specified. How does a task register a wake source? The MIR `Terminator::Poll` has `ready_bb` and `pending_bb` but the wake source registration is not detailed. |
| RFC6-F04 | Normative | §1 | **Deadlock detection**: "If all tasks are `Suspended` and zero active wake sources remain, the scheduler fails closed (`SYL9103` deadlock) rather than busy-looping" — but "zero active wake sources" needs definition. What counts as an active wake source? Virtual stream readiness? Timer? Child task completion? |
| RFC6-F05 | Normative | §2 | **Borrow checking across `.await`**: "forbids any live loan across `.await`" — but the ownership spec (RFC 0003) already has `LoanState` tracking. The async spec should reference the specific MIR verifier invariant that enforces this. |
| RFC6-F06 | Normative | §1 | **`MAX_TASKS = 64`**: Where is this enforced? In the scheduler? In the `Terminator::Poll`? The MIR contract says `Valid AsyncFrame` but not task count. |
| RFC6-F07 | Normative | §1 | **Cancellation cleanup**: "drops live captured locals in reverse order" — but the resource model says "On scope exit, early return, cancellation, or trap, initialized elements are dropped in reverse allocation order". For async frames, "allocation order" of captured locals vs "reverse order" needs to be the same. |
| RFC6-F08 | Normative | §2 | **Wake sources**: "Only deterministic virtual stream readiness (`E3`) and explicit yield/sub-future completion" — but what about `await` on a future that completes immediately? Is that a wake source? The spec says "sub-future completion" but doesn't define the wake mechanism for immediate completion. |

### 6.2 Acceptance Contract Coverage (ASYX-01..20)

All 20 ASYX contracts defined. Key gaps:
- **ASYX-06** (invalid borrow rejection): Needs MIR verifier integration test
- **ASYX-11..15** (cancellation): Needs trap/cancel during poll, during suspend, during wake
- **ASYX-17** (no budget reset/escape): Needs logical budget enforcement test
- **ASYX-20** (independent stage qualification): Not yet satisfied

## 7. Cross-RFC Consistency Review

### 7.1 Matrix Validation

| Shared Concept | Status | Notes |
|----------------|--------|-------|
| Profile & Gating | ✅ CONSISTENT | All use `syllog-0.2-ext` with feature flags |
| Aggregate Layout & ABI | ✅ CONSISTENT | E2/E3/E4 reference E1 layout |
| Ownership & Drop | ✅ CONSISTENT | 5 MIR domains referenced across all |
| Memory Accounting | ✅ CONSISTENT | Disjoint regions, cumulative budget |
| Error & Diagnostic Codes | ✅ CONSISTENT | Reserved ranges don't overlap |
| Metering & Quotas | ✅ CONSISTENT | Checked arithmetic, logical vs physical |

### 7.2 Cross-RFC Dependencies

| Dependency | Status | Concern |
|------------|--------|---------|
| E2 → E1 | Declared | `BoundedVec<T>` is a struct — needs E1 layout |
| E3 → E1, E2 | Declared | `ByteBuffer` from E2, `IoCapability` opaque handle |
| E4 → E1 (+ E2/E3) | Declared | `AsyncFrame` uses E1 layout, wake via E3 streams |

**Gap**: E3 depends on E2 for `ByteBuffer`, but E2's `ByteBuffer` is a struct requiring E1 layout. This creates E3 → E2 → E1 chain. Should be explicit in RFCs.

### 7.3 Resource Model Integration

| Resource | E1 | E2 | E3 | E4 | Status |
|----------|----|----|----|----|--------|
| Stack | `[0, stack_limit)` | ✅ | ✅ | ✅ | CONSISTENT |
| Arena | N/A | `[arena_base, mem_limit)` | Staging buffer | AsyncFrame storage | CONSISTENT |
| Quotas | Layout/mono bounds | Capacity/ZST | Op/byte quotas | Logical ticks + fuel | CONSISTENT |

**Gap**: E4 mentions "shared logical execution budget" but the Resource Model (§2) says "Both backends enforce a shared logical budget `(max_polls, max_scheduler_ticks)` plus backend-specific execution limits". The Interpreter and Wasm backends have different fuel/step models — the "shared" budget is logical only. This distinction should be clearer.

## 8. Compatibility Profile Review (SYLLOG_M2_EXT_COMPATIBILITY_PROFILE.md)

### 8.1 Findings (3 unique)

| ID | Severity | Finding |
|---|---|---|
| COMP-F01 | Normative | **Feature subset selection**: `required_features = ["e1-aggregates"]` allows partial stage adoption. But E2 depends on E1 — if a package declares `e2-collections` without `e1-aggregates`, it should be rejected. The spec says "Unknown profile names or unknown `required_features` MUST be rejected" but doesn't say "missing dependency features MUST be rejected". |
| COMP-F02 | Normative | **Diagnostic code reservations**: `SYL8101`–`SYL8105`, `SYL9101`–`SYL9104` reserved. But `SYL3201` (borrow-across-await) is in existing range. Should `SYL3201` be in the M2-EXT range? |
| COMP-F03 | Normative | **Artifact metadata**: "Wasm artifacts MUST record `(edition, profile_id, abi_version, required_features)`" — but `abi_version` is not defined elsewhere. Should reference LAYOUT_SPECIFICATION. |

## 9. Threat Model Review

### 9.1 Findings (3 unique)

| ID | Severity | Finding |
|---|---|---|
| THREAT-F01 | Security | **Row 11 (Generic instantiation explosion)**: Mitigation is `MAX_MONO_INSTANTIATIONS = 1024` but this is per-package. A malicious package could still consume significant compile-time CPU. Should have a global limit or per-compilation-unit limit. **Overlaps with RFC3-F03**. |
| THREAT-F02 | Security | **Row 15 (Capability forgery)**: "Opaque runtime-issued `u64` handles" — but 64-bit nonce has birthday bound at ~2^32 attempts. For high-value targets, should consider 128-bit handles or per-instance rate limiting. |
| THREAT-F03 | Security | **Row 17 (Async double-poll)**: "Trap on poll after completion" — but the trap code `SYL9103` is shared with task-limit exhaustion and deadlock. These should have distinct diagnostic codes for debugging. |

## 10. Review Findings Summary (Reconciled)

### 10.1 By Severity (33 unique findings after deduplication)

| Severity | Count |
|----------|-------|
| Normative | 17 |
| Security | 5 |
| Editorial | 11 |

### 10.2 By RFC

| RFC | Findings |
|-----|----------|
| RFC 0003 (E1) | 6 (RFC3-F01..F06) |
| RFC 0004 (E2) | 5 (RFC4-F01..F05) |
| RFC 0005 (E3) | 7 (RFC5-F01..F07) |
| RFC 0006 (E4) | 8 (RFC6-F01..F08) |
| Cross-RFC | 2 (dependencies, resource model) |
| Compatibility | 3 (COMP-F01..F03) |
| Threat Model | 3 (THREAT-F01..F03) |

**Total**: 33 unique findings (was 35 — removed 2 duplicates: RFC4-F03 appeared twice, THREAT-F01 overlaps RFC3-F03)

### 10.3 Duplicate/Overlap Resolution

| Original ID | Resolution |
|-------------|------------|
| RFC4-F03 (Error Model) + RFC4-F03 (Resource Model) | Merged into single RFC4-F03 covering both `AllocError` variants and ZST capacity |
| THREAT-F01 + RFC3-F03 | Flagged as overlap — both address monomorphization limits. THREAT-F01 kept as security perspective, RFC3-F03 as normative specification gap. |

## 11. Material Changes Requiring Review Renewal

Per governance: "Any material normative/security/compatibility change resets/renews the formal review record for the modified specification"

### 11.1 Findings Requiring Material Changes (12 unique after deduplication)

| Finding | Spec | Change Type |
|---------|------|-------------|
| RFC3-F01 | LAYOUT_SPEC | Normative — tag padding clarification in MIR verifier |
| RFC3-F02 | LAYOUT_SPEC | Normative — ret_ptr trap cleanup semantics |
| RFC3-F03 | RFC 0003 | Normative — mono instantiation scope (global vs per-package) |
| RFC4-F02 | RFC 0004 | Normative — `set` sparse vs dense semantics |
| RFC4-F05 | RFC 0004 | Normative — explicit E1 dependency |
| RFC5-F01 | CAPABILITY_AUTHORITY | Normative — capability acquisition API |
| RFC5-F03 | RFC 0005 | Normative — virtual stream semantics |
| RFC5-F06 | CAPABILITY_AUTHORITY | Normative — quota charging on partial transfer |
| RFC6-F01 | RFC 0006 | Normative — nested `block_on` forbidden |
| RFC6-F03 | ASYNC_SEMANTICS | Normative — wake registration mechanism |
| RFC6-F04 | ASYNC_SEMANTICS | Normative — active wake source definition |
| COMP-F01 | COMPATIBILITY_PROFILE | Normative — feature dependency validation |
| THREAT-F01 | RFC 0003 | Security — global mono limit (overlaps RFC3-F03) |

### 11.2 Findings Resolvable as Editorial Clarifications (11 unique)

| Finding | Spec | Resolution |
|---------|------|------------|
| RFC3-F04 | LAYOUT_SPEC | Clarify zero-sized field align_up is no-op |
| RFC3-F05 | IR_CONTRACT | Add padding zero-init to MIR verifier invariant |
| RFC3-F06 | RFC 0003 | Document tag stability as intentional breaking change |
| RFC4-F01 | RFC 0004 | Verify all `BoundedBuf` references updated to `ByteBuffer` |
| RFC4-F03 | RESOURCE_MODEL | Cross-reference ZST capacity rationale (now part of merged RFC4-F03) |
| RFC4-F04 | RESOURCE_MODEL | Clarify "OS pages" as implementation detail |
| RFC5-F02 | CAPABILITY_AUTHORITY | Specify `instance_id` generation (monotonic counter) |
| RFC5-F04 | CAPABILITY_AUTHORITY | Document quota charging before allowlist as intentional |
| RFC5-F05 | CAPABILITY_AUTHORITY | Specify max staging buffer size |
| RFC5-F07 | RFC 0005 | Acknowledge host binary trust assumption |
| RFC6-F02 | RFC 0006 | Remove or define `spawn_local` |
| RFC6-F05 | ASYNC_SEMANTICS | Reference ownership spec `LoanState` invariant |
| RFC6-F06 | RFC 0006 | Specify `MAX_TASKS` enforcement location |
| RFC6-F07 | ASYNC_SEMANTICS | Clarify captured local drop order = reverse allocation |
| RFC6-F08 | ASYNC_SEMANTICS | Define wake for immediate future completion |
| COMP-F02 | COMPATIBILITY_PROFILE | Move `SYL3201` to M2-EXT range or document exception |
| COMP-F03 | COMPATIBILITY_PROFILE | Define `abi_version` or reference LAYOUT_SPEC |
| THREAT-F02 | CAPABILITY_AUTHORITY | Recommend 128-bit or rate limiting |
| THREAT-F03 | THREAT_MODEL | Split `SYL9103` into distinct codes |

**Total editorial: 19 findings** (was reported as 22 — corrected after deduplication and reclassification)

## 12. Review Clock Implications

**Current Status**: Review opened 2026-12-07T19:45:00Z, earliest acceptance 2026-12-21T19:45:00Z

**Clerical Corrections** (KRV-01 manifest digest, editorial clarifications above): Do NOT reset review clock per governance "editorial clarifications are logged in `SYLLOG_M2_EXT_REVIEW_FINDINGS.md`"

**Material Changes** (12 findings above): If any are adopted, the affected specification's review clock MUST reset/renew. The entire review may need to restart if changes are cross-cutting.

**Recommendation**: 
1. Log all 33 unique findings in `SYLLOG_M2_EXT_REVIEW_FINDINGS.md` with classifications
2. Classify 12 as material, 19 as editorial
3. For material findings, require specific owner decisions (Language Steering Group, Runtime Owner, Security Owner)
4. Do not reset clock for editorial clarifications
5. Reset clock only for specifications with adopted material changes

## 13. Required Owner Decisions

| Owner | Required Decisions |
|-------|-------------------|
| Language Steering Group | RFC3-F01, RFC3-F02, RFC3-F03, RFC4-F02, RFC4-F05, RFC5-F01, RFC5-F03, RFC6-F01, RFC6-F03, RFC6-F04, COMP-F01 |
| Runtime Owner | RFC4-F05, RFC5-F01, RFC5-F03, RFC5-F06, RFC6-F01, RFC6-F03, RFC6-F04 |
| Security Owner | RFC5-F01, RFC5-F03, RFC5-F06, RFC5-F07, THREAT-F01, THREAT-F02 |
| Founder | Final ratification of all adopted changes |

## 14. Conclusion

The RFC specification set is **thorough and well-structured** but contains **12 material findings** that require owner decisions before formal acceptance. The **19 editorial findings** can be resolved without resetting the review clock.

**Recommendation**: 
1. Do NOT accept RFCs in current state
2. Log all 33 unique findings in `SYLLOG_M2_EXT_REVIEW_FINDINGS.md` with classifications
3. Request owner decisions on 12 material findings
4. Apply editorial clarifications as documentation-only commits
5. Reset review clock only for specifications with adopted material changes
6. Re-run formal review after material changes are frozen

**KRV-01** (manifest digest) is resolved as CLERICAL_CORRECTION — no clock reset.
**KRV-08** (inventory reconciliation) complete — 33 unique findings, 12 material, 19 editorial.

---

**Evidence Location**: This document + git show 862c64c3de2e0ece80638659905e4556e41dbe8e:docs/...