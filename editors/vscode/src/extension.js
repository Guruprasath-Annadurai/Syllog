const vscode = require('vscode');
const cp = require('child_process');

const MAX_BUFFER_BYTES = 8 * 1024 * 1024;
const MAX_PENDING_REQUESTS = 256;

let lspProc = null;
let nextId = 1;
const pending = new Map();
let buffer = Buffer.alloc(0);
let diagCollection = null;
let activeSubscriptions = [];

function syllogBin() {
  const cfg = vscode.workspace.getConfiguration('syllog');
  let configured = 'syllog';
  if (typeof cfg.inspect === 'function') {
    const inspected = cfg.inspect('executablePath');
    configured = (inspected && (inspected.globalValue ?? inspected.defaultValue)) || 'syllog';
  } else {
    configured = cfg.get('executablePath', 'syllog');
  }
  if (typeof configured !== 'string' || configured.trim().length === 0 || configured.includes('\0')) {
    return 'syllog';
  }
  return configured;
}

function isWorkspaceTrusted() {
  return vscode.workspace.isTrusted !== false;
}

function rejectAllPending(reason) {
  for (const [, entry] of pending) {
    entry.reject(new Error(reason));
  }
  pending.clear();
}

function sendRpc(msg) {
  if (!lspProc || !lspProc.stdin || !lspProc.stdin.writable) return;
  const body = Buffer.from(JSON.stringify(msg), 'utf8');
  const header = Buffer.from(`Content-Length: ${body.length}\r\n\r\n`, 'utf8');
  lspProc.stdin.write(Buffer.concat([header, body]));
}

function requestRpc(method, params, cancelToken) {
  if (!lspProc || !lspProc.stdin || !lspProc.stdin.writable) {
    return Promise.reject(new Error('Syllog language server is not running'));
  }
  if (pending.size >= MAX_PENDING_REQUESTS) {
    return Promise.reject(new Error('Too many pending LSP requests'));
  }
  const id = nextId++;
  return new Promise((resolve, reject) => {
    pending.set(id, { resolve, reject });
    if (cancelToken && typeof cancelToken.onCancellationRequested === 'function') {
      cancelToken.onCancellationRequested(() => {
        sendRpc({ jsonrpc: '2.0', method: '$/cancelRequest', params: { id } });
      });
    }
    sendRpc({ jsonrpc: '2.0', id, method, params });
  });
}

function handleData(chunk) {
  if (buffer.length + chunk.length > MAX_BUFFER_BYTES) {
    buffer = Buffer.alloc(0);
    rejectAllPending('LSP response exceeded maximum buffer limit');
    if (lspProc) {
      lspProc.kill();
      lspProc = null;
    }
    return;
  }
  buffer = Buffer.concat([buffer, chunk]);
  while (true) {
    const headerEnd = buffer.indexOf('\r\n\r\n');
    if (headerEnd === -1) break;
    const header = buffer.slice(0, headerEnd).toString('utf8');
    const match = /Content-Length:\s*(\d+)/i.exec(header);
    if (!match) {
      buffer = Buffer.alloc(0);
      break;
    }
    const len = Number(match[1]);
    if (!Number.isFinite(len) || len < 0 || len > MAX_BUFFER_BYTES) {
      buffer = Buffer.alloc(0);
      rejectAllPending('LSP frame length exceeds limit');
      break;
    }
    const total = headerEnd + 4 + len;
    if (buffer.length < total) break;
    let payload;
    try {
      payload = JSON.parse(buffer.slice(headerEnd + 4, total).toString('utf8'));
    } catch {
      buffer = buffer.slice(total);
      continue;
    }
    buffer = buffer.slice(total);

    if (payload.id !== undefined && pending.has(payload.id)) {
      const entry = pending.get(payload.id);
      pending.delete(payload.id);
      if (payload.error) {
        entry.reject(new Error(payload.error.message || 'LSP request failed'));
      } else {
        entry.resolve(payload.result);
      }
    } else if (payload.method === 'textDocument/publishDiagnostics' && diagCollection && payload.params) {
      const uri = vscode.Uri.parse(payload.params.uri);
      const diags = (payload.params.diagnostics || []).map((d) => {
        const range = new vscode.Range(
          d.range.start.line,
          d.range.start.character,
          d.range.end.line,
          d.range.end.character
        );
        const sev = d.severity === 2 ? vscode.DiagnosticSeverity.Warning : vscode.DiagnosticSeverity.Error;
        const diag = new vscode.Diagnostic(range, `[${d.code}] ${d.message}`, sev);
        diag.source = 'syllog';
        return diag;
      });
      diagCollection.set(uri, diags);
    }
  }
}

function startLsp() {
  if (!isWorkspaceTrusted() || lspProc) return;
  const bin = syllogBin();
  const proc = cp.spawn(bin, ['lsp'], {
    stdio: ['pipe', 'pipe', 'pipe'],
    shell: false,
  });
  lspProc = proc;
  proc.on('error', (err) => {
    if (lspProc === proc) lspProc = null;
    rejectAllPending(`Syllog LSP failed to start: ${err.message}`);
    if (vscode.window && typeof vscode.window.showErrorMessage === 'function') {
      vscode.window.showErrorMessage(`Syllog LSP failed to start (${bin}): ${err.message}`);
    }
  });
  proc.on('exit', (code, signal) => {
    if (lspProc === proc) lspProc = null;
    rejectAllPending(`Syllog LSP exited (code=${code}, signal=${signal})`);
  });
  if (proc.stdout) {
    proc.stdout.on('data', handleData);
  }
  requestRpc('initialize', { capabilities: {} })
    .then(() => {
      sendRpc({ jsonrpc: '2.0', method: 'initialized', params: {} });
      syncOpenDocuments();
    })
    .catch(() => {});
}

function syncOpenDocuments() {
  const docs = vscode.workspace.textDocuments;
  if (!Array.isArray(docs)) return;
  for (const doc of docs) {
    if (doc.languageId === 'syllog') {
      sendRpc({
        jsonrpc: '2.0',
        method: 'textDocument/didOpen',
        params: {
          textDocument: {
            uri: doc.uri.toString(),
            languageId: 'syllog',
            version: doc.version,
            text: doc.getText(),
          },
        },
      });
    }
  }
}

function runCliTask(args) {
  if (!isWorkspaceTrusted()) {
    if (vscode.window && typeof vscode.window.showWarningMessage === 'function') {
      vscode.window.showWarningMessage('Syllog CLI execution is disabled in untrusted workspaces.');
    }
    return null;
  }
  const bin = syllogBin();
  const exec = new vscode.ProcessExecution(bin, args);
  const task = new vscode.Task(
    { type: 'syllog' },
    vscode.TaskScope.Workspace,
    `syllog ${args[0] || ''}`.trim(),
    'syllog',
    exec
  );
  return vscode.tasks.executeTask(task);
}

function activate(context) {
  activeSubscriptions = context.subscriptions;
  diagCollection = vscode.languages.createDiagnosticCollection('syllog');
  context.subscriptions.push(diagCollection);

  if (isWorkspaceTrusted()) {
    startLsp();
  } else if (typeof vscode.workspace.onDidGrantWorkspaceTrust === 'function') {
    context.subscriptions.push(
      vscode.workspace.onDidGrantWorkspaceTrust(() => {
        startLsp();
      })
    );
  }

  context.subscriptions.push(
    vscode.workspace.onDidOpenTextDocument((doc) => {
      if (doc.languageId === 'syllog') {
        sendRpc({
          jsonrpc: '2.0',
          method: 'textDocument/didOpen',
          params: { textDocument: { uri: doc.uri.toString(), languageId: 'syllog', version: doc.version, text: doc.getText() } }
        });
      }
    }),
    vscode.workspace.onDidChangeTextDocument((ev) => {
      if (ev.document.languageId === 'syllog') {
        sendRpc({
          jsonrpc: '2.0',
          method: 'textDocument/didChange',
          params: { textDocument: { uri: ev.document.uri.toString(), version: ev.document.version }, contentChanges: [{ text: ev.document.getText() }] }
        });
      }
    }),
    vscode.workspace.onDidCloseTextDocument((doc) => {
      if (doc.languageId === 'syllog') {
        sendRpc({
          jsonrpc: '2.0',
          method: 'textDocument/didClose',
          params: { textDocument: { uri: doc.uri.toString() } }
        });
      }
    }),
    vscode.languages.registerDocumentFormattingEditProvider('syllog', {
      async provideDocumentFormattingEdits(doc, _options, token) {
        const edits = await requestRpc('textDocument/formatting', { textDocument: { uri: doc.uri.toString() } }, token);
        if (!Array.isArray(edits)) return [];
        return edits.map((e) => vscode.TextEdit.replace(
          new vscode.Range(e.range.start.line, e.range.start.character, e.range.end.line, e.range.end.character),
          e.newText
        ));
      }
    }),
    vscode.languages.registerHoverProvider('syllog', {
      async provideHover(doc, pos, token) {
        const res = await requestRpc('textDocument/hover', {
          textDocument: { uri: doc.uri.toString() },
          position: { line: pos.line, character: pos.character }
        }, token);
        return res && res.contents ? new vscode.Hover(new vscode.MarkdownString(res.contents.value)) : null;
      }
    }),
    vscode.languages.registerDefinitionProvider('syllog', {
      async provideDefinition(doc, pos, token) {
        const res = await requestRpc('textDocument/definition', {
          textDocument: { uri: doc.uri.toString() },
          position: { line: pos.line, character: pos.character }
        }, token);
        if (!res || !res.uri) return null;
        const r = res.range;
        return new vscode.Location(vscode.Uri.parse(res.uri), new vscode.Range(r.start.line, r.start.character, r.end.line, r.end.character));
      }
    }),
    vscode.languages.registerCompletionItemProvider('syllog', {
      async provideCompletionItems(doc, pos, token) {
        const res = await requestRpc('textDocument/completion', {
          textDocument: { uri: doc.uri.toString() },
          position: { line: pos.line, character: pos.character }
        }, token);
        if (!Array.isArray(res)) return [];
        return res.map((item) => new vscode.CompletionItem(item.label, item.kind));
      }
    }),
    vscode.commands.registerCommand('syllog.checkProject', () => runCliTask(['check', '.'])),
    vscode.commands.registerCommand('syllog.runProject', () => runCliTask(['run', '.'])),
    vscode.commands.registerCommand('syllog.testProject', () => runCliTask(['test'])),
    vscode.commands.registerCommand('syllog.formatDocument', () => vscode.commands.executeCommand('editor.action.formatDocument'))
  );

  return {
    deactivate,
    _test: {
      pendingCount: () => pending.size,
      hasProc: () => lspProc !== null,
      bufferLen: () => buffer.length,
      requestRpc,
    },
  };
}

function deactivate() {
  rejectAllPending('Extension deactivated');
  buffer = Buffer.alloc(0);
  if (lspProc) {
    const proc = lspProc;
    lspProc = null;
    if (proc.stdout) proc.stdout.removeAllListeners();
    sendRpc({ jsonrpc: '2.0', method: 'exit', params: {} });
    proc.kill();
  }
  for (const sub of activeSubscriptions) {
    if (sub && typeof sub.dispose === 'function') {
      sub.dispose();
    }
  }
  activeSubscriptions = [];
}

module.exports = { activate, deactivate, runCliTask, syllogBin, handleData };
