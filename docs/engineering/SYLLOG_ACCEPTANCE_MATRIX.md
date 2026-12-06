# Syllog Acceptance Matrix

**Status:** Acceptance matrix for the current baseline and detailed DEV-01
through DEV-10 contracts for later integration.

**Baseline:** `main` at `5100e44c192fb7b1831b3a6fe304052217e93be7`
(tree `490134c2e9325b94a8815fe28b2c5b749d3b8195`).

**Date:** 2026-12-06.

**Note:** M0 and M1 are formally closed (`M0_FORMALLY_CLOSED`, `M1_FORMALLY_CLOSED`) on `main` `5100e44`. M2 `DEV-01`–`DEV-10` contracts below define the acceptance target for `antigravity/syllog-m2-developer-ecosystem-mega01`.

## 1. Status vocabulary

| Status | Meaning |
| --- | --- |
| `IMPLEMENTED` | Code exists and has focused tests. |
| `LOCAL_TEST_PASS` | The named test passed locally for the named commit. |
| `HOSTED_CI_PASS` | Hosted CI passed for the exact commit. |
| `INDEPENDENTLY_QUALIFIED` | An independent reviewer verified the evidence. |
| `PARTIAL` | Some path exists; the full contract is unmet. |
| `KNOWN_GAP` | Code inspection shows the contract cannot pass yet. |
| `SPECIFIED` | Contract is defined; no implementation/evidence yet. |
| `BLOCKED` | External dependency prevents verification. |
| `FAILED` | A required test failed. |

## 2. Current capability matrix

| Area | Evidence in baseline | Status | Limit |
| --- | --- | --- | --- |
| Pest parsing and spans | parser tests, spec cases | `IMPLEMENTED` | No partial-AST recovery |
| Name/type resolution | semantic tests | `IMPLEMENTED` | Accepted syntax exceeds executable subset |
| Ownership/borrowing | semantic ownership tests | `PARTIAL` | Front-end field-sensitive moves; references excluded from 0.1 execution (`SYL3003`) |
| Effects/capabilities | compiler/runtime tests | `PARTIAL` | No complete source intrinsics |
| HIR/MIR | compiler/IR tests | `IMPLEMENTED` | Structural + binary/discriminant/affine verifier |
| Interpreter | execution tests | `IMPLEMENTED` | Scalar/control-flow subset |
| Wasm codegen | codegen tests + `ARITH-01`–`18`, `AGG-01`–`10`, `DISC-01`–`13` | `INDEPENDENTLY_QUALIFIED` | Checked `I64`/`U64` arithmetic; payload-bearing aggregates rejected |
| Wasmtime sandbox (`RT-01`–`RT-08`) | `runtime_qualification`, `runtime_consistency`, `sandbox_policy` | `INDEPENDENTLY_QUALIFIED` | No epoch deadlines or async host calls |
| Package resolver/lockfile | package tests | `PARTIAL` | M2 target (`DEV-05`, lock/cache/vendor) |
| Registry crypto & archive (`SEC-01`–`SEC-10`) | `security_qualification`, `contract` | `INDEPENDENTLY_QUALIFIED` | Protocol/client only; no production service |
| HTTP/TLS/URL transport (`NET-01`–`NET-06`) | `transport_security_qualification`, `http_transport`, `http_contract` | `INDEPENDENTLY_QUALIFIED` | Loopback HTTP contract servers; live endpoints opt-in |
| Dependency advisory gate | `cargo deny check` (`0.20.2`) | `INDEPENDENTLY_QUALIFIED` | `wasmtime 36.0.24`; zero suppressions |
| CLI package build/run | CLI tests | `IMPLEMENTED` | Package-wide for build/run/test |
| CLI package check | — | `KNOWN_GAP` | M2 target (`DEV-01`–`DEV-10`) |
| Dev server package compilation | rebuild test | `KNOWN_GAP` | M2 target (`syllog-dev-server`) |
| Dev server incremental database | compiler database tests | `PARTIAL` | Database exists; M2 wires dev server |
| Formatter/LSP | — | `SPECIFIED` | M2 target |
| Provider adapters | proxy/provider tests | `PARTIAL` | No compiled `.syl` agent graph |
| Live provider qualification | `live_providers` (2 ignored) | `BLOCKED` | Requires external credentials/quota |
| Three-OS hosted CI | run `47639609934` (`main` `5100e44`) | `HOSTED_CI_PASS` | Ubuntu, macOS, and Windows passed on `5100e44` |
| Independent review | `SYLLOG-M0-M1-IQ-02` (`ddc94d9` / `666f8f9`) | `INDEPENDENTLY_QUALIFIED` | AI review session (not external human security certification) |

## 3. DEV contract conventions

All DEV contracts use a temporary project root containing:

```text
Syllog.toml
src/main.syl
src/lib.syl
src/shared.syl
src/extra.syl          # only where the contract requires it
```

The manifest must declare explicit targets and a bounded capability profile.
Diagnostics are compared after canonical normalization:

1. parse the versioned JSON object;
2. sort diagnostics by `(file, range.start.byte, code)`;
3. compare `schema_version`, `success`, `completed_phases`, and each diagnostic's
   `code`, `severity`, `phase`, `file`, and exact `range`;
4. ignore only the absolute temporary-directory prefix, never the
   project-relative path.

The dev-server event protocol must remain compatible with the existing
`DevEvent` JSON shape:

```json
{"event":"building","payload":1}
{"event":"diagnostics","payload":{"schema_version":1,"success":false,"diagnostics":[]}}
{"event":"ready","payload":{"target":"app","digest":"..."}}
{"event":"runtime_restarted"}
```

Any incompatible change requires an explicit versioned migration and a new
schema version. A `ready` event must never be emitted for a failed compilation.
A `runtime_restarted` event must only follow a real runtime lifecycle restart.

## 4. DEV-01 — Single-file compilation parity

**Objective:** Prove that the CLI and development server produce the same
semantic result for one standalone source file.

**Fixture:** A valid `src/main.syl` and an invalid variant with an unknown value
(`SYL2003`) and a type mismatch (`SYL2101`).

**Procedure:**
- Run `syllog check src/main.syl --json`.
- Start the dev server for the same file with a bounded debounce and collect the
  `diagnostics` event.
- Compare the normalized reports from both paths.

**Expected result:** Identical `schema_version`, `success`, `completed_phases`,
diagnostic codes, phases, files, and ranges. Both paths exit/emit failure for
the invalid fixture and success for the valid fixture.

**Negative checks:** No success event for invalid source; no human text in JSON
mode; no absolute path leakage beyond the project root.

**Evidence:** Two normalized JSON files and a diff with exit code `0`.

**Current status:** `PARTIAL` — both paths call `syllog_compiler::compile`, but
no parity harness exists and the dev server does not expose a stable
`check`-equivalent API.

## 5. DEV-02 — Multi-file package compilation

**Objective:** Compile the complete package graph, not only the target file.

**Fixture:** `src/main.syl` (`module app; use math::answer; fn main() -> I64 {
answer() }`) and `src/math.syl` (`module math; pub fn answer() -> I64 { 42 }`).

**Procedure:** Start the dev server for the `app` target and request one build.
Inspect the diagnostics event and the ready artifact identity.

**Expected result:** The package links `app` and `math`; the build succeeds; the
artifact digest commits to all package sources; changing `math.syl` changes the
digest and rebuilds `app`.

**Negative checks:** A missing module, duplicate module definition, or cycle
must fail with the exact package diagnostic; no `ready` event.

**Evidence:** Build event sequence, artifact digest before/after, and package
diagnostic JSON.

**Current status:** `KNOWN_GAP` — `syllog-dev-server::build_target` calls
`compile(target.path, &source)` for one file. `syllog build/run` already use
`compile_package` for multi-file projects.

## 6. DEV-03 — Correct public import resolution

**Objective:** Resolve a public cross-file import and link its typed definition.

**Fixture:** `src/math.syl` exposes `pub fn add`; `src/main.syl` imports it with
an alias and calls it.

**Procedure:** Run package compilation through the CLI and dev server; inspect
the linked HIR and diagnostics.

**Expected result:** The import resolves to the stable qualified definition; the
call type-checks; no `SYL2401`/`SYL2402`; the interface hash is stable under
source reordering.

**Negative checks:** Unimported cross-file names remain unresolved (`SYL2003`);
an alias collision is rejected; private imports are rejected.

**Evidence:** Linked definition identity, interface hash, and diagnostic-free
report.

**Current status:** `PARTIAL` — `syllog-semantic` and package compilation support
this; the dev server does not use the package path.

## 7. DEV-04 — Private/invalid import diagnostics

**Objective:** Reject private and unknown imports at the exact use site.

**Fixture:** `src/library.syl` contains a private `fn hidden`; `src/main.syl`
contains `use library::hidden;` and `use missing::value;`.

**Procedure:** Compile the package through the CLI and dev server.

**Expected result:** Exactly `SYL2402` for the private import at `src/main.syl`
line 2 and `SYL2401` for the unknown module at line 3, with exact ranges and
stable ordering. No `ready` event.

**Negative checks:** No cascading duplicate diagnostics; no success report; no
panic on malformed `use` syntax.

**Evidence:** Normalized diagnostic JSON and exact ranges.

**Current status:** `PARTIAL` — semantic module tests cover these codes; the dev
server does not compile the package, so the contract cannot pass end-to-end.

## 8. DEV-05 — Verified dependency handling

**Objective:** Compile with locked dependency sources and verify integrity.

**Fixture:** A project with `Syllog.toml` dependencies, a valid `Syllog.lock`, and
a vendored or content-addressed cache package. Include a tampered checksum
variant.

**Procedure:** Start the dev server in offline mode; compile the target; then
repeat with the tampered archive.

**Expected result:** The valid dependency links and builds without network
access. The tampered archive fails with a checksum/identity error; no `ready`
event; no network request.

**Negative checks:** Missing lockfile, unreachable package, wrong archive
identity, archive dependency mismatch, and path traversal entries all fail
closed.

**Evidence:** Build log, checksum error, and network-disabled test result.

**Current status:** `PARTIAL` — CLI `compile_program` verifies locked archives;
the dev server has no dependency-loading path.

## 9. DEV-06 — Shared-source incremental invalidation

**Objective:** Rebuild only targets whose dependency closure changed.

**Fixture:** Targets `app` and `worker` both import `src/shared.syl`; a third
target `unrelated` does not. Edit `shared.syl`.

**Procedure:** Record `DevStats` and event sequences, edit the shared source,
wait for the debounce, and collect rebuilds.

**Expected result:** `app` and `worker` rebuild; `unrelated` does not. The
compiler database preserves parse identities for unaffected files and invalidates
the shared dependents.

**Negative checks:** No rebuild loop from the dev server's own artifacts; no
unbounded watcher growth; an unchanged unrelated target never rebuilds without a
demonstrated dependency reason.

**Evidence:** `DevStats.by_target` before/after and query identity assertions.

**Current status:** `KNOWN_GAP` — the dev server fingerprints only each target
path; shared sources are invisible. The compiler database already has an
incremental parse/HIR test (`crates/syllog-compiler/tests/incremental.rs`) but is
not wired into the dev server.

## 10. DEV-07 — Added/deleted/renamed source handling

**Objective:** Keep the package source set correct when files appear, disappear,
or move.

**Fixture:** Start with `src/main.syl` and `src/lib.syl`; add `src/extra.syl`,
delete `src/lib.syl`, then rename `src/extra.syl` to `src/renamed.syl`.

**Procedure:** Perform each change with the dev server running and collect
diagnostics/rebuild events.

**Expected result:** Added files join the package graph; deleted files remove
their definitions and produce unresolved-import diagnostics where referenced;
renames update module identities and do not leave stale artifacts. The source
set is deterministic after each change.

**Negative checks:** No stale `ready` event for a deleted module; no duplicate
definitions after rename; no path escape via symlink or `..`.

**Evidence:** Event sequence per mutation, final source-set hash, and diagnostic
ranges.

**Current status:** `KNOWN_GAP` — the target list is fixed at startup and source
discovery is not package-wide in the dev server.

## 11. DEV-08 — Diagnostic recovery after correction

**Objective:** Recover cleanly after a source error is fixed.

**Fixture:** Start with an invalid `src/main.syl` (`SYL2003`), then correct it.

**Procedure:** Collect the failed diagnostics event, rewrite the file, and
collect the next build sequence.

**Expected result:** The failed build emits `building` + `diagnostics` and no
`ready`/`runtime_restarted`. The corrected build emits exactly one
`building` + `diagnostics(success)` + `ready` + `runtime_restarted` sequence.
The old diagnostic does not persist.

**Negative checks:** No duplicate builds from one edit; no success event while
the error remains; no panic on repeated invalid/valid cycles.

**Evidence:** Ordered event log and normalized reports for both states.

**Current status:** `PARTIAL` — single-file rebuild tests cover event ordering;
package-wide recovery and stale-diagnostic behavior are not tested.

## 12. DEV-09 — Exact cross-file diagnostic locations

**Objective:** Attribute an error in an imported file to that file and exact
range.

**Fixture:** `src/lib.syl` contains a type error on a known line; `src/main.syl`
imports and calls it.

**Procedure:** Compile the package through CLI and dev server; inspect the
diagnostic `file`, `range.start.line`, `range.start.column`, and `range.start.byte`.

**Expected result:** The diagnostic points to `src/lib.syl` (project-relative),
the exact one-based human/zero-based JSON coordinates, and the correct phase.
No diagnostic is misattributed to `src/main.syl` or `<package>`.

**Negative checks:** Multi-byte UTF-8 source columns remain correct; dependency
source diagnostics retain their package-relative path; no absolute host path.

**Evidence:** Diagnostic JSON with exact ranges and a UTF-8 fixture.

**Current status:** `PARTIAL` — package compilation carries file/range data;
the dev server renders only the target source, so imported-file rendering is not
end-to-end.

## 13. DEV-10 — CLI versus development-server parity

**Objective:** Prove the CLI and dev server agree on package success, failure,
diagnostics, and event semantics.

**Fixture:** The DEV-02 project plus invalid variants for import, type, and
dependency errors.

**Procedure:** For each fixture, run `syllog check` (or the package-aware check
contract once implemented) and `syllog dev --once --json-events`; normalize the
diagnostics payloads and compare.

**Expected result:** Same success/failure, same diagnostic set and ranges, same
schema version. The dev server emits exactly one terminal sequence per build and
never reports `ready` for a failed package. A real runtime restart is the only
source of `runtime_restarted`.

**Negative checks:** No CLI-only diagnostic; no dev-only success; no event
protocol drift; no hidden rebuild of unrelated targets.

**Evidence:** Paired JSON reports, event logs, and a machine-readable parity
summary.

**Current status:** `KNOWN_GAP` — `syllog check` is single-file while `build/run`
are package-aware; the dev server is single-file. The contract requires the
package-wide compilation service and a shared diagnostic contract.

## 14. Integration order

1. Recover the Mac OMEGA-01 candidate and reconcile its Bool/compiler
   corrections without overwriting them.
2. Introduce the shared package compilation service behind a stable API.
3. Switch `check` to package-aware compilation.
4. Switch the dev server to the shared service and compiler database.
5. Implement DEV-01 through DEV-10 as integration tests.
6. Run the three-OS CI matrix and record hosted evidence.
7. Submit the package-wide parity claim for independent qualification.

Until steps 1–6 are complete, the correct status of DEV-01–DEV-10 is
`SPECIFIED`/`PARTIAL`/`KNOWN_GAP`, not “passing.”

## 15. Mac candidate separation

The Mac OMEGA-01 candidate contains compiler corrections that are not present in
this baseline. This workstream does not recreate, overwrite, or claim to verify
them. The Mac candidate remains `NO_GO` until its own mandatory gates are
verified. Any future reconciliation must preserve its Bool regression tests and
re-run this matrix against the combined candidate.

## 16. Systems programme acceptance (architecture v1.1)

All SYS-01–SYS-10 objectives are `PROPOSED` and unqualified. See [SYLLOG_SYSTEMS_PROGRAMME.md](SYLLOG_SYSTEMS_PROGRAMME.md) for the acceptance contracts. No Rust-equivalent safety, native performance, or self-hosting is established by architecture approval.

The exact security tip `76e84143f077750f9ea3cc968cd498a3b2d5a330` has Ubuntu and Windows PASS and macOS CANCELLED in [run 47402715949](https://github.com/Guruprasath-Annadurai/Syllog/actions/runs/47402715949), as observed during the CTO review. Full hosted CI on this tip and independent qualification remain pending; the earlier three-OS pass belongs only to `7607170528dd1eaa73ea90f336b5cf7e0e4686b2`.
