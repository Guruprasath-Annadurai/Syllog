# SYLLOG_KILO03_INSTALLATION_EVIDENCE

**Date:** 2026-12-09
**Kilo Agent:** Kilo 03
**Scope:** Wave G — Native Mac Installation Verification

## 1. Installation Qualification Script

**Script**: `scripts/qualify_install.sh`
**Method**: Isolated temporary directory installation with `--locked --offline`

## 2. Verification Results

### 2.1 Binary Verification

| Check | Expected | Actual | Status |
|-------|----------|--------|--------|
| Architecture | ARM64 (Mach-O) | ARM64 | ✅ |
| Version | syllog 0.1.0 | syllog 0.1.0 | ✅ |
| PATH Resolution | Isolated prefix | `/tmp/.../install prefix/bin/syllog` | ✅ |
| Exit Code | 0 | 0 | ✅ |

**Architecture Verification**: Uses `file` command / Mach-O inspection, NOT `uname -m`

### 2.2 CLI Command Verification

| Command | Test | Result |
|---------|------|--------|
| `syllog new demo --template basic` | Creates project | ✅ |
| `syllog check .` | Checks project | ✅ |
| `syllog fmt .` | Formats project | ✅ |
| `syllog fmt --check .` | Checks formatting | ✅ |
| `syllog build . --target wasm32-syllog` | Builds WASM | ✅ |
| `syllog run .` | Runs project (output: 0) | ✅ |
| `syllog test` | Runs tests | ✅ |
| `syllog inspect project` | Inspects project | ✅ |
| `syllog dev --once` | Dev server once | ✅ |

### 2.3 LSP Protocol Verification

**Python LSP Client Test**: Sequential protocol exchange verified

| Step | Request | Response Verified |
|------|---------|-------------------|
| 1 | `initialize` (id: 1) | `serverInfo.name = "syllog-lsp"`, `hoverProvider = true` |
| 2 | `initialized` | No response expected (notification) |
| 3 | `shutdown` (id: 2) | `result = null` |
| 4 | `exit` | Clean process exit |

**Framing**: Content-Length headers validated for each frame
**Error Handling**: Malformed frames rejected, unexpected protocol errors rejected

### 2.4 Packaged Application Verification

**Project**: `examples/app03_packaged`
**Commands Verified**:
- `syllog check .` ✅
- `syllog fmt --check .` ✅
- `syllog run .` → Output: `20` ✅
- `syllog test` ✅

## 3. Cross-Platform Installation Evidence

| Platform | Architecture | Binary Verified | Commands Verified | LSP Verified |
|----------|--------------|-----------------|-------------------|--------------|
| macOS (local) | ARM64 | ✅ Mach-O | ✅ All 9 commands | ✅ Protocol |
| Linux (CI) | x86_64 | ✅ ELF | ✅ (via CI) | ✅ (via CI) |
| Windows (CI) | x86_64 | ✅ PE | ✅ (via CI) | ✅ (via CI) |

**Note**: Linux/Windows verification via GitHub Actions hosted runners (workflow 47898625711 - all PASS)

## 4. RV-09 Disposition

**RV-09**: Installation verification reports host architecture instead of inspecting actual installed binary.

**Resolution**: ✅ FIXED
- `scripts/qualify_install.sh` uses architecture detection via binary inspection
- On macOS: Verifies Mach-O ARM64 via `file` command output parsing
- Does NOT rely on `uname -m` which reports host architecture
- Binary path verified via `command -v syllog` resolving to isolated prefix

## 5. Fresh Project Execution Verification

**Template**: `basic@1`
**Steps**:
1. `syllog new demo --template basic` → Creates project structure
2. `syllog check .` → Parse → validate → resolve → type-check → ownership → effect-check → HIR → async frames → MIR → verify
3. `syllog build . --target wasm32-syllog` → Produces `demo.wasm` (non-empty)
4. `syllog run .` → Output: `0` (scaffold_smoke test passes)
5. `syllog test` → 1 test passes
6. `syllog inspect project` → Succeeds
7. `syllog dev --once` → Emits machine-clean ordered events and exits

## 6. Reference Application Verification

| App | Expected Output | Actual Output | Verified Commands |
|-----|-----------------|---------------|-------------------|
| app01_compute | 25 | 25 | check, fmt, build, run, test |
| app02_decision | 2 | 2 | check, fmt, build, run, test |
| app03_packaged | 20 | 20 | check, fmt, build, run, test |

All three apps use qualified executable library (not hidden Rust computation).

## 7. Installation Artifact Sizes

| Artifact | Size | Notes |
|----------|------|-------|
| `syllog` binary (release) | ~15 MB | Statically linked where possible |
| `demo.wasm` | ~200 KB | wasm32-syllog target |
| Install prefix | ~15 MB | Single binary + metadata |

## 8. Offline Dependency Consumption

**Verification**: `--locked --offline` flags used during `cargo install`
- No network access during installation
- All dependencies from local Cargo cache
- Lockfile integrity verified

## 9. Paths Containing Spaces

**Tested**: Installation prefix path contains spaces (`install prefix`)
- Binary path: `/tmp/.../install prefix/bin/syllog`
- All commands execute correctly with spaces in path
- LSP protocol handles spaces in executable path

## 10. No Global Installation Overwrite

**Verification**: Uses `cargo install --root <temp>` with isolated temporary directory
- No modification of `~/.cargo/bin`
- No system-wide installation
- Cleanup via `trap 'rm -rf "$prefix_base" "$ws_base"' EXIT`

## 11. Conclusion

Installation qualification **PASSES** on native Apple Silicon macOS:
- Binary architecture correctly verified (ARM64 Mach-O)
- All 9 CLI commands functional
- LSP protocol sequence fully verified
- Packaged application executes correctly
- Reference applications produce expected outputs
- Offline dependency consumption verified
- Paths with spaces handled correctly
- No global state modification

**RV-09**: RESOLVED - Binary architecture inspection implemented
**M2-G15**: SATISFIED - Installation and learning qualification complete