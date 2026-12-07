# Syllog M2-EXT Unified Resource Model

**Status:** Draft Specification (Companion to `RFC 0004` & `RFC 0006`)

## 1. Cumulative Logical Memory Budget
All guest memory consumers share ONE cumulative budget `max_memory_bytes` (default `65536` bytes from `Syllog.toml` `[capabilities]`):
$$\text{used\_bytes} = \text{stack\_frames} + \text{collection\_arenas} + \text{async\_frames} + \text{host\_io\_staging} \le \text{max\_memory\_bytes}$$
- **Interpreter:** `InterpreterLimits` tracks `used_bytes` explicitly on every `Struct`, `Enum`, `Buffer`, and `AsyncFrame` allocation, plus `steps_remaining`.
- **Wasm32:** Linear memory pages (`64 KiB` each) are capped by `SandboxPolicy::max_memory_bytes`, and the guest arena/stack bump allocator checks `checked_add(ptr, aligned_size) <= max_memory_bytes` before returning a buffer.
- **Honest Boundary:** Logical byte counters bound guest-visible allocations and linear memory; they do **not** by themselves bound host Rust allocator metadata (which is separately bounded by `MAX_SOURCE_FILES`, `MAX_OPEN_DOCUMENTS`, `MAX_TASKS = 64`, `MAX_MONO_INSTANTIATIONS = 1024`, and Wasmtime's `StoreLimits`).

## 2. Deterministic Fuel, Steps, and Quotas
- Async polling (`E4`) consumes the enclosing execution's fuel (`Wasm`) / step budget (`Interpreter`) on every `poll()` and scheduling tick — a child task can NEVER reset or extend the enclosing budget.
- Host I/O (`E3`) enforces per-operation (`MAX_IO_OP_BYTES`) and cumulative (`MAX_IO_TOTAL_BYTES`, `MAX_IO_OPS`) quotas independently of CPU fuel.
