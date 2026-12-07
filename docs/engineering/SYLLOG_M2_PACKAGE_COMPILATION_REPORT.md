# Syllog M2 Package Compilation Report

## 1. Canonical Authority (`syllog-workspace`)

`crates/syllog-workspace/src/lib.rs` unifies standalone file compilation and package/target compilation:

- `compile_path` / `compile_path_with_overrides`: resolves standalone `.syl` files or discovers the enclosing `Syllog.toml` project and compiles the primary target.
- `compile_project_target` / `compile_project_target_with_overrides`: collects all `.syl` sources for a specific target while excluding other `[[targets]]` entry files to preserve multi-target isolation.
- `target_watched_files` & `target_fingerprint`: deterministic SHA-256 fingerprinting over target `.syl` sources, `Syllog.toml`, and `Syllog.lock`.

## 2. CLI Integration (`syllog-cli`)

- `syllog check`, `syllog build`, `syllog run`, and `syllog test` all resolve locked dependencies through `syllog-workspace`.
- During M2 reference application verification (`app03_packaged`), a gap was identified and fixed in `crates/syllog-cli/src/commands/test.rs`: `discover_target_tests` now invokes `syllog_workspace::load_locked_dependency_sources(&project)` so `syllog test` supports locked dependencies identically to `syllog check` and `syllog run`.

## 3. Contract Coverage

`crates/syllog-workspace/tests/dev_contracts.rs` (`DEV-01`–`DEV-10`) and `crates/syllog-cli/tests/reference_apps.rs` verify standalone files, multi-file `pub` imports, cross-file diagnostics, error recovery, multi-target isolation, and locked dependency resolution.
