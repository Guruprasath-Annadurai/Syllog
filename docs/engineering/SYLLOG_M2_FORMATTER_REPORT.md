# Syllog M2 Formatter Report

## 1. Implementation (`crates/syllog-fmt`)

`crates/syllog-fmt/src/lib.rs` provides `format_source`:

- **Normalized AST Equivalence (`FMT-03`)**: parses both original and formatted code with `syllog_parser::parse_syl` and verifies structural JSON AST equivalence after stripping `span` fields.
- **Determinism & Idempotence (`FMT-01`–`FMT-02`)**: `format(format(x)) == format(x)`.
- **Preservation (`FMT-04`–`FMT-06`)**: preserves line/block comments, string literals, and UTF-8 Unicode characters.
- **Safety (`FMT-08`–`FMT-09`)**: rejects invalid syntax with `FormatError::InvalidSyntax` before any write.

## 2. Verification (`FMT-01`–`FMT-12`)

- `crates/syllog-fmt/tests/formatter.rs`: `5/5` passed (including golden grammar fixtures and a 24-program deterministic generated corpus).
- `crates/syllog-cli/tests/formatter_cli.rs`: `1/1` passed (`FMT-07` multi-file formatting, `FMT-09` no partial destructive writes on invalid sibling, `FMT-10` executable semantic parity before & after formatting).
- `syllog fmt --check` passes on `library/core`, `library/scalar`, and all 3 reference applications.
