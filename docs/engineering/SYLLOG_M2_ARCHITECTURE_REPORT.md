# Syllog M2 Architecture Report

## 1. Architectural Principle

M2 establishes a single canonical package-aware compilation authority (`syllog-workspace`) shared across the CLI (`syllog-cli`), live development server (`syllog-dev-server`), and Language Server Protocol implementation (`syllog-lsp`), preserving the locked M0/M1 compiler and Wasm runtime core (`syllog-compiler`, `syllog-ir`, `syllog-codegen-wasm`, `syllog-runtime`) without modifying Syllog 0.1 executable language semantics.

## 2. New Workspace Crates

| Crate | Responsibility | External Crate Additions |
|---|---|---|
| `crates/syllog-workspace` | Canonical compilation, multi-target isolation, SHA-256 fingerprinting, locked dependency & archive verification | None |
| `crates/syllog-fmt` | Deterministic, AST-validated, comment-preserving, Unicode-safe formatter | None |
| `crates/syllog-lsp` | Stdio JSON-RPC 2.0 LSP server (`initialize`, diagnostics, hover, definition, symbols, completion, formatting, `$/cancelRequest`) | None |

## 3. Editor Integration

`editors/vscode/` provides a self-contained VS Code extension (`package.json`, `language-configuration.json`, `syntaxes/syllog.tmLanguage.json`, `src/extension.js`, `README.md`) wired to `syllog lsp`. No unapproved logos or marketplace publication artifacts were introduced.

## 4. Dependency & Supply Chain Discipline

All M2 crates reuse existing workspace dependencies (`anyhow`, `semver`, `serde`, `serde_json`, `sha2`, `tempfile`). `Cargo.lock` (`wasmtime 36.0.24`) and `deny.toml` (`ignore = []`) remain intact with zero new external crates.
