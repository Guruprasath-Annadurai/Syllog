# Syllog M2-EXT Aggregate Layout & Uniform Calling Convention

**Status:** Review-Ready Normative Companion (`RFC 0003`, `SYLLOG-FD-005 MCQ 02`)

---

## 1. Primitive & Product (`struct`) Layout (`MUST`)
- **Primitives:** `()` (`size = 0, align = 1`), `Bool` (`size = 1, align = 1`), `I64` (`size = 8, align = 8`), `U64` (`size = 8, align = 8`), unit `enum` (`size = 4, align = 4`).
- **Declaration-Order Product Layout (`struct`):** Fields **MUST NOT** be reordered. Starting from `cursor = 0`:
  ```text
  for field in struct.fields_in_declaration_order:
      field_offset = checked_align_up(cursor, field.align)   // fail SYL8101 on overflow
      cursor       = checked_add(field_offset, field.size)   // fail SYL8101 on overflow
  struct_align = max(1, max(field.align for field in fields))
  struct_size  = checked_align_up(cursor, struct_align)
  ```
- **Empty Struct / Zero-Sized Fields:** An empty struct (`struct Empty {}`) has `size = 0, align = 1`. Zero-sized fields (`()`) contribute `size = 0, align = 1` at `cursor`.
- **Padding:** Every struct construction and aggregate copy **MUST** zero-initialize all padding bytes. Guest code **MUST NOT** read or compare padding bytes.
- **Bounds:** `MAX_AGGREGATE_BYTES = 4096`, `MAX_TYPE_DEPTH = 16`, `MAX_ALIGNMENT = 8`, `MAX_MONO_INSTANTIATIONS = 1024`. Recursive by-value types are rejected (`SYL2205`).

## 2. Tagged-Union (`enum`) Layout (`MUST`)
- **Fixed Canonical Tags:**
  - `Option<T>`: `None = 0`, `Some(T) = 1`.
  - `Result<T, E>`: `Err(E) = 0`, `Ok(T) = 1`.
  - User-declared `enum`: declaration order `0, 1, ..., N - 1`.
- **Exact Size & Offset Formula (including tag-to-payload padding):**
  ```text
  tag_size         = 4
  tag_align        = 4
  payload_align    = max(1, max(variant.align for variant in variants))
  max_payload_size = max(0, max(variant.size  for variant in variants))
  payload_offset   = checked_align_up(tag_size, payload_align)
  enum_align       = max(tag_align, payload_align)
  enum_size        = checked_align_up(checked_add(payload_offset, max_payload_size), enum_align)
  ```
- **Zero-Payload Case:** If all variants have `size = 0, align = 1`, then `payload_align = 1`, `max_payload_size = 0`, `payload_offset = 4`, `enum_align = 4`, `enum_size = 4`.
- **Inactive Payload Bytes:** Reading or comparing inactive payload bytes or uninitialized tag padding is forbidden (`SYL8102`).

## 3. Uniform Memory-Based Calling Convention (`MUST`)
Per `FD-005 MCQ 02`, Stage `E1` **MUST** use one uniform memory-based aggregate calling convention (small-aggregate register/multi-value return optimizations are explicitly deferred):
- **Caller:** Allocates aligned caller stack-frame slots for aggregate arguments and an aligned destination slot (`ret_ptr`) for any aggregate return value; passes pointers (`i32` linear-memory offsets in Wasm32) to the callee.
- **Callee:** Reads arguments from caller-provided slots (non-overlapping with `ret_ptr`), writes the return aggregate directly into `ret_ptr`, and restores `__stack_ptr` before returning. Overlapping argument/result destinations are forbidden in MIR (`SYL3102`).
- **Interpreter Equivalence:** The interpreter may use abstract `RuntimeValue::Struct` / `RuntimeValue::Enum` values rather than raw byte arrays, provided all observable values, field offsets/bounds checks, and trap behaviors are normatively equivalent. No stable C FFI ABI is promised.

## 4. Worked Examples (`SPECIFICATION EXAMPLE — NOT EXECUTABLE UNTIL STAGE E1 IS IMPLEMENTED`)
- **Mixed-Alignment Struct:** `struct S { a: Bool, b: I64, c: Bool }` -> `a@0 (1B)`, `pad(7B)`, `b@8 (8B)`, `c@16 (1B)`, `pad(7B)` -> `size = 24, align = 8`.
- **Adversarial Tagged Union:** `enum E { Empty, Flag(Bool), Pair(Bool, I64) }` -> `tag_size = 4, tag_align = 4`, `Pair` has `size = 16, align = 8` -> `payload_align = 8`, `payload_offset = align_up(4, 8) = 8`, `max_payload_size = 16`, `enum_align = 8`, `enum_size = align_up(8 + 16, 8) = 24`.
