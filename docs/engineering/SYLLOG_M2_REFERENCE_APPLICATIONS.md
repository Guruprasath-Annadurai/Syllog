# Syllog M2 Reference Applications Report

## 1. Overview

Three real, runnable Syllog 0.1 reference applications live under `examples/` and are verified end-to-end by `crates/syllog-cli/tests/reference_apps.rs`:

1. **`examples/app01_compute/`**: Multi-module arithmetic package (`src/math.syl`, `src/main.syl`, `Syllog.toml`).
   - `syllog run`: `25`
   - `syllog test`: `test_sum_squares ... passed` (`1 tests`)
2. **`examples/app02_decision/`**: Payload-free `enum RiskTier` and exhaustive `match` decision rules (`src/rules.syl`, `src/main.syl`, `Syllog.toml`).
   - `syllog run`: `2`
   - `syllog test`: `test_classification ... passed` (`1 tests`)
3. **`examples/app03_packaged/`**: Dependency-aware package (`helpermath = "0.1.0"`) with `Syllog.lock` and verified SHA-256 vendored archive (`vendor/helpermath-0.1.0/.syllog-package`).
   - `syllog run`: `22`
   - `syllog test`: `test_add_scaled ... passed` (`1 tests`)

## 2. Verification Commands

All 3 applications pass `syllog check`, `syllog fmt --check`, `syllog build --output <wasm>`, `syllog run`, and `syllog test` via `cargo test -p syllog-cli --test reference_apps` (2/2 passed, including tamper rejection).
