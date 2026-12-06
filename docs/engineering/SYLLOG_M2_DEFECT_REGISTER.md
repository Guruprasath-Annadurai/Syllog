# Syllog M2 Defect Register

| ID | Discovery Context | Description | Resolution | Verification |
|---|---|---|---|---|
| M2-DEF-01 | `examples/app03_packaged` (`syllog test`) | `crates/syllog-cli/src/commands/test.rs` checked `has_dependencies` but did not load locked dependency sources via `syllog_workspace::load_locked_dependency_sources`, causing `SYL2401: unknown imported module` during `syllog test`. | Added `load_locked_dependency_sources(&project)` in `discover_target_tests` (`crates/syllog-cli/src/commands/test.rs`). | `cargo test -p syllog-cli --test reference_apps` (`2/2` passed). |
| M2-DEF-02 | `library/*` audit (M2.8) | `library/core` uses `<=` and `>=` (`SYL3101`), and `library/alloc`, `io`, `async`, `provider` use front-end-only `struct`/`Result`/`async`/`String` without `Syllog.lock`. | Documented truthfully in `docs/engineering/SYLLOG_M2_STDLIB_QUALIFICATION.md` without expanding the locked 0.1 executable profile. | `syllog-spec-tests` (`10/10` passed) + `syllog check library/*` observed. |
