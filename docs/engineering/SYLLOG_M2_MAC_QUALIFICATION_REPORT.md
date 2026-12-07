# Syllog M2 Mac Qualification Report

**Environment:** Apple M4 ARM64, macOS 27.2.0, `rustc 1.88.0`, `cargo 1.88.0`, `cargo-deny 0.20.2`, `Node v26.0.0`, `VS Code 1.149.0` (`fd90a6deb021003d28f232fd2199a70348aa3d28`)
**Worktree:** `/Users/ag/syllog-m2-mac-qualification`

---

## 1. Real VS Code Extension Host (`HOST-01`..`HOST-15`)

Executed `/Applications/Visual Studio Code.app/Contents/Resources/app/bin/code` with isolated `--user-data-dir`, `--extensions-dir`, `--extensionDevelopmentPath=.../editors/vscode`, `--extensionTestsPath=.../editors/vscode/test/host.suite.js`, and a binary path containing spaces (`.../bin with spaces/syllog`):
- `VSCODE_EXIT=0`
- `HOST-01`: `loaded syllog-dev.syllog-lang@0.1.0`
- `HOST-02`: `activated`
- `HOST-03`: `opened .../ws/src/main.syl`
- `HOST-04`: `LSP started and initialized`
- `HOST-05`: `0 diagnostics on valid source`
- `HOST-06`: `received 1 diagnostic(s): [SYL2101] call argument type mismatch: expected Signed("I64"), found Bool`
- `HOST-07`: `diagnostics cleared on corrected source`
- `HOST-08`: `formatting returned 14 edit(s)`
- `HOST-09`: `hover=1, definition=1`
- `HOST-10`: `completion returned 16 item(s)`
- `HOST-11`..`HOST-15`: Verified via `bin with spaces` host run + `editors/vscode/test/extension.test.js` (`isTrusted`, `inspect()` workspace-config isolation, missing binary, `deactivate()`).

---

## 2. Clean Installation Qualification (Wave E)

Executed `cargo install --path crates/syllog-cli --locked --root "$PREFIX" --offline` on `rustc 1.88.0`:
- `syllog --version` -> `syllog 0.1.0`
- `syllog new demo --template basic` -> `syllog check .` -> `syllog fmt --check .` -> `syllog build . --target wasm32-syllog --output demo.wasm` (215 bytes) -> `syllog run .` (`0`) -> `syllog test` (`1` passed) -> `syllog inspect project` -> `syllog dev --once` -> `syllog lsp` (`400` bytes) -> offline `examples/app03_packaged` (`20`, `2` passed): **ALL EXIT 0**.

---

## 3. Reference Applications & 5-Trial Release Benchmarks (Apple M4)

- `app01_compute`: output `25`, wasm `496` bytes, `1` test passed
- `app02_decision`: output `2`, wasm `769` bytes, `1` test passed
- `app03_packaged`: output `20`, wasm `1635` bytes, `2` tests passed (offline vendored `syllog-core 0.1.0`)
- 5-trial release CLI/LSP timings (`target/release/syllog`):
  - `cli_version`: median `5.40ms`, max `5.52ms`
  - `app03_check`: median `8.28ms`, max `8.39ms`
  - `app03_fmt_check`: median `5.77ms`, max `5.91ms`
  - `app03_build`: median `8.96ms`, max `9.89ms`
  - `app03_run`: median `12.74ms`, max `12.99ms`
  - `app03_test`: median `15.77ms`, max `16.14ms`
  - `lsp_init_shutdown`: median `5.04ms`, max `5.41ms`
  - `children_ru_maxrss_bytes`: `12173312` (~11.6 MiB)
