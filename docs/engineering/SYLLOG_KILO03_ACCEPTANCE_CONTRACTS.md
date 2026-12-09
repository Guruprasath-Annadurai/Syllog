# SYLLOG_KILO03_ACCEPTANCE_CONTRACTS

**Date:** 2026-12-09
**Kilo Agent:** Kilo 03
**Scope:** Wave O — Individual Acceptance Contract Records

## 1. Acceptance Contract Framework

Per `SYLLOG_M2_EXT_ACCEPTANCE_MATRIX.md`, 86 future-stage acceptance families across 4 stages:

| Stage | RFC | Families | Contract IDs |
|-------|-----|----------|--------------|
| E1 | 0003 | 22 | AGX-01 through AGX-22 |
| E2 | 0004 | 20 | COL-01 through COL-20 |
| E3 | 0005 | 20 | IOX-01 through IOX-20 |
| E4 | 0006 | 20 | ASYX-01 through ASYX-20 |
| E5 | — | 4 | APP-EXT-01 through APP-EXT-04 |
| **Total** | | **86** | |

Plus security extensions: SEC-EXT-01 through SEC-EXT-10

## 2. Contract Record Template

Each contract record MUST include:
1. **Contract Identifier** (e.g., AGX-01)
2. **Normative Requirement Identifier** (e.g., LAYOUT §1, RFC 0003 Decision)
3. **Authoritative Specification** (document + section)
4. **Stage Dependencies** (e.g., E1 qualified before E2)
5. **Positive Fixture** (valid input that should succeed)
6. **Negative Fixture** (invalid input that should fail)
7. **Boundary Conditions** (edge cases: zero-sized, max capacity, etc.)
8. **Expected Result** (success value / error code)
9. **Expected Normalized Error** (diagnostic code, phase, message pattern)
10. **Applicable Backend** (Interpreter, Wasm, or both)
11. **Resource Conditions** (max_memory_bytes, fuel, etc.)
12. **Required Evidence** (test name, log output, artifact)
13. **Independent Reproduction Procedure** (exact steps)

## 3. Stage E1 Contracts (AGX-01..22) — RFC 0003

### 3.1 Contract Records

| Contract | Requirement | Spec | Positive Fixture | Negative Fixture | Expected Error |
|----------|-------------|------|------------------|------------------|----------------|
| AGX-01 | Deterministic aggregate layout | LAYOUT §1 | `struct S { a: Bool, b: I64 }` → `a@0, b@8, size=16` | `struct S { a: I64, b: Bool }` → different layout | N/A (layout is deterministic) |
| AGX-02 | Struct construction | RFC 0003 | `S { a: true, b: 42 }` constructs successfully | N/A | N/A |
| AGX-03 | Field access | RFC 0003 | `s.b` returns 42 | N/A | N/A |
| AGX-04 | Nested aggregates | LAYOUT §1 | `struct Outer { inner: S }` → correct offsets | N/A | N/A |
| AGX-05 | Payload enum construction | LAYOUT §2 | `Option::Some(42)` constructs with tag=1, payload=42 | N/A | N/A |
| AGX-06 | Discriminant correctness | LAYOUT §2 | `match opt { Some(x) => x, None => 0 }` works | N/A | N/A |
| AGX-07 | Payload pattern matching | LAYOUT §2 | `match e { Flag(b) => b, Pair(b, i) => ... }` | N/A | N/A |
| AGX-08 | Option<T> semantics | RFC 0003 | `Option<I64>::Some(1)` / `None` work | N/A | N/A |
| AGX-09 | Result<T,E> semantics | RFC 0003 | `Result<I64, Bool>::Ok(1)` / `Err(true)` work | N/A | N/A |
| AGX-10 | Cross-module aggregates | RFC 0003 | Module A defines `S`, Module B uses `S` | N/A | N/A |
| AGX-11 | Cross-package aggregates | RFC 0003 | Package P1 defines `S`, Package P2 uses `S` | N/A | N/A |
| AGX-12 | Arg/return ABI parity | LAYOUT §3 | `fn f(x: S) -> S { x }` works | N/A | N/A |
| AGX-13 | Move semantics | OWNERSHIP §2 | `let s = S{...}; let t = s;` moves successfully | `use s after move` | SYL8104 (use-after-move) |
| AGX-14 | Partial move | OWNERSHIP §2 | `let S { a, b } = s;` moves fields | `use s.a after partial move` | SYL8104 |
| AGX-15 | Borrow validity | OWNERSHIP §2 | `let r = &s.b;` borrows field | `mutate s.b while borrowed` | SYL8104 |
| AGX-16 | Partial initialization | OWNERSHIP §1 | `let mut s: S; s.a = true; s.b = 42;` then use | `read s.b before init` | SYL8104 |
| AGX-17 | Deterministic cleanup | OWNERSHIP §1 | Drop runs on scope exit | Drop missing on early return | SYL8104 |
| AGX-18 | Malformed MIR rejection | IR_CONTRACT §2 | Valid MIR passes | Invalid PlaceProjection | SYL8102 |
| AGX-19 | Layout/memory overflow | LAYOUT §1 | `struct { a: [u8; 4096] }` rejected | Size > MAX_AGGREGATE_BYTES | SYL8101 |
| AGX-20 | Interpreter/Wasm parity | RFC 0003 | Both backends produce same result | N/A | N/A |
| AGX-21 | Frozen 0.1 compatibility | COMPATIBILITY_PROFILE | `syllog-0.1-core` rejects structs | `profile = "0.1"` + struct | SYL3003 |
| AGX-22 | Independent qualification | RFC 0003 | Separate reviewer validates | N/A | N/A |

### 3.2 Boundary Conditions (E1)

| Boundary | Contract | Test |
|----------|----------|------|
| Zero-sized struct | AGX-01 | `struct Empty {}` → size=0, align=1 |
| Max aggregate size | AGX-19 | `struct { a: [I64; 512] }` → size=4096 |
| Max type depth | AGX-19 | Nested structs depth 16 |
| Max monomorphization | AGX-19 | 1024 `Option<T>` instantiations |
| Empty enum | AGX-05 | `enum E { A, B }` → size=4 |
| Single-variant payload enum | AGX-05 | `enum E { A(I64) }` → tag+payload |

## 4. Stage E2 Contracts (COL-01..20) — RFC 0004

### 4.1 Contract Records

| Contract | Requirement | Spec | Positive Fixture | Negative Fixture | Expected Error |
|----------|-------------|------|------------------|------------------|----------------|
| COL-01 | Zero capacity | RFC 0004 | `BoundedVec<I64>::with_capacity(0)` | `push` on zero-cap | AllocError::capacity_exceeded |
| COL-02 | Single element | RFC 0004 | `cap=1, push(1), len=1, get(0)=Some(1)` | `push` second | AllocError::capacity_exceeded |
| COL-03 | Multi-element | RFC 0004 | `cap=10, push 1..10, len=10` | `push` 11th | AllocError::capacity_exceeded |
| COL-04 | Capacity exhaustion | RFC 0004 | Fill to capacity | Exceed capacity | AllocError::capacity_exceeded |
| COL-05 | Valid index access | RFC 0004 | `get(i)` for `i < len` | `get(len)` | None (returns None) |
| COL-06 | OOB rejection | RFC 0004 | `get(capacity)` | `get(cap)` | None (returns None) |
| COL-07 | Mutation | RFC 0004 | `set(i, val)` for `i < len` | `set(len, val)` | AllocError::out_of_bounds |
| COL-08 | Move-out (pop) | RFC 0004 | `pop()` returns `Some(val)`, `len--` | `pop` on empty | None (returns None) |
| COL-09 | Borrowed lifetime | OWNERSHIP §2 | `let r = &vec[i];` | `mutate vec while borrowed` | SYL8104 |
| COL-10 | Invalid alias rejection | OWNERSHIP §2 | `let r = &mut vec[i];` | second `&mut` same index | SYL8104 |
| COL-11 | Alloc arithmetic overflow | RFC 0004 | `capacity = U64::MAX` | `with_capacity(MAX)` | AllocError::arithmetic_overflow |
| COL-12 | Aggregate memory accounting | RESOURCE_MODEL §1 | `logical_used` tracks arena bytes | Exceed `max_memory_bytes` | SYL9101 |
| COL-13 | Memory exhaustion | RESOURCE_MODEL §1 | Fill arena to limit | Exceed limit | SYL9101 |
| COL-14 | Reclamation/cleanup | RESOURCE_MODEL §1 | Scope exit drops elements | Early return drops | Verified by MIR |
| COL-15 | Cross-package | RFC 0004 | Package A returns `BoundedVec` to B | N/A | N/A |
| COL-16 | Real data processing | RFC 0004 | Process 1000 items in `BoundedVec` | N/A | N/A |
| COL-17 | Interpreter/Wasm parity | RFC 0004 | Both backends same behavior | N/A | N/A |
| COL-18 | Negative security corpus | THREAT_MODEL | Malformed collections rejected | Various invalid ops | AllocError/SYL8102 |
| COL-19 | Frozen-profile regression | COMPATIBILITY_PROFILE | `0.1-core` rejects `BoundedVec` | `0.1` + `BoundedVec` | SYL3003 |
| COL-20 | Independent qualification | RFC 0004 | Separate reviewer validates | N/A | N/A |

### 4.2 Boundary Conditions (E2)

| Boundary | Contract | Test |
|----------|----------|------|
| ZST capacity | COL-01 | `BoundedVec<()>::with_capacity(65536)` |
| Max capacity | COL-04 | `MAX_COLLECTION_CAPACITY = 65536` |
| Reverse drop order | COL-14 | `pop` drops `len-1` first |
| Failed push leaves len | COL-04 | `push` fails → `len` unchanged |

## 5. Stage E3 Contracts (IOX-01..20) — RFC 0005

### 5.1 Contract Records

| Contract | Requirement | Spec | Positive Fixture | Negative Fixture | Expected Error |
|----------|-------------|------|------------------|------------------|----------------|
| IOX-01 | Default-deny | RFC 0005 | No capabilities → no I/O | Call `io::read` without cap | IoError::Denied |
| IOX-02 | Explicit issuance | CAPABILITY_AUTHORITY | Runtime grants cap | Forge `u64` handle | IoError::Denied |
| IOX-03 | Forged cap rejection | CAPABILITY_AUTHORITY | Valid cap works | Random `u64` | IoError::Denied |
| IOX-04 | Cross-instance rejection | CAPABILITY_AUTHORITY | Cap from instance A | Use in instance B | IoError::Denied |
| IOX-05 | Bounded read | RFC 0005 | `read(cap, buf, max)` returns bytes | `read` with invalid cap | IoError::Denied |
| IOX-06 | Bounded write | RFC 0005 | `write(cap, buf)` returns bytes | `write` with invalid cap | IoError::Denied |
| IOX-07 | Invalid pointer | CAPABILITY_AUTHORITY | Valid `dst_ptr` | `dst_ptr` out of bounds | IoError::InvalidPointer |
| IOX-08 | Ptr+len overflow | CAPABILITY_AUTHORITY | `ptr + len <= mem.len()` | `ptr + len` overflow | IoError::InvalidPointer |
| IOX-09 | Invalid len | CAPABILITY_AUTHORITY | `0 < len <= per_op_limit` | `len = 0` or `> limit` | IoError::InvalidSize |
| IOX-10 | Per-op quota | CAPABILITY_AUTHORITY | Quota charged per call | Exceed per-op limit | IoError::QuotaExceeded |
| IOX-11 | Cumulative quota | CAPABILITY_AUTHORITY | Track `remaining_bytes_quota` | Exceed cumulative | IoError::QuotaExceeded |
| IOX-12 | Revocation/expiration | CAPABILITY_AUTHORITY | Cap valid → revoke | Use revoked cap | IoError::Revoked / Expired |
| IOX-13 | Deadline | CAPABILITY_AUTHORITY | Host call with deadline | Exceed deadline | IoError::Cancelled |
| IOX-14 | Cancellation | CAPABILITY_AUTHORITY | Cancel in-flight call | Cancelled call cleanup | IoError::Cancelled |
| IOX-15 | Host failure containment | CAPABILITY_AUTHORITY | Host error → guest error | Host crash contained | IoError::HostFailure |
| IOX-16 | Cleanup | CAPABILITY_AUTHORITY | Staging buffer freed | No leak | Verified |
| IOX-17 | Diagnostic confidentiality | THREAT_MODEL | No env secrets in diags | `inspect` command | No secrets |
| IOX-18 | Interpreter/Wasm parity | RFC 0005 | Both backends same quotas | N/A | N/A |
| IOX-19 | Capability escalation rejection | CAPABILITY_AUTHORITY | Read-only cap | Write with read cap | IoError::Denied |
| IOX-20 | Independent security qualification | RFC 0005 | Security Owner approval | N/A | N/A |

### 5.2 Boundary Conditions (E3)

| Boundary | Contract | Test |
|----------|----------|------|
| Max staging buffer | IOX-05/06 | `per_op_limit` enforcement |
| Zero-byte read/write | IOX-09 | `len = 0` → InvalidSize |
| Cap generation rollover | IOX-03 | Generation counter overflow |
| Concurrent cap usage | IOX-04 | Multi-threaded host (not in 0.2-ext) |

## 6. Stage E4 Contracts (ASYX-01..20) — RFC 0006

### 6.1 Contract Records

| Contract | Requirement | Spec | Positive Fixture | Negative Fixture | Expected Error |
|----------|-------------|------|------------------|------------------|----------------|
| ASYX-01 | Immediate future | ASYNC_SEMANTICS §1 | `async fn f() -> I64 { 42 }` → `block_on(f()) = 42` | N/A | N/A |
| ASYX-02 | Suspension/resumption | ASYNC_SEMANTICS §1 | `await` on pending → suspends → resumes | N/A | N/A |
| ASYX-03 | Async chaining | ASYNC_SEMANTICS §1 | `async fn g() { await f(); }` | N/A | N/A |
| ASYX-04 | Captured value preservation | ASYNC_SEMANTICS §1 | `async { let x = 1; await y(); x }` | N/A | N/A |
| ASYX-05 | Ownership across suspension | OWNERSHIP / ASYNC | `let s = S{}; await f(); use s` | Move `s` across await | SYL3201 |
| ASYX-06 | Invalid borrow rejection | OWNERSHIP / ASYNC | `let r = &s; await f();` | Borrow across await | SYL3201 |
| ASYX-07 | Deterministic scheduling | ASYNC_SEMANTICS §2 | FIFO ready queue order | N/A | N/A |
| ASYX-08 | Bounded task creation | ASYNC_SEMANTICS §1 | `MAX_TASKS = 64` | Spawn 65th task | SYL9103 |
| ASYX-09 | Bounded frame storage | RESOURCE_MODEL | `AsyncFrame` in `max_memory_bytes` | Exceed frame limit | SYL9101/9103 |
| ASYX-10 | Fuel exhaustion | RESOURCE_MODEL §2 | Shared logical budget | Exhaust budget | SYL9104 |
| ASYX-11 | Pre-exec cancel | ASYNC_SEMANTICS §1 | Cancel before poll | Cancelled → drops locals | SYL9103 |
| ASYX-12 | Suspended cancel | ASYNC_SEMANTICS §1 | Cancel while suspended | Cancelled → cleanup | SYL9103 |
| ASYX-13 | Active poll checkpoint cancel | ASYNC_SEMANTICS §1 | Cancel during poll | Cancel at checkpoint | SYL9103 |
| ASYX-14 | Deterministic cleanup | ASYNC_SEMANTICS §1 | Reverse-order local drops | N/A | N/A |
| ASYX-15 | Repeated poll after completion | ASYNC_SEMANTICS §1 | Poll `Completed` task | Trap | SYL9103 |
| ASYX-16 | Failure propagation | ASYNC_SEMANTICS §1 | Child task fails → parent fails | N/A | N/A |
| ASYX-17 | No budget reset/escape | RESOURCE_MODEL §2 | Budget monotonic | Reset attempt | SYL9104 |
| ASYX-18 | Interpreter/Wasm parity | RFC 0006 | Both backends same behavior | N/A | N/A |
| ASYX-19 | Frozen sync regression | COMPATIBILITY_PROFILE | `0.1-core` rejects async | `0.1` + async fn | SYL3003 |
| ASYX-20 | Independent qualification | RFC 0006 | Separate reviewer validates | N/A | N/A |

### 6.2 Boundary Conditions (E4)

| Boundary | Contract | Test |
|----------|----------|------|
| Max tasks | ASYX-08 | `spawn_local` 64 times |
| Nested await | ASYX-03 | `await` in `await` |
| Cancel during drop | ASYX-14 | Drop runs on cancel |
| Double poll | ASYX-15 | Poll `Completed` twice |

## 7. Security Extension Contracts (SEC-EXT-01..10)

| Contract | Requirement | Test |
|----------|-------------|------|
| SEC-EXT-01 | Valid signature verification | `security_qualification.rs` |
| SEC-EXT-02 | Invalid signature rejection | `security_qualification.rs` |
| SEC-EXT-03 | Modified payload rejection | `security_qualification.rs` |
| SEC-EXT-04 | Wrong public key rejection | `security_qualification.rs` |
| SEC-EXT-05 | Malformed signatures fail closed | `security_qualification.rs` |
| SEC-EXT-06 | Package archive integrity | `security_qualification.rs` |
| SEC-EXT-07 | Registry namespace authorization | `security_qualification.rs` |
| SEC-EXT-08 | Replay protection | `security_qualification.rs` |
| SEC-EXT-09 | Immutable package versions | `security_qualification.rs` |
| SEC-EXT-10 | Pre-upgrade signature validity | `security_qualification.rs` |

## 8. Contract Status Summary

| Stage | Total | Specified | Implemented | Qualified |
|-------|-------|-----------|-------------|-----------|
| E1 (AGX) | 22 | 22 | 0 | 0 |
| E2 (COL) | 20 | 20 | 0 | 0 |
| E3 (IOX) | 20 | 20 | 0 | 0 |
| E4 (ASYX) | 20 | 20 | 0 | 0 |
| E5 (APP-EXT) | 4 | 4 | 0 | 0 |
| SEC-EXT | 10 | 10 | 10 | 10 |
| **Total** | **96** | **96** | **10** | **10** |

**Note**: E1-E4 contracts are `SPECIFIED_NOT_IMPLEMENTED` per review-only directive. SEC-EXT contracts are implemented and qualified in current `syllog-0.1-core`.

## 9. Independent Reproduction Procedure Template

For each contract, the reproduction procedure MUST include:

```markdown
## Reproduction: AGX-01

1. Create `Syllog.toml` with `profile = "syllog-0.2-ext"` and `required_features = ["e1-aggregates"]`
2. Create source file with `struct S { a: Bool, b: I64 }`
3. Run `syllog check .`
4. Run `syllog inspect project --layout S`
5. Verify output: `a@0 (1B), pad(7), b@8 (8B), size=16, align=8`
6. Run `syllog build . --target wasm32-syllog`
7. Run `syllog run .` (if applicable)
8. Compare Interpreter vs Wasm output
```

## 10. Qualification Evidence Requirements

Per contract, the following evidence MUST be captured:
- Test name and command
- Exit code
- Stdout/stderr
- Diagnostic output (if error expected)
- Artifact digests (Wasm, lockfile)
- Resource usage (memory, time)
- Backend used (Interpreter/Wasm)

---

**Status**: All 96 contracts specified. 10 (SEC-EXT) implemented and qualified. 86 (E1-E5) `SPECIFIED_NOT_IMPLEMENTED` pending RFC acceptance and stage admission.