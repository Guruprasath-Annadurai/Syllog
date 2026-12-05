# Syllog Hosted CI Evidence Ledger

**Repository:** <https://github.com/Guruprasath-Annadurai/Syllog>

**Baseline `main`:** `1a6fe3074d6545abe367997a9ef05ed468d00512`
(tree `9173d8c9c3566f8375a35bb1a92b14f0236e8f8b`)

**Pinned CI environment:** Rust `1.88.0 (6b00bc388 2025-06-23)`, `cargo-deny 0.20.2`

**Updated:** 2026-12-05

---

## 1. M0/M1 Convergence Branch — `antigravity/syllog-m1-convergence-mega02` (Draft PR #7)

- **Wasmtime remediation (`4f0c1eb`):** Updated `wasmtime` `36.0.21 -> 36.0.24` (`Cargo.lock` SHA-256 `437ed7b3e12c910cd2c11784b1143ab091c24b66ac93fb366cac295d11431b49`) to resolve `RUSTSEC-2026-0646` and `RUSTSEC-2026-0648` discovered on the 2026-12-05 macOS CI rerun.
- **Historical Candidate `0959d2d104d2a9d2d0aa5cc01525b532a382b776` (tree `54a70bb74a4ffc744afc81bcbb68ee723ac17802`):**
  - Hosted CI run [`47553454945`](https://github.com/Guruprasath-Annadurai/Syllog/actions/runs/47553454945) — **`success`** across `ubuntu-latest` (`145778136307`, 7m3s), `macos-latest` (`145778135988`, 10m1s), and `windows-latest` (`145778136275`, 12m13s).
  - Subsequent CTO review (`SYLLOG-M1-FINAL-CORRECTION-01`) identified Finding `D01` (wrapping Wasm arithmetic vs checked interpreter arithmetic) and MIR binary operator validation gaps; superseded by the successor commit on `antigravity/syllog-m1-convergence-mega02`.
- **Successor Candidate (`SYLLOG-M1-FINAL-CORRECTION-01`):**
  - Checked `I64`/`U64` Wasm arithmetic (`ARITH-01`–`ARITH-18`), strict MIR binary operator verification, and granular traceability matrix.
  - Hosted CI: triggered on Draft PR #7 push; platform conclusions recorded on PR #7 and in the final CTO report.

---

## 2. Historical Governance & Security Runs (`239a231`, `76e8414`, `7607170`)

### 2.1 Governance PR #6 (`governance/syllog-architecture-v1.1`)
- **Commit:** `239a231c4dea9141cb2e5727882962d6554dc66c` (tree `d8cba4fa413ae10c9d92b996ecbb40c804520c16`)
- **Hosted CI run:** [`47407388741`](https://github.com/Guruprasath-Annadurai/Syllog/actions/runs/47407388741) — `success` across `windows-latest` (`145301465949`), `macos-latest` (`145301466468`), and `ubuntu-latest` (`145301466486`) prior to publication of `RUSTSEC-2026-0646`/`0648`.

### 2.2 Security PR #5 (`opencode/syllog-omega-win-02-security`)
- **Tip `76e84143f077750f9ea3cc968cd498a3b2d5a330`:** Run [`47402715949`](https://github.com/Guruprasath-Annadurai/Syllog/actions/runs/47402715949) — `ubuntu-latest` (`145285101031`) `success`, `windows-latest` (`145285101880`) `success`, `macos-latest` initially `cancelled` (`145285101531`) and on bounded retry (`145773119236`) `failure` at `cargo deny check` due to newly published `wasmtime 36.0.21` advisories `RUSTSEC-2026-0646` and `RUSTSEC-2026-0648`.
- **Prior commit `7607170528dd1eaa73ea90f336b5cf7e0e4686b2`:** Run [`47337706564`](https://github.com/Guruprasath-Annadurai/Syllog/actions/runs/47337706564) — `success` across `ubuntu-latest` (`145057224024`), `macos-latest` (`145057224077`), and `windows-latest` (`145057223561`) prior to publication of `RUSTSEC-2026-0646`/`0648`.

---

## 2. Historical Documentation-Only Checkpoint Runs — `opencode/syllog-omega-win-01` (PR #4)

Preserved for audit traceability. Because PR #4 (`https://github.com/Guruprasath-Annadurai/Syllog/pull/4`)
was intentionally documentation-only and did not modify `Cargo.lock` or `deny.toml`,
both hosted runs failed at `cargo deny check` with the 18 baseline RustSec advisories:

| Commit | Tree | Hosted Run | Ubuntu | Windows | macOS | Conclusion |
| --- | --- | --- | --- | --- | --- | --- |
| `e762daf1a9ab2468d9c9b2808165c424e1b72344` | `c0321d7027b08dec0c4b652ed52301ad900748a0` | [`47326667006`](https://github.com/Guruprasath-Annadurai/Syllog/actions/runs/47326667006) | `failure` (`145019458221`) | `failure` (`145019457996`) | `failure` (`145019457699`) | `FAILED` at `cargo deny check` (174 passed, 2 ignored prior to gate stop) |
| `6aed66cf4c865efa0a5db8a69e0245a71b8dbd5b` | `e625c2b08a7db49753881f3f6a9931f4770a1975` | [`47329305259`](https://github.com/Guruprasath-Annadurai/Syllog/actions/runs/47329305259) | `failure` | `failure` | `failure` | `FAILED` at `cargo deny check` (documentation-only follow-up) |

---

## 3. Qualification boundary

- Hosted CI verification is recorded per exact commit SHA and tree SHA.
- Any subsequent commit pushed to `opencode/syllog-omega-win-02-security`
  requires its own fresh hosted three-OS CI run (recorded on PR #5 and in the
  milestone checkpoint report) before claiming `HOSTED_CI_PASS` for that commit.
- Hosted CI success does **not** constitute `INDEPENDENTLY_QUALIFIED`.
