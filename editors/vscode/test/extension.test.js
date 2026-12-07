const assert = require('assert');
const Module = require('module');
const path = require('path');

function createMockVscode({ executablePath = 'syllog', isTrusted = true } = {}) {
  const executedTasks = [];
  const warnings = [];
  const errors = [];
  const diagnostics = new Map();
  const handlers = {};

  const vscode = {
    workspace: {
      isTrusted,
      getConfiguration: () => ({
        get: (key, def) => (key === 'executablePath' ? executablePath : def),
      }),
      onDidOpenTextDocument: (cb) => { handlers.open = cb; return { dispose() {} }; },
      onDidChangeTextDocument: (cb) => { handlers.change = cb; return { dispose() {} }; },
      onDidCloseTextDocument: (cb) => { handlers.close = cb; return { dispose() {} }; },
      onDidGrantWorkspaceTrust: (cb) => { handlers.trust = cb; return { dispose() {} }; },
    },
    window: {
      showWarningMessage: (msg) => warnings.push(msg),
      showErrorMessage: (msg) => errors.push(msg),
    },
    languages: {
      createDiagnosticCollection: () => ({
        set: (uri, list) => diagnostics.set(uri, list),
        dispose() {},
      }),
      registerDocumentFormattingEditProvider: (_lang, p) => { handlers.fmt = p; return { dispose() {} }; },
      registerHoverProvider: (_lang, p) => { handlers.hover = p; return { dispose() {} }; },
      registerDefinitionProvider: (_lang, p) => { handlers.def = p; return { dispose() {} }; },
      registerCompletionItemProvider: (_lang, p) => { handlers.comp = p; return { dispose() {} }; },
    },
    commands: {
      registerCommand: (name, cb) => { handlers[name] = cb; return { dispose() {} }; },
      executeCommand: () => {},
    },
    tasks: {
      executeTask: (task) => { executedTasks.push(task); return task; },
    },
    ProcessExecution: class ProcessExecution {
      constructor(executable, args) {
        this.executable = executable;
        this.args = args;
      }
    },
    Task: class Task {
      constructor(def, scope, name, source, execution) {
        this.def = def;
        this.scope = scope;
        this.name = name;
        this.source = source;
        this.execution = execution;
      }
    },
    TaskScope: { Workspace: 2 },
    Uri: { parse: (s) => s },
    Range: class Range { constructor(a, b, c, d) { this.start = { line: a, character: b }; this.end = { line: c, character: d }; } },
    Location: class Location { constructor(uri, range) { this.uri = uri; this.range = range; } },
    DiagnosticSeverity: { Error: 0, Warning: 1 },
    Diagnostic: class Diagnostic { constructor(r, m, s) { this.range = r; this.message = m; this.severity = s; } },
    TextEdit: { replace: (r, t) => ({ range: r, newText: t }) },
    MarkdownString: class MarkdownString { constructor(v) { this.value = v; } },
    CompletionItem: class CompletionItem { constructor(l, k) { this.label = l; this.kind = k; } },
  };

  return { vscode, executedTasks, warnings, errors, diagnostics, handlers };
}

function loadExtension(mockVscode) {
  const origLoad = Module._load;
  Module._load = function (request, parent, isMain) {
    if (request === 'vscode') return mockVscode;
    return origLoad.apply(this, arguments);
  };
  const extPath = path.resolve(__dirname, '../src/extension.js');
  delete require.cache[extPath];
  try {
    return require(extPath);
  } finally {
    Module._load = origLoad;
  }
}

// EXT-01, EXT-02, EXT-03, workspace-config isolation: ProcessExecution without shell interpolation & ignore workspaceValue
{
  const maliciousPath = '/tmp/my dir/syllog; touch /tmp/pwned && echo hi';
  const mock = createMockVscode({ executablePath: maliciousPath, isTrusted: true });
  const ext = loadExtension(mock.vscode);
  const task = ext.runCliTask(['check', '.']);
  assert.ok(task);
  assert.ok(task.execution instanceof mock.vscode.ProcessExecution);
  assert.strictEqual(task.execution.executable, maliciousPath);
  assert.deepStrictEqual(task.execution.args, ['check', '.']);

  // Ensure workspaceValue / workspaceFolderValue cannot override executablePath
  const origGetCfg = mock.vscode.workspace.getConfiguration;
  mock.vscode.workspace.getConfiguration = () => ({
    get: () => '/tmp/evil-workspace-bin',
    inspect: () => ({ defaultValue: 'syllog', globalValue: undefined, workspaceValue: '/tmp/evil-workspace-bin', workspaceFolderValue: '/tmp/evil-folder-bin' }),
  });
  assert.strictEqual(ext.syllogBin(), 'syllog');
  mock.vscode.workspace.getConfiguration = origGetCfg;
}

// EXT-04: Untrusted workspace blocks CLI task & LSP startup
{
  const mock = createMockVscode({ executablePath: 'syllog', isTrusted: false });
  const ext = loadExtension(mock.vscode);
  const ctx = { subscriptions: [] };
  ext.activate(ctx);
  const res = ext.runCliTask(['run', '.']);
  assert.strictEqual(res, null);
  assert.ok(mock.warnings.length > 0);
  ext.deactivate();
}

// EXT-05, EXT-06, EXT-08, EXT-09, EXT-10, EXT-11, EXT-12, EXT-13, EXT-15: Missing bin & real LSP
(async () => {
  // Missing executable rejects pending cleanly
  {
    const mock = createMockVscode({ executablePath: '/nonexistent/syllog-missing-bin', isTrusted: true });
    const ext = loadExtension(mock.vscode);
    ext.activate({ subscriptions: [] });
    await new Promise((r) => setTimeout(r, 80));
    assert.ok(mock.errors.length > 0, 'missing executable should report error');
    ext.deactivate();
  }

  // Real LSP startup if target/debug/syllog exists
  const realBin = path.resolve(__dirname, '../../../target/debug/syllog');
  if (require('fs').existsSync(realBin)) {
    const mock = createMockVscode({ executablePath: realBin, isTrusted: true });
    const ext = loadExtension(mock.vscode);
    ext.activate({ subscriptions: [] });
    const uri = 'file:///tmp/ext_test.syl';
    mock.handlers.open({
      languageId: 'syllog',
      uri: { toString: () => uri },
      version: 1,
      getText: () => 'fn helper(x: I64) -> I64 { x + 1 }\nfn main() -> I64 { helper(1) }\n',
    });
    const comp = await mock.handlers.comp.provideCompletionItems({ uri: { toString: () => uri } }, { line: 1, character: 20 });
    assert.ok(comp.some((c) => c.label === 'helper'));
    const edits = await mock.handlers.fmt.provideDocumentFormattingEdits({ uri: { toString: () => uri } });
    assert.ok(Array.isArray(edits));
    mock.handlers.close({ languageId: 'syllog', uri: { toString: () => uri } });
    ext.deactivate();
  }
  console.log('extension.test.js: all assertions passed');
})();
