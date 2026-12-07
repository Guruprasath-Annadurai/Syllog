# Syllog M2-EXT Aggregate Layout Specification

**Status:** Draft Specification (Companion to `RFC 0003` — Pending Ratification)

## 1. Product & Sum Representation
- **Product (`struct`):** Ordered fields in declaration order (no implicit reordering in `0.2-ext`); `align = max(field_align, 1)`, `size = round_up(sum_aligned_fields, align)`. Padding bytes MUST be zero-initialized on construction/copy.
- **Sum (`enum`):** Tagged union with `u32` discriminant (`4` bytes, 4-byte aligned, index `0..N-1` in variant declaration order) followed by `payload` aligned to `max(variant_align)`, `total_size = round_up(4 + max_variant_payload_size, max(4, max_variant_align))`.
- **`Option<T>` & `Result<T, E>`:** Monomorphized tagged unions with discriminants `0 = None / Err`, `1 = Some / Ok` (or declaration order, explicitly recorded in `AggregateLayout`).
- **Bounds & Overflow:** `MAX_AGGREGATE_BYTES = 4096`, `MAX_TYPE_DEPTH = 16`, `MAX_MONO_INSTANTIATIONS = 1024`. All size/offset calculations use `checked_add`/`checked_mul`; overflow fails compilation with `SYL9002` (never wraps).
- **Recursion:** Direct or mutually recursive by-value types without indirection are rejected at type-check/layout time (`SYL2205`).

## 2. Calling Convention & Cross-Package Identity
- **Interpreter:** `RuntimeValue::Struct(Vec<RuntimeValue>)` and `RuntimeValue::Enum { tag: u32, payload: Vec<RuntimeValue> }`.
- **Wasm32:** Aggregates `<= 8` bytes may pass in `i64` register/multi-value; larger aggregates pass via caller-allocated linear-memory stack frame (`__stack_ptr` decremented with `checked_sub` and bounds-checked against `max_memory_bytes`).
- **ABI Note:** Resembles C struct alignment for natural S1/S2 lowering, but **does not promise a stable C FFI ABI** in `0.2-ext`. Cross-module/cross-package type identity is keyed by `(package_name, package_version, module_path, type_name, mono_args)`.
