# Syllog M2 Performance Report

## 1. Measurement Environment

- **Host OS**: `Linux devbox 6.18.65 #1-NixOS SMP PREEMPT_DYNAMIC @1795419406 x86_64 GNU/Linux`
- **CPU**: `Intel(R) Xeon(R) CPU @ 2.30GHz` (2 vCPUs)
- **Binary**: `./target/debug/syllog` (unoptimized debug build)
- **Target**: `examples/app01_compute` (multi-module package)

## 2. Measured Baselines

| Operation | Measured Result |
|---|---|
| `syllog check examples/app01_compute` (cold) | `13.42 ms` |
| `syllog check examples/app01_compute` (warm) | `12.31 ms` |
| `syllog build examples/app01_compute --output app01.wasm` | `13.22 ms` (`496` bytes `.wasm`) |
| `syllog run examples/app01_compute` | `63.50 ms` |
| `syllog test` (in `examples/app01_compute`) | `61.69 ms` |
| `syllog fmt --check examples/app01_compute/src` | `10.50 ms` |
| `syllog lsp` (`initialize` + `shutdown` + `exit`) | `6.69 ms` (exit `0`) |

All sub-commands complete well under 100 ms even in debug builds.
