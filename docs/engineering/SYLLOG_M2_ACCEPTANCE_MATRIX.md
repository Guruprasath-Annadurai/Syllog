# Syllog M2 Acceptance Matrix

**Directive:** `SYLLOG-M0-M1-INTEGRATION-M2-MEGA-01`
**Milestone:** M2 — Developer Ecosystem
**Branch:** `antigravity/syllog-m2-developer-ecosystem-mega01`
**Authority Baseline:** `main` (`786bca705e6acaf188bd179410902402e828efce`)

| ID | Requirement | Implementation Evidence | Verification | Status |
|---|---|---|---|---|
| M2.1 | Canonical package-aware compilation authority | `crates/syllog-workspace/src/lib.rs` (`compile_path`, `compile_project_target`, `target_watched_files`, `target_fingerprint`) | `DEV-01`–`DEV-10` in `crates/syllog-workspace/tests/dev_contracts.rs` | PASS |
| M2.2 | CLI delegation to canonical workspace authority | `crates/syllog-cli/src/main.rs`, `commands/mod.rs`, `commands/test.rs` | `cargo test -p syllog-cli` (`reference_apps`, `dev`) | PASS |
| M2.3 | Truthful live dev server (`Building -> Diagnostics -> Ready`) | `crates/syllog-dev-server/src/lib.rs`, `commands/dev.rs` | `cargo test -p syllog-dev-server` | PASS |
| M2.4 | Locked dependency & archive verification | `syllog_workspace::load_locked_dependency_sources`, `validate_lock_graph`, `verify_locked_archive` | `DEV-05`, `tampered_locked_dependency_is_rejected` | PASS |
| M2.5 | Deterministic, AST-validated, comment-preserving formatter | `crates/syllog-fmt/src/lib.rs`, `syllog fmt [--check]` | `cargo test -p syllog-fmt` (3/3) | PASS |
| M2.6 | Stdio LSP server with UTF-8/UTF-16 positions & cancellation | `crates/syllog-lsp/src/lib.rs`, `syllog lsp` | `cargo test -p syllog-lsp` | PASS |
| M2.7 | VS Code extension (syntax, config, LSP client; no logo/publish) | `editors/vscode/` (`package.json`, `src/extension.js`, `syntaxes/syllog.tmLanguage.json`) | `node -c editors/vscode/src/extension.js` + JSON validation | PASS |
| M2.8 | Truthful stdlib qualification (front-end vs executable) | `docs/engineering/SYLLOG_M2_STDLIB_QUALIFICATION.md` | `syllog-spec-tests` (10/10) + `syllog check library/*` | PASS |
| M2.9 | Developer simplicity guide with runnable examples | `docs/guides/README.md` | Verified against `examples/app01_compute`–`app03_packaged` | PASS |
| M2.10 | Three real reference applications | `examples/app01_compute`, `app02_decision`, `app03_packaged` | `crates/syllog-cli/tests/reference_apps.rs` | PASS |
| M2.11 | Security regression & dependency tamper rejection | `tampered_locked_dependency_is_rejected`, zero `deny.toml` suppressions | `cargo deny check` + `reference_apps` | PASS |
| M2.12 | Measured VM performance baselines | `docs/engineering/SYLLOG_M2_PERFORMANCE_REPORT.md` | Measured on Linux x86_64 Xeon 2.30GHz | PASS |
| M2.13 | Canonical local CI (`scripts/ci.sh`) | `bash scripts/ci.sh` | Exited `0` (`advisories ok, bans ok, licenses ok, sources ok`) | PASS |
| M2.14 | 3-OS Hosted CI verification | GitHub Actions Run `47642900469` (`ubuntu-latest`, `windows-latest`, `macos-latest`) | 3/3 `success` (`146061106082`, `146061106083`, `146061105824`) | PASS |
| M2.15 | Independent IQ handoff | `docs/engineering/SYLLOG_M2_INDEPENDENT_REVIEW_HANDOFF.md` | PR #11 (`antigravity/syllog-m2-developer-ecosystem-mega01`) | READY_FOR_IQ |
