# Syllog M2 Standard Library Qualification Report

## 1. Qualification Principle (Truthful Boundary)

Syllog 0.1's locked executable Wasm profile (`docs/syllog-0.1-executable-profile.md`) intentionally supports a verified subset (`module`, `use`, `pub`, `fn`, payload-free `enum`, `let`, `return`, `match` on `Bool` and payload-free `enum`, `()`, `Bool`, `I64`, `U64`, `+`, `-`, `*`, `/`, `==`, `<`, `&&`, `||`, `#[test]`).

M2.8 audits `library/*` truthfully without misrepresenting front-end-only stdlib contracts as Wasm-executable.

## 2. Package-by-Package Audit

| Package | Front-End (`compile_package` / `syllog-spec-tests`) | Executable (`syllog check` / Wasm) | Exact Observed Reason |
|---|---|---|---|
| `library/core` | PASS | FAIL (`SYL3101`) | `min_i64` and `max_i64` use `<=` and `>=` (`mir_lower`: `binary operator is not in the executable subset`) |
| `library/alloc` | PASS | FAIL | Declares dependency without `Syllog.lock`; uses `pub struct ByteBuffer`, `Result<U64, ReserveError>`, `<=` (front-end-only) |
| `library/io` | PASS | FAIL | Declares dependency without `Syllog.lock`; uses `pub struct IoCapability`, `Result<U64, IoError>`, `>` (front-end-only) |
| `library/async` | PASS | FAIL | Declares dependency without `Syllog.lock`; uses `pub struct TaskCapability`, `pub async fn ready` (front-end-only) |
| `library/provider` | PASS | FAIL | Declares dependency without `Syllog.lock`; uses `pub struct ProviderCapability`, `String`, `Result<String, ProviderError>` (front-end-only) |

## 3. Verification

- `cargo test -p syllog-spec-tests`: 10/10 passed (confirms all 5 stdlib packages pass front-end package compilation).
- `syllog check library/<name>`: accurately rejects non-executable constructs and missing lockfiles instead of silently miscompiling.
