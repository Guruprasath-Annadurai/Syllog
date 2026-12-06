//! Standards-compatible Language Server Protocol (LSP) implementation for Syllog.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use syllog_parser::{Ast, Item, Span};
use syllog_workspace::compile_path_with_overrides;

const MAX_OPEN_DOCUMENTS: usize = 128;
const MAX_DOCUMENT_BYTES: usize = 2 * 1024 * 1024;
const MAX_MESSAGE_BYTES: usize = 8 * 1024 * 1024;
const MAX_HEADER_BYTES: usize = 16 * 1024;

#[derive(Debug, Deserialize)]
struct RpcMessage {
    #[serde(default)]
    id: Option<Value>,
    #[serde(default)]
    method: Option<String>,
    #[serde(default)]
    params: Value,
}

#[derive(Debug, Clone, Serialize)]
struct LspPosition {
    line: usize,
    character: usize,
}

#[derive(Debug, Clone, Serialize)]
struct LspRange {
    start: LspPosition,
    end: LspPosition,
}

#[derive(Debug, Clone)]
struct SymbolEntry {
    name: String,
    kind_name: &'static str,
    lsp_kind: u32,
    detail: String,
    span: Span,
    path: PathBuf,
}

/// Stateful Syllog language server session.
#[derive(Debug, Default)]
pub struct LanguageServer {
    documents: BTreeMap<PathBuf, String>,
    doc_versions: BTreeMap<PathBuf, i64>,
    cancelled: BTreeSet<String>,
    shutdown_requested: bool,
}

impl LanguageServer {
    /// Creates a new empty language server session.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Runs the LSP server over standard input and standard output.
    ///
    /// # Errors
    ///
    /// Returns an error if reading or writing stdio fails.
    pub fn run_stdio() -> anyhow::Result<()> {
        let stdin = io::stdin();
        let stdout = io::stdout();
        let mut reader = BufReader::new(stdin.lock());
        let mut writer = BufWriter::new(stdout.lock());
        Self::new().serve_stream(&mut reader, &mut writer)
    }

    /// Serves JSON-RPC 2.0 `Content-Length` framed messages over `reader` and `writer`.
    ///
    /// # Errors
    ///
    /// Returns an error on malformed framing or I/O failure.
    pub fn serve_stream<R: BufRead, W: Write>(
        &mut self,
        reader: &mut R,
        writer: &mut W,
    ) -> anyhow::Result<()> {
        while let Some(payload) = read_frame(reader)? {
            let message: RpcMessage = serde_json::from_slice(&payload)?;
            let Some(method) = message.method else {
                continue;
            };
            if method == "exit" {
                break;
            }
            if let Some(id) = message.id {
                let id_key = id.to_string();
                if self.cancelled.remove(&id_key) {
                    write_frame(
                        writer,
                        &json!({
                            "jsonrpc": "2.0",
                            "id": id,
                            "error": { "code": -32800, "message": "Request cancelled" }
                        }),
                    )?;
                    continue;
                }
                let result = self.handle_request(&method, &message.params);
                write_frame(
                    writer,
                    &json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": result
                    }),
                )?;
            } else {
                self.handle_notification(&method, &message.params, writer)?;
            }
        }
        Ok(())
    }

    fn handle_request(&mut self, method: &str, params: &Value) -> Value {
        match method {
            "initialize" => json!({
                "capabilities": {
                    "textDocumentSync": 1,
                    "hoverProvider": true,
                    "definitionProvider": true,
                    "documentSymbolProvider": true,
                    "workspaceSymbolProvider": true,
                    "completionProvider": { "triggerCharacters": [":"] },
                    "documentFormattingProvider": true
                },
                "serverInfo": {
                    "name": "syllog-lsp",
                    "version": env!("CARGO_PKG_VERSION")
                }
            }),
            "shutdown" => {
                self.shutdown_requested = true;
                Value::Null
            }
            "textDocument/hover" => self.hover(params),
            "textDocument/definition" => self.definition(params),
            "textDocument/documentSymbol" => self.document_symbols(params),
            "workspace/symbol" => self.workspace_symbols(params),
            "textDocument/completion" => self.completion(params),
            "textDocument/formatting" => self.formatting(params),
            _ => Value::Null,
        }
    }

    fn handle_notification<W: Write>(
        &mut self,
        method: &str,
        params: &Value,
        writer: &mut W,
    ) -> anyhow::Result<()> {
        match method {
            "$/cancelRequest" => {
                if let Some(id) = params.get("id") {
                    self.cancelled.insert(id.to_string());
                }
            }
            "textDocument/didOpen" => {
                if let (Some(uri), Some(text)) = (
                    params.pointer("/textDocument/uri").and_then(Value::as_str),
                    params.pointer("/textDocument/text").and_then(Value::as_str),
                ) && let Some(path) = uri_to_path(uri)
                {
                    let version = params
                        .pointer("/textDocument/version")
                        .and_then(Value::as_i64);
                    self.insert_document(path.clone(), text.to_owned(), version);
                    self.publish_diagnostics(&path, writer)?;
                }
            }
            "textDocument/didChange" => {
                if let Some(uri) = params.pointer("/textDocument/uri").and_then(Value::as_str)
                    && let Some(text) = params
                        .pointer("/contentChanges/0/text")
                        .and_then(Value::as_str)
                    && let Some(path) = uri_to_path(uri)
                {
                    let version = params
                        .pointer("/textDocument/version")
                        .and_then(Value::as_i64);
                    if self.insert_document(path.clone(), text.to_owned(), version) {
                        self.publish_diagnostics(&path, writer)?;
                    }
                }
            }
            "textDocument/didSave" => {
                if let Some(uri) = params.pointer("/textDocument/uri").and_then(Value::as_str)
                    && let Some(path) = uri_to_path(uri)
                {
                    self.publish_diagnostics(&path, writer)?;
                }
            }
            "textDocument/didClose" => {
                if let Some(uri) = params.pointer("/textDocument/uri").and_then(Value::as_str)
                    && let Some(path) = uri_to_path(uri)
                {
                    self.documents.remove(&path);
                    self.doc_versions.remove(&path);
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn insert_document(&mut self, path: PathBuf, text: String, version: Option<i64>) -> bool {
        if text.len() > MAX_DOCUMENT_BYTES {
            return false;
        }
        if let (Some(new_ver), Some(&prev_ver)) = (version, self.doc_versions.get(&path))
            && new_ver < prev_ver
        {
            return false;
        }
        if !self.documents.contains_key(&path) && self.documents.len() >= MAX_OPEN_DOCUMENTS {
            if let Some(oldest) = self.documents.keys().next().cloned() {
                self.documents.remove(&oldest);
                self.doc_versions.remove(&oldest);
            }
        }
        if let Some(v) = version {
            self.doc_versions.insert(path.clone(), v);
        }
        self.documents.insert(path, text);
        true
    }

    fn publish_diagnostics<W: Write>(&self, path: &Path, writer: &mut W) -> anyhow::Result<()> {
        let Ok(compilation) = compile_path_with_overrides(path, &self.documents) else {
            return Ok(());
        };
        let canonical_doc = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        let mut by_file: BTreeMap<PathBuf, Vec<Value>> = BTreeMap::new();
        by_file.insert(path.to_path_buf(), Vec::new());

        let report = compilation.editor_report();
        for diag in report.diagnostics {
            let target_path = if diag.file == "<package>" || diag.file.is_empty() {
                path.to_path_buf()
            } else {
                let candidate = PathBuf::from(&diag.file);
                let resolved = if candidate.is_absolute() {
                    candidate
                } else {
                    compilation.root.join(&diag.file)
                };
                let resolved_canon = resolved.canonicalize().unwrap_or_else(|_| resolved.clone());
                if resolved_canon == canonical_doc {
                    path.to_path_buf()
                } else {
                    resolved
                }
            };
            let source = self
                .documents
                .get(&target_path)
                .map(String::as_str)
                .or_else(|| compilation.source_texts.get(&diag.file).map(String::as_str))
                .unwrap_or("");
            let range = editor_range_to_lsp(
                source,
                diag.range.start.line,
                diag.range.start.column,
                diag.range.end.line,
                diag.range.end.column,
            );
            let severity = if diag.severity == "warning" { 2 } else { 1 };
            by_file.entry(target_path).or_default().push(json!({
                "range": range,
                "severity": severity,
                "code": diag.code,
                "source": "syllog",
                "message": diag.message
            }));
        }

        for (file_path, diagnostics) in by_file {
            write_frame(
                writer,
                &json!({
                    "jsonrpc": "2.0",
                    "method": "textDocument/publishDiagnostics",
                    "params": {
                        "uri": path_to_uri(&file_path),
                        "diagnostics": diagnostics
                    }
                }),
            )?;
        }
        Ok(())
    }

    fn hover(&self, params: &Value) -> Value {
        let Some((path, line, character)) = text_doc_position(params) else {
            return Value::Null;
        };
        let Some(text) = self.read_doc(&path) else {
            return Value::Null;
        };
        let Some(word) = identifier_at(&text, line, character) else {
            return Value::Null;
        };
        let symbols = self.collect_symbols_for(&path);
        if let Some(sym) = symbols.into_iter().find(|s| s.name == word) {
            return json!({
                "contents": {
                    "kind": "markdown",
                    "value": format!("```syllog\n{}\n```\n*Syllog {}*", sym.detail, sym.kind_name)
                }
            });
        }
        Value::Null
    }

    fn definition(&self, params: &Value) -> Value {
        let Some((path, line, character)) = text_doc_position(params) else {
            return Value::Null;
        };
        let Some(text) = self.read_doc(&path) else {
            return Value::Null;
        };
        let Some(word) = identifier_at(&text, line, character) else {
            return Value::Null;
        };
        let symbols = self.collect_symbols_for(&path);
        if let Some(sym) = symbols.into_iter().find(|s| s.name == word) {
            let target_src = self.read_doc(&sym.path).unwrap_or_default();
            let range = span_to_lsp_range(&target_src, sym.span);
            return json!({
                "uri": path_to_uri(&sym.path),
                "range": range
            });
        }
        Value::Null
    }

    fn document_symbols(&self, params: &Value) -> Value {
        let Some(uri) = params.pointer("/textDocument/uri").and_then(Value::as_str) else {
            return json!([]);
        };
        let Some(path) = uri_to_path(uri) else {
            return json!([]);
        };
        let Some(text) = self.read_doc(&path) else {
            return json!([]);
        };
        let Ok(ast) = syllog_parser::parse_syl(&text) else {
            return json!([]);
        };
        let syms = extract_ast_symbols(&path, &ast);
        let mapped: Vec<Value> = syms
            .into_iter()
            .map(|s| {
                let range = span_to_lsp_range(&text, s.span);
                json!({
                    "name": s.name,
                    "detail": s.detail,
                    "kind": s.lsp_kind,
                    "range": range,
                    "selectionRange": range
                })
            })
            .collect();
        Value::Array(mapped)
    }

    fn workspace_symbols(&self, params: &Value) -> Value {
        let query = params
            .get("query")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_lowercase();
        let mut results = Vec::new();
        for (path, text) in &self.documents {
            if let Ok(ast) = syllog_parser::parse_syl(text) {
                for s in extract_ast_symbols(path, &ast) {
                    if query.is_empty() || s.name.to_lowercase().contains(&query) {
                        let range = span_to_lsp_range(text, s.span);
                        results.push(json!({
                            "name": s.name,
                            "kind": s.lsp_kind,
                            "location": {
                                "uri": path_to_uri(&s.path),
                                "range": range
                            }
                        }));
                    }
                }
            }
        }
        Value::Array(results)
    }

    fn completion(&self, params: &Value) -> Value {
        let mut items = Vec::new();
        for kw in [
            "fn", "let", "return", "match", "enum", "type", "pub", "use", "module", "I64", "U64",
            "Bool", "true", "false",
        ] {
            items.push(json!({
                "label": kw,
                "kind": 14
            }));
        }
        if let Some((path, _, _)) = text_doc_position(params) {
            for sym in self.collect_symbols_for(&path) {
                items.push(json!({
                    "label": sym.name,
                    "kind": if sym.lsp_kind == 12 { 3 } else { 22 },
                    "detail": sym.detail
                }));
            }
        }
        Value::Array(items)
    }

    fn formatting(&self, params: &Value) -> Value {
        let Some(uri) = params.pointer("/textDocument/uri").and_then(Value::as_str) else {
            return Value::Null;
        };
        let Some(path) = uri_to_path(uri) else {
            return Value::Null;
        };
        let Some(text) = self.read_doc(&path) else {
            return Value::Null;
        };
        let Ok(formatted) = syllog_fmt::format_source(&text) else {
            return Value::Null;
        };
        let end_pos = offset_to_lsp_position(&text, text.len());
        json!([{
            "range": {
                "start": { "line": 0, "character": 0 },
                "end": end_pos
            },
            "newText": formatted
        }])
    }

    fn read_doc(&self, path: &Path) -> Option<String> {
        if let Some(text) = self.documents.get(path) {
            return Some(text.clone());
        }
        std::fs::read_to_string(path).ok()
    }

    fn collect_symbols_for(&self, path: &Path) -> Vec<SymbolEntry> {
        let mut out = Vec::new();
        if let Some(text) = self.read_doc(path)
            && let Ok(ast) = syllog_parser::parse_syl(&text)
        {
            out.extend(extract_ast_symbols(path, &ast));
        }
        for (doc_path, text) in &self.documents {
            if doc_path != path
                && let Ok(ast) = syllog_parser::parse_syl(text)
            {
                out.extend(extract_ast_symbols(doc_path, &ast));
            }
        }
        out
    }
}

fn extract_ast_symbols(path: &Path, ast: &Ast) -> Vec<SymbolEntry> {
    let mut out = Vec::new();
    for item in &ast.items {
        match item {
            Item::Function(f) => out.push(SymbolEntry {
                name: f.name.clone(),
                kind_name: "function",
                lsp_kind: 12,
                detail: format!("fn {}(...)", f.name),
                span: f.span,
                path: path.to_path_buf(),
            }),
            Item::Enum(e) => out.push(SymbolEntry {
                name: e.name.clone(),
                kind_name: "enum",
                lsp_kind: 10,
                detail: format!("enum {}", e.name),
                span: e.span,
                path: path.to_path_buf(),
            }),
            Item::Struct(s) => out.push(SymbolEntry {
                name: s.name.clone(),
                kind_name: "struct",
                lsp_kind: 23,
                detail: format!("struct {}", s.name),
                span: s.span,
                path: path.to_path_buf(),
            }),
            Item::State(s) => out.push(SymbolEntry {
                name: s.name.clone(),
                kind_name: "state",
                lsp_kind: 23,
                detail: format!("state {}", s.name),
                span: s.span,
                path: path.to_path_buf(),
            }),
            Item::Agent(a) => out.push(SymbolEntry {
                name: a.name.clone(),
                kind_name: "agent",
                lsp_kind: 5,
                detail: format!("agent {}", a.name),
                span: a.span,
                path: path.to_path_buf(),
            }),
            Item::Pipeline(p) => out.push(SymbolEntry {
                name: p.name.clone(),
                kind_name: "pipeline",
                lsp_kind: 5,
                detail: format!("pipeline {}", p.name),
                span: p.span,
                path: path.to_path_buf(),
            }),
            Item::SafetyBound(b) => out.push(SymbolEntry {
                name: b.name.clone(),
                kind_name: "safety_bound",
                lsp_kind: 5,
                detail: format!("safety_bound {}", b.name),
                span: b.span,
                path: path.to_path_buf(),
            }),
        }
    }
    out
}

fn text_doc_position(params: &Value) -> Option<(PathBuf, usize, usize)> {
    let uri = params
        .pointer("/textDocument/uri")
        .and_then(Value::as_str)?;
    let path = uri_to_path(uri)?;
    let line = usize::try_from(params.pointer("/position/line")?.as_u64()?).ok()?;
    let character = usize::try_from(params.pointer("/position/character")?.as_u64()?).ok()?;
    Some((path, line, character))
}

fn identifier_at(text: &str, line: usize, utf16_col: usize) -> Option<String> {
    let line_str = text.lines().nth(line)?;
    let mut utf16_acc = 0_usize;
    let mut byte_idx = line_str.len();
    for (idx, ch) in line_str.char_indices() {
        let next_acc = utf16_acc + ch.len_utf16();
        if utf16_col < next_acc {
            byte_idx = idx;
            break;
        }
        utf16_acc = next_acc;
    }
    let bytes = line_str.as_bytes();
    let mut start = byte_idx.min(bytes.len());
    while start > 0 && is_word_byte(bytes[start - 1]) {
        start -= 1;
    }
    let mut end = byte_idx.min(bytes.len());
    while end < bytes.len() && is_word_byte(bytes[end]) {
        end += 1;
    }
    (start < end).then(|| line_str[start..end].to_owned())
}

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn editor_range_to_lsp(
    source: &str,
    start_line: usize,
    start_col: usize,
    end_line: usize,
    end_col: usize,
) -> LspRange {
    let start_utf16 = utf8_col_to_utf16(source, start_line, start_col);
    let end_utf16 = utf8_col_to_utf16(source, end_line, end_col);
    LspRange {
        start: LspPosition {
            line: start_line,
            character: start_utf16,
        },
        end: LspPosition {
            line: end_line,
            character: end_utf16,
        },
    }
}

fn utf8_col_to_utf16(source: &str, line: usize, char_col: usize) -> usize {
    let Some(line_str) = source.lines().nth(line) else {
        return char_col;
    };
    line_str.chars().take(char_col).map(char::len_utf16).sum()
}

fn span_to_lsp_range(source: &str, span: Span) -> LspRange {
    let start_line = span.line.saturating_sub(1);
    let start_col = span.column.saturating_sub(1);
    let end_line = span.end_line.saturating_sub(1);
    let end_col = span.end_column.saturating_sub(1);
    editor_range_to_lsp(source, start_line, start_col, end_line, end_col)
}

fn offset_to_lsp_position(text: &str, byte_offset: usize) -> LspPosition {
    let prefix = &text[..byte_offset.min(text.len())];
    let line = prefix.bytes().filter(|&b| b == b'\n').count();
    let last_line = prefix.rsplit('\n').next().unwrap_or("");
    let character = last_line.chars().map(char::len_utf16).sum();
    LspPosition { line, character }
}

/// Converts a `file://` URI into a filesystem [`PathBuf`].
///
/// Rejects non-`file://` URIs, UNC network hosts, and invalid percent-encodings.
#[must_use]
pub fn uri_to_path(uri: &str) -> Option<PathBuf> {
    let rest = uri.strip_prefix("file://")?;
    let path_part = if let Some(after_localhost) = rest.strip_prefix("localhost/") {
        format!("/{after_localhost}")
    } else if rest.starts_with('/') {
        rest.to_owned()
    } else {
        // Allow `file://C:/...` Windows drive form, reject UNC `file://server/share/...`
        let bytes = rest.as_bytes();
        if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
            rest.to_owned()
        } else {
            return None;
        }
    };
    let decoded = percent_decode(&path_part)?;
    let dbytes = decoded.as_bytes();
    let normalized = if dbytes.len() >= 3
        && dbytes[0] == b'/'
        && dbytes[1].is_ascii_alphabetic()
        && dbytes[2] == b':'
    {
        &decoded[1..]
    } else {
        &decoded
    };
    Some(PathBuf::from(normalized))
}

/// Converts a filesystem [`Path`] into a `file://` URI with percent-encoding.
#[must_use]
pub fn path_to_uri(path: &Path) -> String {
    let raw = path.to_string_lossy().replace('\\', "/");
    let encoded = percent_encode_path(&raw);
    if encoded.starts_with('/') {
        format!("file://{encoded}")
    } else {
        format!("file:///{encoded}")
    }
}

fn percent_decode(input: &str) -> Option<String> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                return None;
            }
            let hi = hex_val(bytes[i + 1])?;
            let lo = hex_val(bytes[i + 2])?;
            out.push((hi << 4) | lo);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn percent_encode_path(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.bytes() {
        let keep =
            b.is_ascii_alphanumeric() || matches!(b, b'/' | b'-' | b'_' | b'.' | b':' | b'~');
        if keep {
            out.push(b as char);
        } else {
            use std::fmt::Write as _;
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

fn read_frame<R: BufRead>(reader: &mut R) -> anyhow::Result<Option<Vec<u8>>> {
    let mut content_length: Option<usize> = None;
    let mut header_bytes = 0_usize;
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line)?;
        if n == 0 {
            return Ok(None);
        }
        header_bytes = header_bytes.saturating_add(n);
        if header_bytes > MAX_HEADER_BYTES {
            anyhow::bail!("LSP header exceeds maximum allowed size");
        }
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if trimmed.is_empty() {
            break;
        }
        if let Some(val) = trimmed.strip_prefix("Content-Length:") {
            content_length = Some(val.trim().parse()?);
        }
    }
    let len = content_length.ok_or_else(|| anyhow::anyhow!("missing Content-Length header"))?;
    if len > MAX_MESSAGE_BYTES {
        anyhow::bail!("LSP message exceeds maximum allowed size");
    }
    let mut buf = vec![0_u8; len];
    reader.read_exact(&mut buf)?;
    Ok(Some(buf))
}

fn write_frame<W: Write>(writer: &mut W, value: &Value) -> anyhow::Result<()> {
    let body = serde_json::to_vec(value)?;
    write!(writer, "Content-Length: {}\r\n\r\n", body.len())?;
    writer.write_all(&body)?;
    writer.flush()?;
    Ok(())
}
