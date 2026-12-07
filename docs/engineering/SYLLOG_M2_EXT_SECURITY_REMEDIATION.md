# Syllog M2-EXT Supply-Chain Security Remediation

**Directive:** `SYLLOG-M2-EXT-01` (`SEC-EXT-01`..`SEC-EXT-10`)
**Authoritative Commit:** `f9e55ca208352d6b9bb2b99b5c1bda3803e999ab` (`tree 1507f779410f59a2a2c86d155dad0383b5307c7d`)
**Cargo.lock SHA256:** `f6fe84bbe70ff59e8af157e83b6816c69c9ed40e3aac9b8c8fa999e24e8fa975`

---

## 1. Verified RustSec Advisories (`SEC-EXT-01`..`SEC-EXT-06`)

| Advisory ID | Crate | Affected | Patched | Attack Surface in Syllog |
|---|---|---|---|---|
| `RUSTSEC-2026-0649` | `serde_json` | `>= 1.0.131, < 1.0.157` | `>= 1.0.157` | `RawValue` deserialization from `serde_json::Map` (`https://github.com/serde-rs/json/issues/1382`) |
| `RUSTSEC-2026-0650` | `serde_json` | `>= 1.0.29, < 1.0.157` | `>= 1.0.157` | Unbounded recursion / stack overflow via `$serde_json::private::RawValue` in `Value` deserialization (`https://github.com/serde-rs/json/issues/1383`) |

- **Remediation:** Targeted update `serde_json` `1.0.151 -> 1.0.157` (2 lines in `Cargo.lock`, zero unrelated upgrades).
- **Verified Consumers (`cargo +1.88.0 tree -i serde_json --locked`):** `syllog-lsp`, `syllog-cli`, `syllog-compiler`, `syllog-registry-client`, `syllog-proxy`, `axum`, `reqwest`, and workspace crates.
- **Verification:** `cargo +1.88.0 deny check` -> **`advisories ok, bans ok, licenses ok, sources ok`** (exit `0`, zero suppressions).
- **Regression Fixture (`SEC-EXT-07`/`08`):** `sec_ext_07_08_deeply_nested_raw_value_json_does_not_overflow_stack` in `crates/syllog-lsp/tests/lsp_protocol.rs` (400-layer nested `RawValue` payload).
