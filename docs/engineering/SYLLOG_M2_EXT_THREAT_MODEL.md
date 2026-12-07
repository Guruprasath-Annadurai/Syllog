# Syllog M2-EXT Threat Model

**Status:** Draft Security Specification (`SYLLOG-FD-004`)
**Note:** No system can claim absence of all vulnerabilities; this register defines mandatory fail-closed invariants and negative test requirements.

| Threat | Trust Boundary | Affected Component | Security Invariant & Mitigation | Negative Test / Residual Risk |
|---|---|---|---|---|
| Malformed source / parser DoS | Untrusted `.syl` -> Compiler | `syllog-parser`, `syllog-lsp` | `MAX_SOURCE_BYTES = 1 MiB`, `MAX_SOURCE_FILES = 1024`, bounded recursion | `bounds_and_package_ecosystem_security_contracts` / Residual: pathological ASTs |
| Malicious packages / archive tamper | Untrusted `vendor/`/`.syllog/cache` -> Workspace | `syllog-package`, `syllog-workspace` | SHA-256 checksum, path-traversal rejection, `target_fingerprint` invalidation | `dependency_invalidation.rs`, `resolution.rs` |
| Malformed MIR | Frontend/Optimizer -> Verifier | `syllog-ir::verify` | Fail-closed independent MIR verifier before Interpreter/Wasm | `AGX-18`, `crates/syllog-ir/tests/verification.rs` |
| Generic instantiation explosion | Type/Mono -> Layout | `syllog-compiler` | `MAX_MONO_INSTANTIATIONS = 1024`, `MAX_TYPE_DEPTH = 16` | `AGX-19` / Residual: compile-time CPU within limits |
| Layout / index / ptr+len overflow | Guest/Compiler -> Layout/ABI | `syllog-compiler`, `syllog-runtime` | `checked_add`/`checked_mul` everywhere; fail `SYL9002` / trap | `AGX-19`, `COL-11`, `IOX-08` |
| Uninitialized / use-after-move / aliasing / double-drop | Guest -> MIR Verifier | `syllog-ir::verify` | Per-component init lattice, loan conflict check, zeroed padding | `AGX-13`..`AGX-18` |
| Memory / collection / task exhaustion | Guest -> Sandbox/Interpreter | `syllog-runtime`, `syllog-interpreter` | Cumulative `max_memory_bytes`, `MAX_TASKS = 64`, shared fuel/step budget | `COL-04`, `COL-12`, `COL-13`, `ASYX-08`..`10` |
| Capability forgery / cross-instance leak | Guest -> Host ABI | `syllog-runtime::CapabilityTable` | Opaque runtime-issued `u64` handles bound to `instance_id` | `IOX-03`, `IOX-04`, `IOX-19` |
| Host-call ptr / quota bypass | Guest Wasm -> Host `io_read`/`io_write` | `syllog-runtime` | Bounds check `ptr + len <= mem.len()`, per-op & cumulative quotas, no reentrancy | `IOX-07`..`IOX-12`, `IOX-15` |
| Async double-poll / cancellation race / leaks | Guest/Scheduler -> Frame | `syllog-interpreter`, `syllog-codegen-wasm` | Trap on poll after completion, reverse-order local drops on cancel | `ASYX-11`..`ASYX-15` |
| Untrusted editor config / LSP JSON DoS | Workspace/Client -> Extension/LSP | `editors/vscode`, `syllog-lsp` | `isTrusted`, `inspect()` ignores workspace `executablePath`, `serde_json 1.0.157` | `extension.test.js`, `host.suite.js`, `sec_ext_07_08` |
| Diagnostic confidentiality | Compiler/Runtime -> User | `syllog-cli`, `syllog-lsp` | Never expand env secrets (`inspect_commands_are_stable_and_never_expand_environment_secrets`) | `IOX-17` |
