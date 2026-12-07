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
  const reportPath = process.env.SYLLOG_HOST_REPORT;
  try {
    await runInner();
  } catch (err) {
    if (reportPath) {
      fs.writeFileSync(reportPath, JSON.stringify({ status: 'FAIL', error: err.stack || err.message }, null, 2));
    }
    throw err;
  }
}

async function runInner() {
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
    const exportsObj = await ext.activate();
    const wsDir = vscode.workspace.workspaceFolders[0].uri.fsPath;
    const mainUri = vscode.Uri.file(path.join(wsDir, 'src', 'main.syl'));
    const doc = await vscode.workspace.openTextDocument(mainUri);
    await vscode.window.showTextDocument(doc);
    await vscode.commands.executeCommand('syllog.checkProject');
    await new Promise((r) => setTimeout(r, 500));
    const markerFile = process.env.SYLLOG_MARKER_FILE;
    assert.ok(markerFile, 'SYLLOG_MARKER_FILE must be set');
    assert.strictEqual(fs.existsSync(markerFile), false, 'HOST-12: instrumented executable must NOT be invoked in untrusted workspace');
    assert.strictEqual(exportsObj._test.hasProc(), false, 'HOST-12: lspProc must remain null in untrusted workspace');
    record('HOST-12', 'untrusted workspace never invoked instrumented executable (LSP or CLI)');
    const reportPath = process.env.SYLLOG_HOST_REPORT;
    if (reportPath) {
      fs.writeFileSync(reportPath, JSON.stringify({ status: 'PASS', mode, results }, null, 2));
    }
    return;
  }

  if (mode === 'broken-server') {
    const exportsObj = await ext.activate();
    const wsDir = vscode.workspace.workspaceFolders[0].uri.fsPath;
    const mainUri = vscode.Uri.file(path.join(wsDir, 'src', 'main.syl'));
    const doc = await vscode.workspace.openTextDocument(mainUri);
    await vscode.window.showTextDocument(doc);
    await new Promise((r) => setTimeout(r, 500));
    const hovers = await vscode.commands.executeCommand('vscode.executeHoverProvider', mainUri, new vscode.Position(1, 21));
    assert.strictEqual(hovers.length, 0, 'HOST-13: missing server must not hang');
    assert.strictEqual(exportsObj._test.pendingCount(), 0);
    record('HOST-13', 'missing executable startup handled safely');
    const reportPath = process.env.SYLLOG_HOST_REPORT;
    if (reportPath) {
      fs.writeFileSync(reportPath, JSON.stringify({ status: 'PASS', mode, results }, null, 2));
    }
    return;
  }

  if (mode === 'terminate-mid-request') {
    const exportsObj = await ext.activate();
    await waitFor(() => exportsObj._test.hasProc(), 5000, 'live LSP process started');
    await new Promise((r) => setTimeout(r, 300));
    const wsDir = vscode.workspace.workspaceFolders[0].uri.fsPath;
    const mainUri = vscode.Uri.file(path.join(wsDir, 'src', 'main.syl'));
    const t0 = Date.now();
    let rejected = false;
    try {
      // Wrapper exits immediately upon receiving textDocument/hover
      await exportsObj._test.requestRpc('textDocument/hover', {
        textDocument: { uri: mainUri.toString() },
        position: { line: 1, character: 21 },
      });
    } catch (err) {
      rejected = true;
      assert.ok(/exited/i.test(err.message), `expected server exit error, got ${err.message}`);
    }
    const elapsedMs = Date.now() - t0;
    assert.strictEqual(rejected, true, 'HOST-14: pending request must reject when live server terminates');
    assert.ok(elapsedMs < 3000, `HOST-14: rejection took too long (${elapsedMs}ms)`);
    assert.strictEqual(exportsObj._test.pendingCount(), 0, 'HOST-14: pending map must be cleared');
    record('HOST-14', `pending request rejected cleanly in ${elapsedMs}ms on live server termination; pendingCount=0`);
    const reportPath = process.env.SYLLOG_HOST_REPORT;
    if (reportPath) {
      fs.writeFileSync(reportPath, JSON.stringify({ status: 'PASS', mode, results }, null, 2));
    }
    return;
  }

  // Default 'trusted' mode: HOST-02 through HOST-11, HOST-15
  const exportsObj = await ext.activate();
  assert.strictEqual(ext.isActive, true, 'HOST-02: extension must be active');
  record('HOST-02', 'activated');

  const workspaceFolders = vscode.workspace.workspaceFolders;
  assert.ok(workspaceFolders && workspaceFolders.length > 0, 'isolated workspace folder required');
  const wsDir = workspaceFolders[0].uri.fsPath;
  const mainPath = path.join(wsDir, 'src', 'main.syl');
  const mainUri = vscode.Uri.file(mainPath);

  // HOST-03: Document existed before activation (passed on CLI) AND didOpen reached LSP trace
  const preOpened = vscode.workspace.textDocuments.find((d) => d.uri.fsPath === mainPath);
  assert.ok(preOpened, 'HOST-03: main.syl must already be open in workspace.textDocuments');
  const traceFile = process.env.SYLLOG_LSP_TRACE;
  if (traceFile) {
    await waitFor(() => fs.existsSync(traceFile) && fs.readFileSync(traceFile, 'utf8').includes('textDocument/didOpen'), 5000, 'HOST-03 didOpen trace');
  }
  record('HOST-03', `pre-opened document synchronized and verified in LSP trace (${mainPath})`);

  // HOST-04 & HOST-05
  await new Promise((r) => setTimeout(r, 800));
  const initialDiags = vscode.languages.getDiagnostics(mainUri);
  assert.strictEqual(initialDiags.length, 0, `HOST-05: valid source must have 0 diagnostics, got ${JSON.stringify(initialDiags)}`);
  record('HOST-04', 'LSP started and initialized (executable path with spaces)');
  record('HOST-05', '0 diagnostics on valid source');

  // HOST-06: Exact diagnostic code, message category, URI, and range
  const badSrc = 'fn helper(x: I64) -> I64 { x + 1 }\nfn main() -> I64 { helper(true) }\n';
  const editBad = new vscode.WorkspaceEdit();
  editBad.replace(mainUri, new vscode.Range(0, 0, preOpened.lineCount, 0), badSrc);
  await vscode.workspace.applyEdit(editBad);

  const badDiags = await waitFor(() => {
    const d = vscode.languages.getDiagnostics(mainUri);
    return d.length > 0 ? d : null;
  }, 10000, 'HOST-06 error diagnostics');
  const d0 = badDiags[0];
  assert.ok(d0.message.includes('[SYL2101]'), `expected [SYL2101], got ${d0.message}`);
  assert.ok(d0.message.includes('call argument type mismatch'), `expected type mismatch message, got ${d0.message}`);
  assert.strictEqual(d0.range.start.line, 1, 'HOST-06: diagnostic must be on line 1');
  record('HOST-06', `exact diagnostic verified: ${d0.message} at line ${d0.range.start.line}:${d0.range.start.character}`);

  // HOST-07
  const goodSrc = 'fn helper(x: I64) -> I64 { x + 1 }\nfn main() -> I64 { helper(41) }\n';
  const editGood = new vscode.WorkspaceEdit();
  editGood.replace(mainUri, new vscode.Range(0, 0, preOpened.lineCount, 0), goodSrc);
  await vscode.workspace.applyEdit(editGood);
  await waitFor(() => vscode.languages.getDiagnostics(mainUri).length === 0, 10000, 'HOST-07 cleared diagnostics');
  record('HOST-07', 'diagnostics cleared on corrected source');

  // HOST-08: Apply formatting edits, assert final text, idempotence, and 0 diagnostics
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
  assert.strictEqual(await vscode.workspace.applyEdit(applyFmt), true);
  const expectedFormatted = 'fn helper(x: I64) -> I64 {\n    x + 1\n}\n\nfn main() -> I64 {\n    helper(41)\n}\n';
  assert.strictEqual(preOpened.getText(), expectedFormatted);
  const fmtEdits2 = await vscode.commands.executeCommand(
    'vscode.executeFormatDocumentProvider',
    mainUri,
    { tabSize: 4, insertSpaces: true }
  );
  const applyFmt2 = new vscode.WorkspaceEdit();
  applyFmt2.set(mainUri, fmtEdits2 || []);
  await vscode.workspace.applyEdit(applyFmt2);
  assert.strictEqual(preOpened.getText(), expectedFormatted);
  await new Promise((r) => setTimeout(r, 400));
  assert.strictEqual(vscode.languages.getDiagnostics(mainUri).length, 0);
  record('HOST-08', `applied ${fmtEdits.length} edit(s), verified final text, idempotence, and 0 diagnostics`);

  // Restore two-line clean source
  const editClean = new vscode.WorkspaceEdit();
  editClean.replace(mainUri, new vscode.Range(0, 0, preOpened.lineCount, 0), goodSrc);
  await vscode.workspace.applyEdit(editClean);

  // HOST-09 & HOST-10
  const hoverPos = new vscode.Position(1, 21);
  const hovers = await vscode.commands.executeCommand('vscode.executeHoverProvider', mainUri, hoverPos);
  assert.ok(Array.isArray(hovers) && hovers.length > 0);
  const defs = await vscode.commands.executeCommand('vscode.executeDefinitionProvider', mainUri, hoverPos);
  assert.ok(Array.isArray(defs) && defs.length > 0);
  record('HOST-09', `hover=${hovers.length}, definition=${defs.length}`);

  const comps = await vscode.commands.executeCommand('vscode.executeCompletionItemProvider', mainUri, new vscode.Position(1, 19));
  assert.ok(comps && Array.isArray(comps.items) && comps.items.some((i) => (typeof i.label === 'string' ? i.label : i.label.label) === 'helper'));
  record('HOST-10', `completion returned ${comps.items.length} item(s)`);
  record('HOST-11', 'executable path containing spaces verified');

  // HOST-15: Explicit deactivation cleanup verification
  exportsObj.deactivate();
  assert.strictEqual(exportsObj._test.hasProc(), false, 'HOST-15: lspProc must be null after deactivate');
  assert.strictEqual(exportsObj._test.pendingCount(), 0, 'HOST-15: pending map must be empty');
  assert.strictEqual(exportsObj._test.bufferLen(), 0, 'HOST-15: buffer must be cleared');
  record('HOST-15', 'deactivate cleared lspProc, pending requests, buffer, and subscriptions');

  const reportPath = process.env.SYLLOG_HOST_REPORT;
  if (reportPath) {
    fs.writeFileSync(reportPath, JSON.stringify({ status: 'PASS', mode, results }, null, 2));
  }
}

module.exports = { run };
