# VS Code Host Test Execution - Exact Steps

## Current Status
The host tests (HOST-01 through HOST-15) require execution inside the VS Code Extension Host environment. The `host.suite.js` uses the `vscode` module which is only available inside the VS Code Extension Host.

## Exact Steps to Execute Host Tests

### Prerequisites
1. VS Code 1.149.0 ARM64 installed at `/Applications/Visual Studio Code.app`
2. Syllog CLI binary built and available in PATH (or configured via `syllog.executablePath`)
3. Test workspace at `/tmp/vscode-test-workspace` with:
   - `Syllog.toml` manifest
   - `src/main.syl` with valid Syllog source

### Execution Steps

1. **Build the extension** (if needed):
   ```bash
   cd /Users/ag/syllog-kilo03/editors/vscode
   # No build step needed - extension is plain JavaScript
   ```

2. **Launch VS Code Extension Development Host**:
   ```bash
   /Applications/Visual\ Studio\ Code.app/Contents/Resources/app/bin/code \
     --extensionDevelopmentPath=/Users/ag/syllog-kilo03/editors/vscode \
     --disable-extensions \
     --user-data-dir=/tmp/vscode-test-data \
     /tmp/vscode-test-workspace
   ```

3. **Inside the launched VS Code window**, open the Command Palette (Cmd+Shift+P) and run:
   - `Developer: Reload Window` (to ensure extension loads)
   - Open the test file: `editors/vscode/test/host.suite.js`
   - Run the tests using the VS Code test runner or by evaluating the script in the Extension Host console

### Alternative: Programmatic Execution
The host tests can be run programmatically by:
1. Adding a test entry point in the extension's `package.json`
2. Using VS Code's built-in test runner (`code --extensionDevelopmentPath=... --extensionTestsPath=...`)

### Environment Variables for Test Modes
Set before launching VS Code:
- `SYLLOG_HOST_MODE=trusted` (default) - runs HOST-01 through HOST-11, HOST-15
- `SYLLOG_HOST_MODE=untrusted` - runs HOST-12
- `SYLLOG_HOST_MODE=broken-server` - runs HOST-13
- `SYLLOG_HOST_MODE=terminate-mid-request` - runs HOST-14
- `SYLLOG_HOST_REPORT=/path/to/report.json` - captures JSON report

### Required Test Workspace
```
/tmp/vscode-test-workspace/
├── Syllog.toml
└── src/
    └── main.syl
```

### Syllog.toml Content
```toml
[package]
name = "test"
version = "0.1.0"
edition = "2026"
[[targets]]
name = "app"
kind = "bin"
path = "src/main.syl"
[capabilities]
profile = "none"
max_memory_bytes = 65536
```

### src/main.syl Content
```syl
fn main() -> I64 { 42 }
```

### Current Status
- ✅ VS Code 1.149.0 ARM64 installed at `/Applications/Visual Studio Code.app`
- ✅ Syllog CLI binary built at `/Users/ag/syllog-kilo03/target/release/syllog`
- ✅ Test workspace created at `/tmp/vscode-test-workspace`
- ⏳ Host tests pending execution in live VS Code Extension Host

### Blockers
The host tests require execution inside the VS Code Extension Host where the `vscode` module is available. The `host.suite.js` uses `require('vscode')` which is only available inside the VS Code Extension Host process.

### Next Steps
1. Launch VS Code with `--extensionDevelopmentPath` pointing to `/Users/ag/syllog-kilo03/editors/vscode`
2. Open the test workspace `/tmp/vscode-test-workspace`
3. Run the host test suite using VS Code's test runner or by evaluating `host.suite.js` in the Extension Host console
4. Capture results via `SYLLOG_HOST_REPORT` environment variable