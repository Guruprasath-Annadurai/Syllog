const vscode = require('vscode');
const cp = require('child_process');

let lspProc = null;
let nextId = 1;
const pending = new Map();
let buffer = Buffer.alloc(0);
let diagCollection = null;

function syllogBin() {
  return vscode.workspace.getConfiguration('syllog').get('executablePath', 'syllog');
}

function sendRpc(msg) {
  if (!lspProc || !lspProc.stdin.writable) return;
  const body = Buffer.from(JSON.stringify(msg), 'utf8');
  const header = Buffer.from(`Content-Length: ${body.length}\r\n\r\n`, 'utf8');
  lspProc.stdin.write(Buffer.concat([header, body]));
}

function requestRpc(method, params) {
  const id = nextId++;
  return new Promise((resolve) => {
    pending.set(id, resolve);
    sendRpc({ jsonrpc: '2.0', id, method, params });
  });
}

function handleData(chunk) {
  buffer = Buffer.concat([buffer, chunk]);
  while (true) {
    const headerEnd = buffer.indexOf('\r\n\r\n');
    if (headerEnd === -1) break;
    const header = buffer.slice(0, headerEnd).toString('utf8');
    const match = /Content-Length:\s*(\d+)/i.exec(header);
    if (!match) break;
    const len = Number(match[1]);
    const total = headerEnd + 4 + len;
    if (buffer.length < total) break;
    const payload = JSON.parse(buffer.slice(headerEnd + 4, total).toString('utf8'));
    buffer = buffer.slice(total);

    if (payload.id !== undefined && pending.has(payload.id)) {
      const resolve = pending.get(payload.id);
      pending.delete(payload.id);
      resolve(payload.result);
    } else if (payload.method === 'textDocument/publishDiagnostics' && diagCollection) {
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

function activate(context) {
  diagCollection = vscode.languages.createDiagnosticCollection('syllog');
  context.subscriptions.push(diagCollection);

  lspProc = cp.spawn(syllogBin(), ['lsp'], { stdio: ['pipe', 'pipe', 'pipe'] });
  lspProc.stdout.on('data', handleData);
  requestRpc('initialize', { capabilities: {} }).then(() => {
    sendRpc({ jsonrpc: '2.0', method: 'initialized', params: {} });
  });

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
    vscode.languages.registerDocumentFormattingEditProvider('syllog', {
      async provideDocumentFormattingEdits(doc) {
        const edits = await requestRpc('textDocument/formatting', { textDocument: { uri: doc.uri.toString() } });
        if (!Array.isArray(edits)) return [];
        return edits.map((e) => vscode.TextEdit.replace(
          new vscode.Range(e.range.start.line, e.range.start.character, e.range.end.line, e.range.end.character),
          e.newText
        ));
      }
    }),
    vscode.languages.registerHoverProvider('syllog', {
      async provideHover(doc, pos) {
        const res = await requestRpc('textDocument/hover', {
          textDocument: { uri: doc.uri.toString() },
          position: { line: pos.line, character: pos.character }
        });
        return res && res.contents ? new vscode.Hover(new vscode.MarkdownString(res.contents.value)) : null;
      }
    }),
    vscode.languages.registerDefinitionProvider('syllog', {
      async provideDefinition(doc, pos) {
        const res = await requestRpc('textDocument/definition', {
          textDocument: { uri: doc.uri.toString() },
          position: { line: pos.line, character: pos.character }
        });
        if (!res || !res.uri) return null;
        const r = res.range;
        return new vscode.Location(vscode.Uri.parse(res.uri), new vscode.Range(r.start.line, r.start.character, r.end.line, r.end.character));
      }
    }),
    vscode.commands.registerCommand('syllog.checkProject', () => runCliTask(['check', '.'])),
    vscode.commands.registerCommand('syllog.runProject', () => runCliTask(['run', '.'])),
    vscode.commands.registerCommand('syllog.testProject', () => runCliTask(['test'])),
    vscode.commands.registerCommand('syllog.formatDocument', () => vscode.commands.executeCommand('editor.action.formatDocument'))
  );
}

function runCliTask(args) {
  const term = vscode.window.createTerminal('Syllog');
  term.show();
  term.sendText(`${syllogBin()} ${args.join(' ')}`);
}

function deactivate() {
  if (lspProc) {
    sendRpc({ jsonrpc: '2.0', method: 'exit', params: {} });
    lspProc.kill();
    lspProc = null;
  }
}

module.exports = { activate, deactivate };
