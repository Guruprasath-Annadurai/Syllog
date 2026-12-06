# Syllog 0.1 Developer Guide

> Authoritative guide for the Syllog 0.1 executable language core and M2 developer ecosystem. Every command and code snippet in this guide is verified against the current toolchain (`syllog`).

## 1. Prerequisites & Building the Toolchain

Syllog is currently built from source with the pinned Rust toolchain (`1.88.0`):

```bash
cargo build -p syllog-cli
```

The CLI binary is produced at `target/debug/syllog` (or `target/release/syllog` with `--release`).

## 2. Your First Standalone Program

Create `hello.syl`:

```syllog
fn main() -> I64 {
    40 + 2
}
```

Check and run it:

```bash
syllog check hello.syl
syllog run hello.syl
# Output: 42
```

Compile to standalone WebAssembly:

```bash
syllog build hello.syl --output hello.wasm
```

## 3. Creating a Multi-Module Package

A Syllog package uses a `Syllog.toml` manifest at its root. See `examples/app01_compute/`:

```toml
[package]
name = "app01_compute"
version = "0.1.0"
edition = "2026"

[[targets]]
name = "app"
kind = "bin"
path = "src/main.syl"

[dependencies]

[capabilities]
profile = "none"
network = []
environment = []
max_memory_bytes = 65536
```

`src/math.syl`:

```syllog
module math;

pub fn square(n: I64) -> I64 {
    n * n
}

pub fn sum_squares(a: I64, b: I64) -> I64 {
    square(a) + square(b)
}
```

`src/main.syl`:

```syllog
module main;

use math::sum_squares;

fn main() -> I64 {
    sum_squares(3, 4)
}

#[test]
fn test_sum_squares() -> Bool {
    sum_squares(3, 4) == 25
}
```

Run checks, execution, and unit tests:

```bash
syllog check examples/app01_compute
syllog run examples/app01_compute
# Output: 25
(cd examples/app01_compute && syllog test)
# Output:
# test_sum_squares ... passed
# test result: ok. 1 tests
```

## 4. Enums and Pattern Matching

Syllog 0.1 supports payload-free `enum` declarations and exhaustive `match` expressions (`examples/app02_decision/`):

```syllog
module rules;

pub enum RiskTier {
    low,
    medium,
    high,
}

pub fn classify_score(score: I64) -> RiskTier {
    match score < 50 {
        true => RiskTier::high,
        false => match score < 80 {
            true => RiskTier::medium,
            false => RiskTier::low,
        },
    }
}
```

When importing an enum across modules, import both the type and any functions you call:

```syllog
use rules::RiskTier;
use rules::classify_score;
```

## 5. Locked Dependencies & Offline Verification

Packages declaring `[dependencies]` in `Syllog.toml` require a valid `Syllog.lock` and verified SHA-256 package archives in `.syllog/cache/` or `vendor/` (`examples/app03_packaged/`).

- Missing `Syllog.lock`, version mismatches, or tampered `.syllog-package` archives are rejected before compilation.
- `syllog check`, `syllog build`, `syllog run`, and `syllog test` all resolve locked dependencies through `syllog-workspace`.

## 6. Formatting, Dev Server, and Editor Integration

### Formatter (`syllog fmt`)

```bash
syllog fmt examples/app01_compute/src
syllog fmt --check examples/app01_compute/src
```

### Live Dev Server (`syllog dev`)

```bash
syllog dev examples/app01_compute
```

Watches `Syllog.toml`, `Syllog.lock`, and target `.syl` sources, emitting truthful `Building -> Diagnostics -> Ready` events.

### Language Server (`syllog lsp`) & VS Code Extension

`syllog lsp` implements LSP over stdio (`initialize`, `publishDiagnostics`, `hover`, `definition`, `documentSymbol`, `workspace/symbol`, `completion`, `formatting`, `$/cancelRequest`).

The VS Code extension source lives in `editors/vscode/` and connects directly to `syllog lsp`.

## 7. Troubleshooting

- **`error[SYL2002]: unknown type '...'`**: Import the type (`use module_name::TypeName;`) in addition to functions that return it.
- **`error[SYL3101]` / `error[SYL3003]`**: The construct is valid in the front-end parser/type-checker but outside the Syllog 0.1 executable subset (for example, `<=`, `>=`, `struct`, `Result<T, E>`, or `async fn`). See `docs/syllog-0.1-executable-profile.md`.
- **`dependencies require a valid Syllog.lock`**: Ensure `Syllog.lock` and its verified `.syllog/cache` or `vendor/` archives are present when `[dependencies]` is non-empty.
