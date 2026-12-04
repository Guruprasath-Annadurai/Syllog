# Syllog Security Remediation Report — SYLLOG-OMEGA-WIN-02

**Workstream:** `opencode/syllog-omega-win-02-security` (continued under `SYLLOG-ANTIGRAVITY-TAKEOVER-01`)

**Baseline commit:** `1a6fe3074d6545abe367997a9ef05ed468d00512` (tree `9173d8c9c3566f8375a35bb1a92b14f0236e8f8b`)

**Pinned toolchain:** Rust `1.88.0 (6b00bc388 2025-06-23)`, `cargo-deny 0.20.2`

**Pull request:** <https://github.com/Guruprasath-Annadurai/Syllog/pull/5> (draft)

**Date:** 2026-12-04

## 1. Objective and scope

Remediate all 18 RustSec advisory failures and 1 yanked-package warning in the
Syllog workspace lockfile using the smallest compatible secure updates under
pinned Rust `1.88.0`, qualify every upgraded cryptographic, runtime, and
network-transport boundary, harden registry/provider HTTP URL and credential
boundaries discovered during qualification, preserve existing compiler/runtime
contracts, and introduce zero advisory suppressions.

## 2. Reproduced baseline findings

Running `cargo deny check` (`cargo-deny 0.20.2`) against untouched `main` at
`1a6fe3074d6545abe367997a9ef05ed468d00512` exited `1` with
`advisories FAILED, bans ok, licenses ok, sources ok`:

| # | Advisory ID | Locked baseline package | Patched requirement | Remediated locked version |
| --- | --- | --- | --- | --- |
| 1 | `RUSTSEC-2026-0620` | `curve25519-dalek 4.1.3` | `>=5.1.0` | `5.1.0` (via `ed25519-dalek 3.0.0`) |
| 2 | `RUSTSEC-2026-0285` | `rustls 0.23.43` | `>=0.23.45` | `0.23.46` |
| 3 | `RUSTSEC-2026-0346` | `rustls 0.23.43` | `>=0.23.46` | `0.23.46` |
| 4 | `RUSTSEC-2026-0348` | `rustls 0.23.43` | `>=0.23.46` | `0.23.46` |
| 5 | `RUSTSEC-2026-0349` | `rustls 0.23.43` | `>=0.23.46` | `0.23.46` |
| 6 | `RUSTSEC-2026-0382` | `rustls-webpki 0.103.13` | `>=0.103.16, <0.104.0-alpha.1` | `0.103.16` |
| 7 | `RUSTSEC-2026-0386` | `tokio 1.53.1` | `>=1.53.3` | `1.53.3` |
| 8 | `RUSTSEC-2026-0592` | `url 2.5.8` | `>=2.5.9` | `2.5.9` |
| 9 | `RUSTSEC-2026-0269` | `wasmtime 36.0.13` | `>=36.0.14, <37.0.0` | `36.0.21` |
| 10 | `RUSTSEC-2026-0316` | `wasmtime 36.0.13` | `>=36.0.16, <37.0.0` | `36.0.21` |
| 11 | `RUSTSEC-2026-0363` | `wasmtime 36.0.13` | `>=36.0.18, <37.0.0` | `36.0.21` |
| 12 | `RUSTSEC-2026-0379` | `wasmtime 36.0.13` | `>=36.0.19, <37.0.0` | `36.0.21` |
| 13 | `RUSTSEC-2026-0380` | `wasmtime 36.0.13` | `>=36.0.19, <37.0.0` | `36.0.21` |
| 14 | `RUSTSEC-2026-0424` | `wasmtime 36.0.13` | `>=36.0.20, <37.0.0` | `36.0.21` |
| 15 | `RUSTSEC-2026-0566` | `wasmtime 36.0.13` | `>=36.0.21, <37.0.0` | `36.0.21` |
| 16 | `RUSTSEC-2026-0569` | `wasmtime 36.0.13` | `>=36.0.21, <37.0.0` | `36.0.21` |
| 17 | `RUSTSEC-2026-0571` | `wasmtime 36.0.13` | `>=36.0.21, <37.0.0` | `36.0.21` |
| 18 | `RUSTSEC-2026-0381` | `webpki-roots 1.0.9` | `>=1.0.10` | `1.0.10` |

Additionally, `pin-project-lite 0.2.17` emitted `warning[yanked]` on baseline and
was updated to `0.2.19`.

## 3. Remediation and transport hardening

1. **Manifest change (`Cargo.toml`):** Only `ed25519-dalek` changed in
   `[workspace.dependencies]` (`"2.2"` -> `"3.0"`), required because
   `ed25519-dalek 2.2.0` depended on `curve25519-dalek ^4` (`4.1.3`), whereas
   `ed25519-dalek 3.0.0` moves to `curve25519-dalek 5.1.0` while remaining
   compatible with Rust `1.88.0`.
2. **Lockfile updates (`Cargo.lock`):** Updated only the affected dependency
   subtrees to their smallest patched versions (`curve25519-dalek 5.1.0`,
   `ed25519-dalek 3.0.0`, `rustls 0.23.46`, `rustls-webpki 0.103.16`,
   `webpki-roots 1.0.10`, `tokio 1.53.3`, `url 2.5.9`, `wasmtime 36.0.21`,
   `pin-project-lite 0.2.19`), with `Cargo.lock` SHA-256
   `9898ad147c8020dad102f9a67131ba8520be4a1d4ddc01856a7b47c9a0014bf6`.
3. **Policy preservation (`deny.toml`, `rust-toolchain.toml`):** Neither file was
   modified. `ignore = []` remains empty, `unsafe_code = "forbid"` remains
   enforced across the workspace, and Rust `1.88.0` remains pinned.
4. **Transport URL & credential hardening (`crates/syllog-registry-client/src/transport.rs`,
   `crates/syllog-proxy/src/http_transport.rs`):**
   - Disabled HTTP redirect following in `HttpRegistryClient`
     (`reqwest::redirect::Policy::none()`), matching `HttpSseTransport`, so
     archive downloads and publications reject redirects rather than contacting
     redirect targets.
   - Validated non-empty bearer credentials and marked `Authorization: Bearer ...`
     `HeaderValue` instances with `set_sensitive(true)` at `HttpRegistryClient`
     construction without echoing secret bytes in error messages.
   - Tightened URL scheme and loopback checks in both `HttpRegistryClient::new`
     and `HttpSseTransport::new` to require `https` or loopback `http`
     (`localhost`, `127.0.0.1`, `::1`, `[::1]`), closing non-HTTP loopback scheme
     acceptance (such as `ftp://127.0.0.1`) while supporting bracketed IPv6
     loopback URLs under `url 2.5.9`.

## 4. Qualification test suites

### 4.1 Cryptographic & registry package contracts (`SEC-01`..`SEC-10`)

Implemented in `crates/syllog-registry-client/tests/security_qualification.rs`:

| ID | Contract | Result |
| --- | --- | --- |
| `SEC-01` | Valid Ed25519 signature verification and package publication/download succeed | `LOCAL_TEST_PASS` |
| `SEC-02` | Bit-flipped Ed25519 signature is rejected with `InvalidSignature` | `LOCAL_TEST_PASS` |
| `SEC-03` | Modified archive payload after signing is rejected with `ChecksumMismatch` | `LOCAL_TEST_PASS` |
| `SEC-04` | Wrong authorized publisher public key is rejected with `InvalidSignature` | `LOCAL_TEST_PASS` |
| `SEC-05` | Empty, 63-byte, and 65-byte malformed signatures fail closed | `LOCAL_TEST_PASS` |
| `SEC-06` | Canonical archive encoding and SHA-256 content addressing are deterministic | `LOCAL_TEST_PASS` |
| `SEC-07` | Namespace authorization rejects unauthorized keys and cross-namespace packages | `LOCAL_TEST_PASS` |
| `SEC-08` | Anti-replay protection rejects reused publisher nonces | `LOCAL_TEST_PASS` |
| `SEC-09` | Immutable package versions reject duplicate version publications | `LOCAL_TEST_PASS` |
| `SEC-10` | Pre-upgrade (`ed25519-dalek 2.2.0`) signed fixture (`fixtures/pre_upgrade_signed_publish.json`) decodes, verifies, publishes, and downloads identically under `ed25519-dalek 3.0.0` | `LOCAL_TEST_PASS` |

### 4.2 Wasmtime sandbox & backend equivalence contracts (`RT-01`..`RT-08`)

Implemented in `crates/syllog-runtime/tests/runtime_qualification.rs` and
`crates/syllog-codegen-wasm/tests/runtime_consistency.rs`:

| ID | Contract | Result |
| --- | --- | --- |
| `RT-01` | Valid Wasm module executes deterministically in fresh Wasmtime 36.0.21 store | `LOCAL_TEST_PASS` |
| `RT-02` | Malformed Wasm module bytes fail validation/compilation before instantiation | `LOCAL_TEST_PASS` |
| `RT-03` | Infinite loop terminates with typed `SandboxError::FuelExhausted` | `LOCAL_TEST_PASS` |
| `RT-04` | Oversized initial memory and `memory.grow` return `SandboxError::MemoryLimitExceeded` | `LOCAL_TEST_PASS` |
| `RT-05` | Ungranted host import (`syllog::log_i32`) returns `SandboxError::CapabilityDenied` | `LOCAL_TEST_PASS` |
| `RT-06` | Embedded `syllog.capabilities` manifest denies ungranted effects and admits granted effects | `LOCAL_TEST_PASS` |
| `RT-06b` | Malformed `syllog.capabilities` custom section fails closed (`InvalidCapabilityManifest`) | `LOCAL_TEST_PASS` |
| `RT-07` | Wasm `unreachable` trap propagates as `SandboxError::Execution` without masking | `LOCAL_TEST_PASS` |
| `RT-08` | Reference interpreter (`syllog-interpreter`) and Wasm backend (`syllog-codegen-wasm` + `syllog-runtime`) agree across scalar, call, and enum-match programs | `LOCAL_TEST_PASS` |

### 4.3 Network, TLS, URL, and Tokio deadline contracts (`NET-01`..`NET-06`)

Implemented in `crates/syllog-registry-client/tests/transport_security_qualification.rs`
and `crates/syllog-proxy/src/http_transport.rs`:

| ID | Contract | Result |
| --- | --- | --- |
| `NET-01` | HTTPS client initializes `rustls 0.23.46`, `rustls-webpki 0.103.16`, and `webpki-roots 1.0.10` while redacting credentials in `Debug` | `LOCAL_TEST_PASS` |
| `NET-02` | `url 2.5.9` validation rejects plaintext HTTP on non-loopback domains/IPv4/IPv6 and non-HTTP schemes while permitting loopback (`127.0.0.1`, `localhost`, `[::1]`) and HTTPS | `LOCAL_TEST_PASS` |
| `NET-03` | `url 2.5.9` validation rejects embedded URL credentials, query strings, fragments, and malformed URLs without leaking secrets | `LOCAL_TEST_PASS` |
| `NET-04` | Zero deadlines, empty tokens, and CRLF/invalid HTTP header bytes in bearer credentials fail closed at construction without echoing secrets | `LOCAL_TEST_PASS` |
| `NET-05` | Registry HTTP redirects (`307 Temporary Redirect`) are rejected on both download and publish without contacting redirect targets or forwarding `Authorization` | `LOCAL_TEST_PASS` |
| `NET-06` | `tokio 1.53.3` request deadlines cancel stalled registry transfers cleanly without publishing unverified destination files | `LOCAL_TEST_PASS` |

## 5. Residual security limitations

1. Independent qualification has not yet been performed on this workstream; this
   report records engineering verification only.
2. Live OpenAI and Anthropic smoke tests (`tests/provider-contract/tests/live_providers.rs`)
   remain ignored by default (`2 ignored`) because they require external API
   credentials and paid quota, which are outside zero-budget scope.
3. Wasmtime sandbox limits currently enforce per-invocation fuel, per-memory
   byte caps, deny-by-default host imports, and capability manifests; aggregate
   multi-memory accounting, table element caps, and wall-clock epoch interruption
   remain future M1/M3 runtime hardening items.
4. Package signatures authenticate canonical archive bytes and publisher
   identity, not semantic safety of third-party code; no hosted production
   registry service is deployed yet.
5. The Mac OMEGA-01 candidate (`15bf4dae42b4edc72c5bdaf53757b5e729161eb6`) is not
   present on GitHub and remains unverified (`NO_GO` unchanged until recovered
   and reconciled).
