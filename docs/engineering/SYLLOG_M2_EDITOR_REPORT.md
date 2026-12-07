# Syllog M2 Editor Report

## 1. VS Code Extension (`editors/vscode/`)

- `editors/vscode/src/extension.js`: hardened LSP stdio client and task runner.
  - **No shell interpolation (`EXT-01`–`EXT-03`)**: `runCliTask` uses `vscode.ProcessExecution(bin, args)` inside `vscode.Task` instead of terminal string interpolation, safely isolating spaces and shell metacharacters.
  - **Workspace Trust (`EXT-04`)**: checks `vscode.workspace.isTrusted !== false` before spawning `syllog lsp` or running CLI tasks, and listens to `onDidGrantWorkspaceTrust`.
  - **Lifecycle & Bounds (`EXT-05`–`EXT-13`, `EXT-15`)**: handles `error`/`exit` events to reject pending promises, enforces `MAX_BUFFER_BYTES` (8 MiB) and `MAX_PENDING_REQUESTS` (256), and wires `didOpen`, `didChange`, `didClose`, `formatting`, `hover`, `definition`, and `completion`.

## 2. Verification & Honest Limitation

- `node -c editors/vscode/src/extension.js` and `node editors/vscode/test/extension.test.js` passed (`EXT-01`–`EXT-13`, `EXT-15` verified with mocked `vscode` API and live `target/debug/syllog lsp` process).
- **Truthful Limitation (`EXT-14`)**: Live GUI VS Code Extension Host binary is not installed in this headless Linux CI environment (`PARTIAL` / `BLOCKED` on GUI host).
- No unapproved logos and no marketplace publication artifacts.
