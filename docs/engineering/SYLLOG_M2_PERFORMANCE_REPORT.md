# Syllog M2 Performance & Resource Evidence Report

## 1. Measurement Environment

- **Host OS**: `Linux devbox 6.18.65 #1-NixOS SMP PREEMPT_DYNAMIC @1795419406 x86_64 GNU/Linux`
- **CPU**: `Intel(R) Xeon(R) CPU @ 2.30GHz` (2 vCPUs)
- **Method**: 5 trials per operation via Python `time.perf_counter()` + `resource.getrusage(RUSAGE_CHILDREN).ru_maxrss`

## 2. Release Binary Baselines (`cargo install --path crates/syllog-cli --locked`, `syllog 0.1.0`)

| Application | `check` (med / max) | `build` (med / max, `.wasm` bytes) | `run` (med / max) | `test` (med / max) | `fmt --check` (med / max) |
|---|---|---|---|---|---|
| `examples/app01_compute` | `5.43 / 5.73 ms` | `5.69 / 5.87 ms` (`496 B`) | `8.63 / 8.83 ms` | `7.94 / 8.03 ms` | `4.31 / 4.64 ms` |
| `examples/app02_decision` | `6.31 / 6.57 ms` | `6.14 / 6.62 ms` (`769 B`) | `9.51 / 10.35 ms` | `10.21 / 14.84 ms` | `4.86 / 5.40 ms` |
| `examples/app03_packaged` | `7.05 / 7.61 ms` | `7.59 / 8.20 ms` (`1635 B`) | `14.99 / 15.14 ms` | `21.96 / 28.48 ms` | `4.42 / 4.63 ms` |

- **Peak child RSS (`ru_maxrss`)**: `14,528 KB` (~14.2 MiB)

## 3. Debug Binary Baselines (`./target/debug/syllog`, single-trial)

- `syllog check examples/app01_compute`: `13.42 ms` cold / `12.31 ms` warm
- `syllog build examples/app01_compute`: `13.22 ms` (`496 B` `.wasm`)
- `syllog run examples/app01_compute`: `63.50 ms`
- `syllog test` (`examples/app01_compute`): `61.69 ms`
- `syllog fmt --check`: `10.50 ms`
- `syllog lsp` (`initialize` + `shutdown` + `exit`): `6.69 ms` (exit `0`)

> Note: These measurements characterize small 0.1 reference applications and CLI startup latency; they do not claim large-scale AI workload throughput.
