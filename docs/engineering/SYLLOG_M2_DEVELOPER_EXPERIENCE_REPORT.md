# Syllog M2 Developer Experience Report

## 1. Documentation & Onboarding

`docs/guides/README.md` provides a concise, verified developer guide covering:
- Building `syllog` from source (`cargo build -p syllog-cli`)
- Standalone `.syl` execution (`check`, `run`, `build`)
- Multi-module packages (`Syllog.toml`, `module`, `pub`, `use`)
- Enums and pattern matching (`RiskTier`)
- Locked dependencies (`Syllog.lock`, `vendor/` / `.syllog/cache/`)
- Formatter (`syllog fmt`), live dev server (`syllog dev`), LSP (`syllog lsp`), and VS Code (`editors/vscode/`)
- Exact diagnostic troubleshooting (`SYL2002`, `SYL3101`, `SYL3003`, `Syllog.lock`)

## 2. Friction Identified & Fixed During M2

- `syllog test` previously omitted `load_locked_dependency_sources` when `has_dependencies` was true; fixed in `crates/syllog-cli/src/commands/test.rs` so `syllog test` works seamlessly on dependency-bearing packages like `examples/app03_packaged/`.
