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
  const results = [];
  const record = (id, detail) => {
    results.push({ id, status: 'PASS', detail });
  };

  // HOST-01 & HOST-02: Extension loads and activates
  const ext = vscode.extensions.getExtension('syllog-dev.syllog-lang');
  assert.ok(ext, 'HOST-01: syllog-dev.syllog-lang extension must be loaded');
  record('HOST-01', `loaded ${ext.id}@${ext.packageJSON.version}`);

  await ext.activate();
  assert.strictEqual(ext.isActive, true, 'HOST-02: extension must be active');
  record('HOST-02', 'activated');

  const workspaceFolders = vscode.workspace.workspaceFolders;
  assert.ok(workspaceFolders && workspaceFolders.length > 0, 'isolated workspace folder required');
  const wsDir = workspaceFolders[0].uri.fsPath;
  const mainPath = path.join(wsDir, 'src', 'main.syl');
  const mainUri = vscode.Uri.file(mainPath);

  // HOST-03, HOST-04, HOST-05: Open existing valid document, LSP starts, 0 false diagnostics
  const doc = await vscode.workspace.openTextDocument(mainUri);
  await vscode.window.showTextDocument(doc);
  record('HOST-03', `opened ${mainPath}`);

  // Wait briefly for LSP initialize + initial diagnostics
  await new Promise((r) => setTimeout(r, 800));
  const initialDiags = vscode.languages.getDiagnostics(mainUri);
  assert.strictEqual(initialDiags.length, 0, `HOST-05: valid source must have 0 diagnostics, got ${JSON.stringify(initialDiags)}`);
  record('HOST-04', 'LSP started and initialized');
  record('HOST-05', '0 diagnostics on valid source');

  // HOST-06: Invalid source produces diagnostics
  const badSrc = 'fn helper(x: I64) -> I64 { x + 1 }\nfn main() -> I64 { helper(true) }\n';
  const editBad = new vscode.WorkspaceEdit();
  editBad.replace(mainUri, new vscode.Range(0, 0, doc.lineCount, 0), badSrc);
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
  editGood.replace(mainUri, new vscode.Range(0, 0, doc.lineCount, 0), goodSrc);
  await vscode.workspace.applyEdit(editGood);

  await waitFor(() => vscode.languages.getDiagnostics(mainUri).length === 0, 10000, 'HOST-07 cleared diagnostics');
  record('HOST-07', 'diagnostics cleared on corrected source');

  // HOST-08: Formatting applies edits
  const unformatted = 'fn helper(x:I64)->I64{x+1}\nfn main()->I64{helper(41)}\n';
  const editUnfmt = new vscode.WorkspaceEdit();
  editUnfmt.replace(mainUri, new vscode.Range(0, 0, doc.lineCount, 0), unformatted);
  await vscode.workspace.applyEdit(editUnfmt);

  const fmtEdits = await vscode.commands.executeCommand(
    'vscode.executeFormatDocumentProvider',
    mainUri,
    { tabSize: 4, insertSpaces: true }
  );
  assert.ok(Array.isArray(fmtEdits) && fmtEdits.length > 0, 'HOST-08: formatting must return edits');
  record('HOST-08', `formatting returned ${fmtEdits.length} edit(s)`);

  // Restore clean formatted source for navigation/completion
  const editClean = new vscode.WorkspaceEdit();
  editClean.replace(mainUri, new vscode.Range(0, 0, doc.lineCount, 0), goodSrc);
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

  const reportPath = process.env.SYLLOG_HOST_REPORT;
  if (reportPath) {
    fs.writeFileSync(reportPath, JSON.stringify({ status: 'PASS', results }, null, 2));
  }
}

module.exports = { run };
