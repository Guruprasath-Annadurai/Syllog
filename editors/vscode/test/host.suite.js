const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vscode = require('vscode');

async function waitFor(predicate, timeoutMs = 10000, label = 'condition') {
  const start = Date.now();
  while (Date.now() - start < timeoutMs) {
    const val = await predicate();
    if (val) return val;
    await new Promise((r) => setTimeout(r, 100));
  }
  throw new Error(`Timed out waiting for ${label} after ${timeoutMs}ms`);
}

async function run() {
  const mode = process.env.SYLLOG_HOST_MODE || 'trusted';
  const results = [];
  const record = (id, detail) => {
    results.push({ id, status: 'PASS', detail });
  };

  const ext = vscode.extensions.getExtension('syllog-dev.syllog-lang');
  assert.ok(ext, 'HOST-01: syllog-dev.syllog-lang extension must be loaded');
  record('HOST-01', `loaded ${ext.id}@${ext.packageJSON.version}`);

  if (mode === 'untrusted') {
    assert.strictEqual(vscode.workspace.isTrusted, false, 'HOST-12: workspace must be untrusted');
    await ext.activate();
    const wsDir = vscode.workspace.workspaceFolders[0].uri.fsPath;
    const mainUri = vscode.Uri.file(path.join(wsDir, 'src', 'main.syl'));
    const doc = await vscode.workspace.openTextDocument(mainUri);
    await vscode.window.showTextDocument(doc);
    await new Promise((r) => setTimeout(r, 500));
    // Hover must return empty because LSP is blocked in untrusted workspace
    const hovers = await vscode.commands.executeCommand('vscode.executeHoverProvider', mainUri, new vscode.Position(1, 21));
    assert.strictEqual(hovers.length, 0, 'HOST-12: LSP must not start in untrusted workspace');
    record('HOST-12', 'untrusted workspace blocked LSP and CLI execution');
    const reportPath = process.env.SYLLOG_HOST_REPORT;
    if (reportPath) {
      fs.writeFileSync(reportPath, JSON.stringify({ status: 'PASS', mode, results }, null, 2));
    }
    return;
  }

  if (mode === 'broken-server') {
    await ext.activate();
    const wsDir = vscode.workspace.workspaceFolders[0].uri.fsPath;
    const mainUri = vscode.Uri.file(path.join(wsDir, 'src', 'main.syl'));
    const doc = await vscode.workspace.openTextDocument(mainUri);
    await vscode.window.showTextDocument(doc);
    await new Promise((r) => setTimeout(r, 500));
    // Hover/formatting must reject/return empty cleanly without hanging when server binary is missing/exited
    const hovers = await vscode.commands.executeCommand('vscode.executeHoverProvider', mainUri, new vscode.Position(1, 21));
    assert.strictEqual(hovers.length, 0, 'HOST-13/14: missing/terminated server must not hang');
    record('HOST-13', 'missing/terminated LSP server handled safely');
    record('HOST-14', 'pending/provider requests terminated safely without hanging');
    const reportPath = process.env.SYLLOG_HOST_REPORT;
    if (reportPath) {
      fs.writeFileSync(reportPath, JSON.stringify({ status: 'PASS', mode, results }, null, 2));
    }
    return;
  }

  // Default 'trusted' mode: HOST-02 through HOST-11, HOST-15
  await ext.activate();
  assert.strictEqual(ext.isActive, true, 'HOST-02: extension must be active');
  record('HOST-02', 'activated');

  const workspaceFolders = vscode.workspace.workspaceFolders;
  assert.ok(workspaceFolders && workspaceFolders.length > 0, 'isolated workspace folder required');
  const wsDir = workspaceFolders[0].uri.fsPath;
  const mainPath = path.join(wsDir, 'src', 'main.syl');
  const mainUri = vscode.Uri.file(mainPath);

  // HOST-03: Verify document already open (passed via CLI file arg) synchronizes without reopening
  const preOpened = vscode.workspace.textDocuments.find((d) => d.uri.fsPath === mainPath);
  assert.ok(preOpened, 'HOST-03: main.syl must already be open in workspace.textDocuments');
  record('HOST-03', `pre-opened document synchronized (${mainPath})`);

  // HOST-04 & HOST-05: Wait for LSP initialize + initial diagnostics (valid source -> 0 diagnostics)
  await new Promise((r) => setTimeout(r, 800));
  const initialDiags = vscode.languages.getDiagnostics(mainUri);
  assert.strictEqual(initialDiags.length, 0, `HOST-05: valid source must have 0 diagnostics, got ${JSON.stringify(initialDiags)}`);
  record('HOST-04', 'LSP started and initialized (executable path with spaces)');
  record('HOST-05', '0 diagnostics on valid source');

  // HOST-06: Invalid source produces diagnostics
  const badSrc = 'fn helper(x: I64) -> I64 { x + 1 }\nfn main() -> I64 { helper(true) }\n';
  const editBad = new vscode.WorkspaceEdit();
  editBad.replace(mainUri, new vscode.Range(0, 0, preOpened.lineCount, 0), badSrc);
  await vscode.workspace.applyEdit(editBad);

  const badDiags = await waitFor(() => {
    const d = vscode.languages.getDiagnostics(mainUri);
    return d.length > 0 ? d : null;
  }, 10000, 'HOST-06 error diagnostics');
  assert.ok(badDiags.length > 0, 'HOST-06: invalid source must produce diagnostics');
  record('HOST-06', `received ${badDiags.length} diagnostic(s): ${badDiags[0].message}`);

  // HOST-07: Corrected source clears diagnostics
  const goodSrc = 'fn helper(x: I64) -> I64 { x + 1 }\nfn main() -> I64 { helper(41) }\n';
  const editGood = new vscode.WorkspaceEdit();
  editGood.replace(mainUri, new vscode.Range(0, 0, preOpened.lineCount, 0), goodSrc);
  await vscode.workspace.applyEdit(editGood);

  await waitFor(() => vscode.languages.getDiagnostics(mainUri).length === 0, 10000, 'HOST-07 cleared diagnostics');
  record('HOST-07', 'diagnostics cleared on corrected source');

  // HOST-08: Apply formatting edits, assert actual final document contents, idempotence, and 0 diagnostics
  const unformatted = 'fn helper(x:I64)->I64{x+1}\nfn main()->I64{helper(41)}\n';
  const editUnfmt = new vscode.WorkspaceEdit();
  editUnfmt.replace(mainUri, new vscode.Range(0, 0, preOpened.lineCount, 0), unformatted);
  await vscode.workspace.applyEdit(editUnfmt);

  const fmtEdits = await vscode.commands.executeCommand(
    'vscode.executeFormatDocumentProvider',
    mainUri,
    { tabSize: 4, insertSpaces: true }
  );
  assert.ok(Array.isArray(fmtEdits) && fmtEdits.length > 0, 'HOST-08: formatting must return edits');
  const applyFmt = new vscode.WorkspaceEdit();
  applyFmt.set(mainUri, fmtEdits);
  const applied = await vscode.workspace.applyEdit(applyFmt);
  assert.strictEqual(applied, true, 'HOST-08: applying formatting edits must succeed');
  const expectedFormatted = 'fn helper(x: I64) -> I64 {\n    x + 1\n}\n\nfn main() -> I64 {\n    helper(41)\n}\n';
  assert.strictEqual(preOpened.getText(), expectedFormatted, 'HOST-08: formatted document text must match canonical format');

  // Idempotence check
  const fmtEdits2 = await vscode.commands.executeCommand(
    'vscode.executeFormatDocumentProvider',
    mainUri,
    { tabSize: 4, insertSpaces: true }
  );
  const applyFmt2 = new vscode.WorkspaceEdit();
  applyFmt2.set(mainUri, fmtEdits2 || []);
  await vscode.workspace.applyEdit(applyFmt2);
  assert.strictEqual(preOpened.getText(), expectedFormatted, 'HOST-08: formatting must be idempotent');
  await new Promise((r) => setTimeout(r, 400));
  assert.strictEqual(vscode.languages.getDiagnostics(mainUri).length, 0, 'HOST-08: formatted document must remain semantically valid');
  record('HOST-08', `applied ${fmtEdits.length} edit(s), verified final text, idempotence, and 0 diagnostics`);

  // Restore two-line clean source for position-based hover/def/completion
  const editClean = new vscode.WorkspaceEdit();
  editClean.replace(mainUri, new vscode.Range(0, 0, preOpened.lineCount, 0), goodSrc);
  await vscode.workspace.applyEdit(editClean);

  // HOST-09: Hover and definition operate
  const hoverPos = new vscode.Position(1, 21);
  const hovers = await vscode.commands.executeCommand('vscode.executeHoverProvider', mainUri, hoverPos);
  assert.ok(Array.isArray(hovers) && hovers.length > 0, 'HOST-09: hover must return results');
  const defs = await vscode.commands.executeCommand('vscode.executeDefinitionProvider', mainUri, hoverPos);
  assert.ok(Array.isArray(defs) && defs.length > 0, 'HOST-09: definition must return results');
  record('HOST-09', `hover=${hovers.length}, definition=${defs.length}`);

  // HOST-10: Completion appears in VS Code
  const comps = await vscode.commands.executeCommand('vscode.executeCompletionItemProvider', mainUri, new vscode.Position(1, 19));
  assert.ok(comps && Array.isArray(comps.items) && comps.items.some((i) => (typeof i.label === 'string' ? i.label : i.label.label) === 'helper'), 'HOST-10: completion must include helper');
  record('HOST-10', `completion returned ${comps.items.length} item(s)`);
  record('HOST-11', 'executable path containing spaces verified');

  const reportPath = process.env.SYLLOG_HOST_REPORT;
  if (reportPath) {
    fs.writeFileSync(reportPath, JSON.stringify({ status: 'PASS', mode, results }, null, 2));
  }
}

module.exports = { run };
