# Syllog M2 Authoritative Acceptance Matrix (21 Gate Families)

**Directive:** `SYLLOG-ANTIGRAVITY-M2-UNIFIED-RECOVERY-ULTRA-01` (Founder Decision `SYLLOG-FD-003`)
**Branch:** `antigravity/syllog-m2-developer-ecosystem-mega01`
**Authority Baseline:** `main` (`786bca705e6acaf188bd179410902402e828efce`) -> `5dcd69fb74cd8a6971454185cbc9f5f09064c125`

| Gate | Requirement | Implementation & Verification Evidence | Disposition |
|---|---|---|---|
| `M2-G01` | Verified M0/M1 closure and provenance | PR #7 (`5100e44`), PR #10 (`786bca7`), CI `47639609934` & `47640534493` | `INDEPENDENTLY_QUALIFIED` |
| `M2-G02` | Canonical compilation authority | `crates/syllog-workspace/src/lib.rs` shared by CLI, dev-server, LSP | `LOCAL_TEST_PASS` |
| `M2-G03` | `DEV-01` through `DEV-10` | `crates/syllog-workspace/tests/dev_contracts.rs`, `incremental_and_security.rs` | `LOCAL_TEST_PASS` |
| `M2-G04` | Dependency resolution and integrity | `validate_lock_graph`, `verify_locked_archive`, `locked_dependency_archive_paths`, `dependency_invalidation.rs` | `LOCAL_TEST_PASS` |
| `M2-G05` | Lock/cache/vendor reproducibility | `examples/app03_packaged/Syllog.lock`, `vendor/`, `.syllog/cache` + `DEP-INV-01`..`DEP-INV-10` | `LOCAL_TEST_PASS` |
| `M2-G06` | Offline package builds | `examples/app03_packaged` (`syllog check/build/run/test` offline) | `LOCAL_TEST_PASS` |
| `M2-G07` | Formatter correctness and idempotence (`FMT-01`..`FMT-12`) | `syllog-fmt` normalized AST equivalence, 24-case corpus, `formatter_cli.rs`, template drift fixed, `vendor/` excluded | `LOCAL_TEST_PASS` |
| `M2-G08` | Language-server protocol correctness (`LSP-01`..`LSP-16`, `CANCEL-01`..`CANCEL-12`) | Concurrent `syllog-lsp` (`std::thread::scope`, bounded queue/workers, `CancellationToken`, checkpoints, version snapshots, `didClose` clear), `lsp_protocol.rs` (2/2), `cancellation.rs` (3/3) | `LOCAL_TEST_PASS` |
| `M2-G09` | Editor integration (`EXT-01`..`EXT-15`, `HOST-01`..`HOST-15`) | `editors/vscode/src/extension.js` (`ProcessExecution`, `isTrusted`, `inspect()` workspace-config isolation, `syncOpenDocuments`, cancel forwarding) + Node suite (`extension.test.js`) + Real VS Code 1.149.0 ARM64 Extension Host (`HOST-01`..`HOST-11` PASS, `VSCODE_EXIT=0`) | `LOCAL_TEST_PASS` |
| `M2-G10` | Incremental rebuild correctness | Transitive module dependency graph + dependency archive watching in `syllog-workspace` (`DEP-INV-01`..`DEP-INV-10`) | `LOCAL_TEST_PASS` |
| `M2-G11` | Cross-file diagnostic accuracy | `DEV-04`, `DEV-09`, `LSP-04`, `LSP-15` | `LOCAL_TEST_PASS` |
| `M2-G12` | Truthful runtime lifecycle events | `syllog-dev-server` (`Building -> Diagnostics -> Ready`, `current_artifacts` cleared on failure, no fake restarts) | `LOCAL_TEST_PASS` |
| `M2-G13` | Executable standard library (`SL-01`..`SL-17`) | `library/core` & `library/scalar` Wasm-executable (`stdlib_contracts.rs` 4/4); `alloc`/`io`/`async`/`provider` frontend-only with `RFC-A`..`RFC-D` (`0003`..`0006`) + `SYLLOG_M2_RFC_DECISION_BRIEF.md` | `PARTIAL` (awaiting Founder RFC Decision) |
| `M2-G14` | Three reference applications | `app01_compute` (`25`, 496B, 1 test), `app02_decision` (`2`, 769B, 1 test), `app03_packaged` (`20`, 1635B, 2 tests, consumes `syllog-core`) | `LOCAL_TEST_PASS` |
| `M2-G15` | Clean installation and learning | `cargo install --path crates/syllog-cli --locked` on Mac `rustc 1.88.0` (`new`, `check`, `fmt --check`, `build`, `run`, `test`, `inspect`, `dev --once`, `lsp`, `app03_packaged` all PASS) | `LOCAL_TEST_PASS` |
| `M2-G16` | Security and authority regression | `ProcessExecution`, `isTrusted`, `inspect()` config isolation, tamper/delete/cache invalidation; `cargo deny check` blocked on `serde_json 1.0.151` advisory (`>=1.0.157` requires online `cargo update -p serde_json`) | `PARTIAL` (`serde_json` lock update requires outbound crates.io) |
| `M2-G17` | Performance and resource evidence | 5-trial release benchmarks + `ru_maxrss` on Apple M4 (`SYLLOG_M2_PERFORMANCE_REPORT.md`) | `LOCAL_TEST_PASS` |
| `M2-G18` | M0/M1 conformance preservation | `syllog-spec-tests`, `SEC-01`–`SEC-10`, `RT-01`–`RT-08`, `NET-01`–`NET-06`, `ARITH`, `AGG`, `DISC` | `LOCAL_TEST_PASS` |
| `M2-G19` | Pinned local canonical verification | `cargo fmt --check`, `clippy -- -D warnings`, `test`, `build`, `extension.test.js` PASS; `cargo deny check` pending `serde_json` update | `PARTIAL` |
| `M2-G20` | Exact-candidate three-platform CI | Pending push to `antigravity/syllog-m2-developer-ecosystem-mega01` (blocked in sandbox by TLS cert trust) | `BLOCKED` |
| `M2-G21` | Independent qualification | Handoff in `SYLLOG_M2_INDEPENDENT_REVIEW_HANDOFF.md` | `BLOCKED` (awaiting external IQ) |
