# Syllog M2 Security Report

## 1. Supply Chain & Dependency Integrity

- **Zero new external crates**: `syllog-workspace`, `syllog-fmt`, and `syllog-lsp` introduce zero new third-party dependencies.
- **`Cargo.lock` & `deny.toml`**: `Cargo.lock` (`wasmtime 36.0.24`) and `deny.toml` (`ignore = []`, zero suppressions) remain intact.
- **Offline Lockfile & Archive Verification**: `syllog-workspace` validates `Syllog.lock` format, graph completeness, version constraints, archive path safety, and SHA-256 checksums before compiling any dependency source.

## 2. Runtime & Compiler Boundary Preservation

- M2 introduces no changes to `syllog-runtime` capability enforcement, Wasm sandboxing, or `syllog-compiler` / `syllog-codegen-wasm` M0/M1 security guarantees.
- `syllog-fmt` refuses to rewrite files that fail `syllog-parser` validation.
- `syllog-lsp` operates strictly on in-memory overrides and local workspace files via `syllog-workspace`.

## 3. Regression Tests

- `DEV-05` (`crates/syllog-workspace/tests/dev_contracts.rs`): missing `Syllog.lock` rejected.
- `tampered_locked_dependency_is_rejected` (`crates/syllog-cli/tests/reference_apps.rs`): tampered `.syllog-package` rejected.
