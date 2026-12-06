# Syllog VS Code Extension (Local Development)

Provides `.syl` syntax highlighting, bracket matching, code folding, formatting (`syllog fmt`), diagnostics, hover, go-to-definition, and project commands (`syllog check`, `syllog run`, `syllog test`) via `syllog lsp`.

> **Note:** This is a locally qualified development extension. No marketplace publication or official brand logo assets are included.

## Local Installation

1. Ensure `syllog` is installed on your `PATH` (e.g. `cargo install --path crates/syllog-cli`).
2. Symlink or copy `editors/vscode` into `~/.vscode/extensions/syllog-lang-0.1.0`, or launch VS Code with `--extensionDevelopmentPath=./editors/vscode`.
