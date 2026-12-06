# Syllog M2 Formatter Report

## 1. Implementation (`crates/syllog-fmt`)

`crates/syllog-fmt/src/lib.rs` provides `format_source`:

- **AST-validated**: parses input via `syllog-parser` before formatting and refuses to rewrite invalid syntax.
- **Comment-preserving & Unicode-safe**: preserves line/block comments and UTF-8 string literals/identifiers without byte-offset corruption.
- **Deterministic & Idempotent**: formatting an already-formatted file produces identical output (`format(format(x)) == format(x)`).

## 2. CLI Integration

`syllog fmt [<path>...] [--check]` is wired in `crates/syllog-cli/src/main.rs`:
- `syllog fmt <path>`: formats `.syl` files in place.
- `syllog fmt --check <path>`: exits non-zero if any `.syl` file would be reformatted (verified in CI and `reference_apps.rs`).

## 3. Verification

- `cargo test -p syllog-fmt`: 3/3 tests passed.
- `syllog fmt --check` passes on all 3 reference applications (`examples/app01_compute`, `app02_decision`, `app03_packaged`).
