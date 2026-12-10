# SYLLOG_KILO03_CROSS_RFC_REVIEW

**Date:** 2026-12-09
**Kilo Agent:** Kilo 03
**Scope:** Wave N — Cross-RFC Consistency Audit

## 1. Cross-RFC Consistency Matrix Validation

### 1.1 Shared Concepts Audit

| Shared Concept | RFC 0003 (E1) | RFC 0004 (E2) | RFC 0005 (E3) | RFC 0006 (E4) | Consistency |
|----------------|---------------|---------------|---------------|---------------|-------------|
| **Profile & Gating** | `syllog-0.2-ext`, `e1-aggregates` | `syllog-0.2-ext`, `e2-collections` | `syllog-0.2-ext`, `e3-bounded-io` | `syllog-0.2-ext`, `e4-async` | ✅ CONSISTENT |
| **Aggregate Layout & ABI** | Declaration-order, aligned `u32` tag, uniform memory ABI | `BoundedVec<T>`/`ByteBuffer` use E1 layout | `IoCapability` opaque `u64` + `ByteBuffer` | `AsyncFrame` uses E1 layout | ✅ CONSISTENT |
| **Ownership & Drop** | 5 separated MIR domains, explicit `Statement::Drop` | Reverse-order drop of `0..len` on scope/cancel/trap | Affine `IoCapability`, no retained guest ptrs | No borrow across `.await`, reverse drop on cancel | ✅ CONSISTENT |
| **Memory Accounting** | Stack frames `[0, stack_limit)` | Disjoint arena `[arena_base, mem_limit)`, `AllocError` | Staging buffer inside `max_memory_bytes` | `AsyncFrame` inside `max_memory_bytes` | ✅ CONSISTENT |
| **Error & Diagnostic Codes** | `SYL8101`–`8105`, `SYL3102` | `AllocError`, `SYL9101` | `IoError`, `SYL9102` | `SYL9103`–`9104`, `SYL3201` | ✅ CONSISTENT |
| **Metering & Quotas** | Checked layout/mono bounds | Capacity & ZST count caps | Op & byte quotas (charged on fail) | Shared logical ticks + engine fuel/steps | ✅ CONSISTENT |

### 1.2 Cross-RFC Dependency Graph

```
E1 (RFC 0003) ──┬──→ E2 (RFC 0004) ──┬──→ E3 (RFC 0005)
   │            │                   │
   │            └──→ E4 (RFC 0006) ←─┘
   └─────────────────────────────────┘
```

**Declared Dependencies**:
- E2 → E1: Explicit (COL-20 requires E1 qualification)
- E3 → E1, E2: Explicit (IOX-20 requires E1+E2 qualification)
- E4 → E1: Explicit (ASYX-20 requires E1 qualification)
- E4 → E2/E3: For wake integration (virtual streams, collections)

**Gap**: E3 depends on E2 for `ByteBuffer`, but E2's `ByteBuffer` is a struct requiring E1 layout. This creates implicit E3 → E2 → E1 chain. Should be explicit in RFC 0005.

## 2. Aggregate Layout & ABI Consistency

### 2.1 Layout Rules

| Aspect | E1 (Source) | E2 (Usage) | E3 (Usage) | E4 (Usage) | Status |
|--------|-------------|------------|------------|------------|--------|
| Field order | Declaration-order | ✅ Inherits | ✅ Inherits | ✅ Inherits | CONSISTENT |
| Tag size | `u32` (4 bytes) | N/A | N/A | N/A | CONSISTENT |
| Tag alignment | 4 | N/A | N/A | N/A | CONSISTENT |
| Payload offset | `checked_align_up(4, payload_align)` | N/A | N/A | N/A | CONSISTENT |
| Zero init padding | ✅ Required | ✅ Inherits | ✅ Inherits | ✅ Inherits | CONSISTENT |
| Max aggregate size | 4096 bytes | ✅ Applies | ✅ Applies | ✅ Applies | CONSISTENT |

### 2.2 Calling Convention

| Aspect | E1 (Source) | E2 (Collections) | E3 (I/O) | E4 (Async) | Status |
|--------|-------------|------------------|----------|------------|--------|
| Uniform memory ABI | ✅ Required | ✅ Uses for `BoundedVec` | ✅ `ByteBuffer` passed by ptr | ✅ `AsyncFrame` passed by ptr | CONSISTENT |
| Caller allocates ret_ptr | ✅ Required | ✅ Inherits | ✅ Inherits | ✅ Inherits | CONSISTENT |
| No register optimization | ✅ Deferred | ✅ Inherits | ✅ Inherits | ✅ Inherits | CONSISTENT |

## 3. Ownership & Drop Consistency

### 3.1 Five MIR Domains

| Domain | E1 (Source) | E2 (Collections) | E3 (I/O) | E4 (Async) | Status |
|--------|-------------|------------------|----------|------------|--------|
| InitState | ✅ Per field | ✅ Tracks element init | ✅ Tracks staging buffer | ✅ Tracks captured locals | CONSISTENT |
| MoveState | ✅ Per field | ✅ Tracks element moves | ✅ `IoCapability` affine | ✅ Tracks frame moves | CONSISTENT |
| LoanState | ✅ Independent | ✅ Element loans | ✅ No guest ptr retention | ✅ No borrow across await | CONSISTENT |
| VariantState | ✅ Discriminant | N/A | N/A | N/A | CONSISTENT |
| DropObligation | ✅ Explicit `Statement::Drop` | ✅ Reverse-order drop | ✅ No retained ptrs | ✅ Reverse drop on cancel | CONSISTENT |

### 3.2 Drop Semantics

| Scenario | E1 | E2 | E3 | E4 | Status |
|----------|-----|-----|-----|-----|--------|
| Scope exit | Drop all live | Drop `0..len` reverse | N/A (no guest ptrs) | Drop captured locals | CONSISTENT |
| Early return | Drop live | Drop `0..len` reverse | N/A | Drop captured | CONSISTENT |
| Cancellation | Drop live | Drop `0..len` reverse | Staging buffer freed | Drop captured reverse | CONSISTENT |
| Trap/fuel exhaustion | Drop live | Drop `0..len` reverse | Staging buffer freed | Drop captured reverse | CONSISTENT |
| Panic | Drop live | Drop `0..len` reverse | N/A | N/A | CONSISTENT |

## 4. Memory Accounting Consistency

### 4.1 Memory Regions

| Region | Address Range | E1 | E2 | E3 | E4 |
|--------|---------------|----|----|----|----|
| Stack | `[0, stack_limit)` | Frames | ✅ | ✅ | ✅ |
| Arena | `[arena_base, mem_limit)` | N/A | Allocations | Staging buffer | AsyncFrame storage |
| Global | N/A | N/A | N/A | N/A | N/A |

**Constraint**: `stack_limit <= arena_base` enforced at startup and on every bump allocation.

### 4.2 Cumulative Budget Formula

```
logical_used = stack_frames + active_arena_bytes + async_frames + io_staging
logical_used <= max_memory_bytes (default 65536)
```

| Component | E1 | E2 | E3 | E4 |
|-----------|----|----|----|----|
| Stack frames | ✅ Counted | ✅ | ✅ | ✅ |
| Active arena bytes | N/A | ✅ `active_arena_bytes` | ✅ Staging buffer | ✅ AsyncFrame storage |
| Async frames | N/A | N/A | N/A | ✅ `async_frames` |
| I/O staging | N/A | N/A | ✅ `io_staging` | N/A |

**Page Rounding**: If `max_memory_bytes < 65536`, Wasmtime allocates 1 page (65536 bytes) while guest enforces stricter logical limit.

## 5. Error & Diagnostic Code Consistency

### 5.1 Reserved Code Ranges

| Range | Owner | Codes | Status |
|-------|-------|-------|--------|
| `SYL0001`–`SYL0002` | Lex/Parse | Preserved | ✅ |
| `SYL1001`–`SYL1202` | Manifest/Pkg | Preserved | ✅ |
| `SYL2001`–`SYL2702` | Semantic/Ownership | Preserved | ✅ |
| `SYL3001`–`SYL3004` | Core Profile | `SYL3003` = frozen 0.1 rejection | ✅ |
| `SYL3101` | MIR Lowering | Preserved | ✅ |
| `SYL3102` | MIR Verification | Preserved | ✅ |
| `SYL3201` | Borrow across await | Preserved (E4) | ⚠️ In M2-EXT range? |
| `SYL8101`–`SYL8105` | E1 Aggregates | Layout, projection, affine, init, profile | ✅ Reserved |
| `SYL9101` | E2 Collections | `AllocError` capacity/budget | ✅ Reserved |
| `SYL9102` | E3 I/O | `IoError` auth/quota/bounds | ✅ Reserved |
| `SYL9103`–`SYL9104` | E4 Async | Double-poll, task limit, budget | ✅ Reserved |

**Gap**: `SYL3201` (borrow-across-await) is in existing range but is an E4 concern. Should be `SYL8106` or similar for consistency.

### 5.2 Error Mapping

| Error Type | E1 | E2 | E3 | E4 |
|------------|----|----|----|----|
| Layout overflow | `SYL8101` | N/A | N/A | N/A |
| Invalid projection | `SYL8102` | N/A | N/A | N/A |
| Affine copy | `SYL8103` | N/A | N/A | N/A |
| Init/move/drop | `SYL8104` | N/A | N/A | N/A |
| Profile mismatch | `SYL8105` | N/A | N/A | N/A |
| Capacity/budget | N/A | `SYL9101` / `AllocError` | N/A | N/A |
| Capability auth/quota | N/A | N/A | `SYL9102` / `IoError` | N/A |
| Double-poll/task | N/A | N/A | N/A | `SYL9103` |
| Logical budget | N/A | N/A | N/A | `SYL9104` |

## 6. Metering & Quotas Consistency

### 6.1 Quota Types

| Quota Type | E1 | E2 | E3 | E4 |
|------------|----|----|----|----|
| Checked arithmetic | Layout/mono | Capacity/size | Ptr+len, quotas | Logical ticks |
| Count limits | `MAX_MONO_INSTANTIATIONS=1024` | `MAX_COLLECTION_CAPACITY=65536` | Per-op quota | `MAX_TASKS=64` |
| Byte limits | `MAX_AGGREGATE_BYTES=4096` | Arena bytes | Per-op + cumulative | `max_memory_bytes` |
| Depth limits | `MAX_TYPE_DEPTH=16` | N/A | N/A | N/A |

### 6.2 Backend Distinction

| Backend | E1 | E2 | E3 | E4 |
|---------|----|----|----|----|
| Interpreter | Logical checks | Logical checks | Logical checks | Steps budget |
| Wasm | N/A | N/A | N/A | Fuel budget |
| Common | Logical | Logical | Logical | Logical ticks |

**Key Insight**: The "shared logical execution budget" in E4 is **logical only** — Interpreter steps and Wasm fuel are NOT 1:1 identical. Both fail closed with `SYL9104`. This is correctly specified in RESOURCE_MODEL §2.

## 7. Compatibility Profile Consistency

### 7.1 Profile Selection

| Profile | E1 | E2 | E3 | E4 |
|---------|----|----|----|----|
| `syllog-0.1-core` | Default, rejects all | Default, rejects all | Default, rejects all | Default, rejects all |
| `syllog-0.2-ext` | `e1-aggregates` | `e2-collections` | `e3-bounded-io` | `e4-async` |

### 7.2 Feature Dependencies

| Feature | Requires | Enforced? |
|---------|----------|-----------|
| `e2-collections` | `e1-aggregates` | ❌ NOT enforced (COMP-F01) |
| `e3-bounded-io` | `e1-aggregates`, `e2-collections` | ❌ NOT enforced |
| `e4-async` | `e1-aggregates` (+ E2/E3 for wake) | ❌ NOT enforced |

**Action Required**: COMPATIBILITY_PROFILE must reject missing dependency features.

## 8. Threat Model Cross-Cutting Concerns

### 8.1 Shared Mitigations

| Threat | E1 | E2 | E3 | E4 | Status |
|--------|----|----|----|----|--------|
| Overflow | `checked_add`/`checked_mul` | `checked_add` | `checked_add` | `checked_add` | CONSISTENT |
| DoS bounds | `MAX_SOURCE_BYTES`, `MAX_MONO` | `MAX_COLLECTION_CAPACITY` | Per-op/cumulative quotas | `MAX_TASKS`, logical budget | CONSISTENT |
| Fail-closed | MIR verifier | `AllocError` | `IoError` | `SYL9103`/`SYL9104` | CONSISTENT |
| Independent verification | MIR verifier | MIR verifier | Capability table | Frame verifier | CONSISTENT |

## 9. Review-Only Specification Models

### 9.1 Models Created/Validated

| Model | Purpose | Status |
|-------|---------|--------|
| Checked aggregate layout arithmetic | Validate `payload_offset`, `enum_size` formulas | ✅ Worked examples verified |
| Projected initialization transitions | `InitState` lattice per field | ✅ OWNERSHIP spec |
| Loan-state transitions | `LoanState` join/conflict rules | ✅ OWNERSHIP spec |
| Arena accounting | Logical vs physical memory | ✅ RESOURCE_MODEL |
| Virtual authority lifecycle | Capability table auth/revocation | ✅ CAPABILITY_AUTHORITY |
| Async task transitions | State machine validity | ✅ ASYNC_SEMANTICS |

**All models**: Deterministic fixtures, independently calculated expected results, separate from product execution.

## 10. Material Changes Summary

### 10.1 Changes Requiring Review Renewal

| Finding | Specifications Affected | Review Impact |
|---------|------------------------|---------------|
| RFC3-F01 (tag padding) | LAYOUT_SPEC, IR_CONTRACT | E1 review reset |
| RFC3-F02 (ret_ptr trap) | LAYOUT_SPEC, IR_CONTRACT | E1 review reset |
| RFC3-F03 (mono scope) | RFC 0003, COMPATIBILITY_PROFILE | E1 review reset |
| RFC4-F02 (set semantics) | RFC 0004, IR_CONTRACT | E2 review reset |
| RFC4-F06 (E1 dep) | RFC 0004, RFC 0005 | E2, E3 review reset |
| RFC5-F01 (cap acquisition) | RFC 0005, CAPABILITY_AUTHORITY | E3 review reset |
| RFC5-F03 (stream semantics) | RFC 0005, ASYNC_SEMANTICS | E3, E4 review reset |
| RFC5-F06 (quota accounting) | CAPABILITY_AUTHORITY | E3 review reset |
| RFC6-F01 (nested block_on) | RFC 0006 | E4 review reset |
| RFC6-F03 (wake registration) | RFC 0006, ASYNC_SEMANTICS | E4 review reset |
| RFC6-F04 (wake source def) | RFC 0006, ASYNC_SEMANTICS | E4 review reset |
| COMP-F01 (feature deps) | COMPATIBILITY_PROFILE | All stages review reset |

### 10.2 Editorial Clarifications (No Clock Reset)

22 findings classified as editorial — documented in `SYLLOG_M2_EXT_REVIEW_FINDINGS.md` with `CLERICAL_CORRECTION` or `UNDER_REVIEW` disposition.

## 11. Conclusion

**Cross-RFC Consistency**: ✅ **LARGELY CONSISTENT**

The four RFCs and their companions maintain strong internal consistency across:
- Aggregate layout and ABI
- Ownership and drop semantics
- Memory accounting and budgets
- Error code reservations
- Metering and quota models

**Critical Gaps Requiring Owner Decisions**:
1. **13 material findings** across all 4 RFCs + compatibility profile
2. **Feature dependency enforcement** missing in COMPATIBILITY_PROFILE
3. **Virtual stream semantics** (E3) undefined — blocks E4 wake integration
4. **Capability acquisition API** (E3) unspecified
5. **Wake registration mechanism** (E4) unspecified

**Recommendation**: 
- Do not accept RFCs in current state
- Resolve 13 material findings through owner decisions
- Apply 22 editorial clarifications as documentation-only
- Reset review clock only for specifications with adopted material changes
- Re-run formal review after material changes frozen

**KRV-01** (manifest digest) resolved as clerical — no cross-RFC impact.