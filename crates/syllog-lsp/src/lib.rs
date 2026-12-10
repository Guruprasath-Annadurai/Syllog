//! Standards-compatible Language Server Protocol (LSP) implementation for Syllog.
//!
//! Features concurrent transport processing, a bounded worker pool and request queue,
//! cooperative cancellation tokens (`$/cancelRequest`), document-version snapshots with
//! stale-result suppression, serialized response writing, and graceful shutdown.

use std::collections::{BTreeMap, VecDeque};
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use syllog_compiler::CancellationPredicate;
use syllog_parser::{Ast, Item, Span};
use syllog_workspace::compile_path_with_overrides_cancellable;

const MAX_OPEN_DOCUMENTS: usize = 128;
const MAX_DOCUMENT_BYTES: usize = 2 * 1024 * 1024;
const MAX_MESSAGE_BYTES: usize = 8 * 1024 * 1024;
const MAX_HEADER_BYTES: usize = 16 * 1024;
const DEFAULT_WORKER_COUNT: usize = 4;
const DEFAULT_MAX_QUEUE_LEN: usize = 64;
const DEFAULT_MAX_CANCELLED_IDS: usize = 256;

/// Cooperative cancellation token shared between the transport loop and worker tasks.
#[derive(Debug, Clone, Default)]
pub struct CancellationToken {
    cancelled: Arc<AtomicBool>,
}

impl CancellationToken {
    /// Creates a new uncancelled token.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Signals cancellation to any worker observing this token.
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
    }

    /// Returns `true` if cancellation has been requested.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Acquire)
    }
}

/// Configuration bounds for [`LanguageServer`].
#[derive(Debug, Clone, Copy)]
pub struct ServerConfig {
    /// Number of worker threads executing requests and diagnostics.
    pub worker_count: usize,
    /// Maximum number of queued tasks waiting for a worker.
    pub max_queue_len: usize,
    /// Maximum number of unknown/pre-arrival cancelled request IDs retained.
    pub max_cancelled_ids: usize,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            worker_count: DEFAULT_WORKER_COUNT,
            max_queue_len: DEFAULT_MAX_QUEUE_LEN,
            max_cancelled_ids: DEFAULT_MAX_CANCELLED_IDS,
        }
    }
}

/// Optional deterministic hook invoked when a worker begins active execution of a task.
pub type ActiveHook = Arc<dyn Fn(&str, &CancellationToken) + Send + Sync>;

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

#[derive(Debug, Clone)]
struct DocumentSnapshot {
    documents: BTreeMap<PathBuf, String>,
}

#[derive(Debug, Default)]
struct DocumentStore {
    documents: BTreeMap<PathBuf, String>,
    doc_versions: BTreeMap<PathBuf, i64>,
    doc_generations: BTreeMap<PathBuf, u64>,
    active_diag_tokens: BTreeMap<PathBuf, CancellationToken>,
    next_generation: u64,
}

impl DocumentStore {
    fn open_or_change(
        &mut self,
        path: PathBuf,
        text: String,
        version: Option<i64>,
    ) -> Option<(u64, CancellationToken, DocumentSnapshot)> {
        if text.len() > MAX_DOCUMENT_BYTES {
            return None;
        }
        if let (Some(new_ver), Some(&prev_ver)) = (version, self.doc_versions.get(&path))
            && new_ver < prev_ver
        {
            return None;
        }
        if !self.documents.contains_key(&path)
            && self.documents.len() >= MAX_OPEN_DOCUMENTS
            && let Some(oldest) = self.documents.keys().next().cloned()
        {
            self.documents.remove(&oldest);
            self.doc_versions.remove(&oldest);
            self.doc_generations.remove(&oldest);
            if let Some(tok) = self.active_diag_tokens.remove(&oldest) {
                tok.cancel();
            }
        }
        if let Some(v) = version {
            self.doc_versions.insert(path.clone(), v);
        }
        self.documents.insert(path.clone(), text);
        self.next_generation = self.next_generation.saturating_add(1);
        let generation = self.next_generation;
        self.doc_generations.insert(path.clone(), generation);

        if let Some(prev_tok) = self.active_diag_tokens.remove(&path) {
            prev_tok.cancel();
        }
        let diag_token = CancellationToken::new();
        self.active_diag_tokens.insert(path, diag_token.clone());

        Some((generation, diag_token, self.snapshot()))
    }

    fn save(&mut self, path: &Path) -> (u64, CancellationToken, DocumentSnapshot) {
        self.next_generation = self.next_generation.saturating_add(1);
        let generation = self.next_generation;
        self.doc_generations.insert(path.to_path_buf(), generation);
        if let Some(prev_tok) = self.active_diag_tokens.remove(path) {
            prev_tok.cancel();
        }
        let diag_token = CancellationToken::new();
        self.active_diag_tokens
            .insert(path.to_path_buf(), diag_token.clone());
        (generation, diag_token, self.snapshot())
    }

    fn close(&mut self, path: &Path) {
        self.documents.remove(path);
        self.doc_versions.remove(path);
        self.doc_generations.remove(path);
        if let Some(prev_tok) = self.active_diag_tokens.remove(path) {
            prev_tok.cancel();
        }
    }

    fn snapshot(&self) -> DocumentSnapshot {
        DocumentSnapshot {
            documents: self.documents.clone(),
        }
    }

    fn is_current(&self, path: &Path, expected_gen: u64) -> bool {
        self.doc_generations.get(path).copied() == Some(expected_gen)
    }
}

#[derive(Debug)]
struct RequestRegistry {
    in_flight: BTreeMap<String, CancellationToken>,
    pre_cancelled: VecDeque<String>,
    max_cancelled_ids: usize,
}

impl RequestRegistry {
    fn new(max_cancelled_ids: usize) -> Self {
        Self {
            in_flight: BTreeMap::new(),
            pre_cancelled: VecDeque::new(),
            max_cancelled_ids: max_cancelled_ids.max(1),
        }
    }

    fn register(&mut self, id_key: &str) -> CancellationToken {
        let token = CancellationToken::new();
        if let Some(pos) = self.pre_cancelled.iter().position(|k| k == id_key) {
            self.pre_cancelled.remove(pos);
            token.cancel();
        }
        self.in_flight.insert(id_key.to_owned(), token.clone());
        token
    }

    fn cancel(&mut self, id_key: &str) {
        if let Some(token) = self.in_flight.get(id_key) {
            token.cancel();
            return;
        }
        if !self.pre_cancelled.iter().any(|k| k == id_key) {
            if self.pre_cancelled.len() >= self.max_cancelled_ids {
                self.pre_cancelled.pop_front();
            }
            self.pre_cancelled.push_back(id_key.to_owned());
        }
    }

    fn complete(&mut self, id_key: &str) {
        self.in_flight.remove(id_key);
    }
}

enum Task {
    Request {
        id: Value,
        id_key: String,
        method: String,
        params: Value,
        snapshot: DocumentSnapshot,
        target_path: Option<PathBuf>,
        expected_gen: Option<u64>,
        token: CancellationToken,
    },
    Diagnostics {
        path: PathBuf,
        expected_gen: u64,
        snapshot: DocumentSnapshot,
        token: CancellationToken,
    },
}

#[derive(Default)]
struct TaskQueueState {
    queue: VecDeque<Task>,
    active_workers: usize,
    draining: bool,
    closed: bool,
}

struct TaskQueue {
    state: Mutex<TaskQueueState>,
    cv: Condvar,
    max_len: usize,
}

impl TaskQueue {
    fn new(max_len: usize) -> Self {
        Self {
            state: Mutex::new(TaskQueueState::default()),
            cv: Condvar::new(),
            max_len: max_len.max(1),
        }
    }

    fn try_push(&self, task: Task) -> bool {
        let mut guard = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if guard.closed || guard.draining || guard.queue.len() >= self.max_len {
            return false;
        }
        guard.queue.push_back(task);
        self.cv.notify_one();
        true
    }

    fn pop(&self) -> Option<Task> {
        let mut guard = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        loop {
            if let Some(task) = guard.queue.pop_front() {
                guard.active_workers += 1;
                return Some(task);
            }
            if guard.closed || guard.draining {
                return None;
            }
            guard = self
                .cv
                .wait(guard)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
        }
    }

    fn finish_task(&self) {
        let mut guard = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.active_workers = guard.active_workers.saturating_sub(1);
        if guard.queue.is_empty() && guard.active_workers == 0 {
            self.cv.notify_all();
        }
    }

    fn wait_idle(&self) {
        let mut guard = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        while !guard.queue.is_empty() || guard.active_workers > 0 {
            guard = self
                .cv
                .wait(guard)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
        }
    }

    fn close_and_drain(&self) {
        let mut guard = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.draining = true;
        self.cv.notify_all();
    }
}

/// Stateful Syllog language server session.
pub struct LanguageServer {
    config: ServerConfig,
    docs: Mutex<DocumentStore>,
    registry: Mutex<RequestRegistry>,
    shutdown_requested: AtomicBool,
    active_hook: Option<ActiveHook>,
}

impl std::fmt::Debug for LanguageServer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LanguageServer")
            .field("config", &self.config)
            .field(
                "shutdown_requested",
                &self.shutdown_requested.load(Ordering::Relaxed),
            )
            .finish_non_exhaustive()
    }
}

impl Default for LanguageServer {
    fn default() -> Self {
        Self::with_config(ServerConfig::default())
    }
}

impl LanguageServer {
    /// Creates a new empty language server session with default configuration.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a new language server session with explicit queue and worker bounds.
    #[must_use]
    pub fn with_config(config: ServerConfig) -> Self {
        let max_cancelled = config.max_cancelled_ids.max(1);
        Self {
            config: ServerConfig {
                worker_count: config.worker_count.clamp(1, 16),
                max_queue_len: config.max_queue_len.clamp(1, 1024),
                max_cancelled_ids: max_cancelled,
            },
            docs: Mutex::new(DocumentStore::default()),
            registry: Mutex::new(RequestRegistry::new(max_cancelled)),
            shutdown_requested: AtomicBool::new(false),
            active_hook: None,
        }
    }

    /// Attaches a deterministic hook invoked right as a worker begins executing a task.
    #[must_use]
    pub fn with_active_hook(mut self, hook: ActiveHook) -> Self {
        self.active_hook = Some(hook);
        self
    }

    /// Returns the number of currently tracked in-flight requests.
    #[must_use]
    pub fn in_flight_count(&self) -> usize {
        self.registry
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .in_flight
            .len()
    }

    /// Returns the number of retained pre-arrival/unknown cancelled request IDs.
    #[must_use]
    pub fn cancelled_cache_len(&self) -> usize {
        self.registry
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .pre_cancelled
            .len()
    }

    /// Returns the number of currently open documents.
    #[must_use]
    pub fn open_document_count(&self) -> usize {
        self.docs
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .documents
            .len()
    }

    /// Runs the LSP server over standard input and standard output.
    ///
    /// # Errors
    ///
    /// Returns an error if reading or writing stdio fails.
    pub fn run_stdio() -> anyhow::Result<()> {
        let stdin = io::stdin();
        let mut reader = BufReader::new(stdin.lock());
        let mut writer = BufWriter::new(io::stdout());
        Self::new().serve_stream(&mut reader, &mut writer)
    }

    /// Serves JSON-RPC 2.0 `Content-Length` framed messages over `reader` and `writer`.
    ///
    /// # Errors
    ///
    /// Returns an error on malformed framing or I/O failure.
    pub fn serve_stream<R: BufRead, W: Write + Send>(
        &mut self,
        reader: &mut R,
        writer: &mut W,
    ) -> anyhow::Result<()> {
        let queue = TaskQueue::new(self.config.max_queue_len);
        let writer_mutex = Mutex::new(writer);

        std::thread::scope(|scope| -> anyhow::Result<()> {
            let mut workers = Vec::with_capacity(self.config.worker_count);
            for _ in 0..self.config.worker_count {
                workers.push(scope.spawn(|| {
                    while let Some(task) = queue.pop() {
                        self.execute_task(task, &writer_mutex);
                        queue.finish_task();
                    }
                }));
            }

            let read_result = (|| -> anyhow::Result<()> {
                while let Some(payload) = read_frame(reader)? {
                    let message: RpcMessage = serde_json::from_slice(&payload)?;
                    let Some(method) = message.method else {
                        continue;
                    };
                    if method == "exit" {
                        break;
                    }
                    if let Some(id) = message.id {
                        self.dispatch_request(&id, method, message.params, &queue, &writer_mutex)?;
                    } else {
                        self.handle_notification(&method, &message.params, &queue, &writer_mutex)?;
                    }
                }
                Ok(())
            })();

            queue.close_and_drain();
            for handle in workers {
                let _ = handle.join();
            }
            read_result
        })?;

        // Release remaining document/request state after worker shutdown.
        self.registry
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .in_flight
            .clear();
        Ok(())
    }

    fn dispatch_request<W: Write>(
        &self,
        id: &Value,
        method: String,
        params: Value,
        queue: &TaskQueue,
        writer_mutex: &Mutex<&mut W>,
    ) -> anyhow::Result<()> {
        if method == "shutdown" {
            queue.wait_idle();
            self.shutdown_requested.store(true, Ordering::Release);
            return write_serialized(
                writer_mutex,
                &json!({ "jsonrpc": "2.0", "id": id, "result": Value::Null }),
            );
        }
        if self.shutdown_requested.load(Ordering::Acquire) {
            return write_serialized(
                writer_mutex,
                &json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "error": { "code": -32600, "message": "Server is shutting down" }
                }),
            );
        }
        if method == "initialize" {
            return write_serialized(
                writer_mutex,
                &json!({ "jsonrpc": "2.0", "id": id, "result": initialize_result() }),
            );
        }

        let id_key = id.to_string();
        let token = self
            .registry
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .register(&id_key);

        if token.is_cancelled() {
            self.registry
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .complete(&id_key);
            return write_cancelled(writer_mutex, id);
        }

        let (snapshot, target_path, expected_gen) = {
            let docs = self
                .docs
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let target_path = params
                .pointer("/textDocument/uri")
                .and_then(Value::as_str)
                .and_then(uri_to_path);
            let expected_gen = target_path
                .as_ref()
                .and_then(|p| docs.doc_generations.get(p).copied());
            (docs.snapshot(), target_path, expected_gen)
        };

        let task = Task::Request {
            id: id.clone(),
            id_key: id_key.clone(),
            method,
            params,
            snapshot,
            target_path,
            expected_gen,
            token,
        };
        if !queue.try_push(task) {
            self.registry
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .complete(&id_key);
            write_serialized(
                writer_mutex,
                &json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "error": { "code": -32803, "message": "Server busy: request queue full" }
                }),
            )?;
        }
        Ok(())
    }

    fn execute_task<W: Write>(&self, task: Task, writer_mutex: &Mutex<&mut W>) {
        match task {
            Task::Request {
                id,
                id_key,
                method,
                params,
                snapshot,
                target_path,
                expected_gen,
                token,
            } => self.execute_request_task(
                &id,
                &id_key,
                &method,
                &params,
                &snapshot,
                target_path.as_deref(),
                expected_gen,
                &token,
                writer_mutex,
            ),
            Task::Diagnostics {
                path,
                expected_gen,
                snapshot,
                token,
            } => {
                self.execute_diagnostics_task(&path, expected_gen, &snapshot, &token, writer_mutex);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn execute_request_task<W: Write>(
        &self,
        id: &Value,
        id_key: &str,
        method: &str,
        params: &Value,
        snapshot: &DocumentSnapshot,
        target_path: Option<&Path>,
        expected_gen: Option<u64>,
        token: &CancellationToken,
        writer_mutex: &Mutex<&mut W>,
    ) {
        if token.is_cancelled() {
            self.registry
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .complete(id_key);
            let _ = write_cancelled(writer_mutex, id);
            return;
        }
        if let Some(hook) = &self.active_hook {
            hook(method, token);
        }
        if token.is_cancelled() {
            self.registry
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .complete(id_key);
            let _ = write_cancelled(writer_mutex, id);
            return;
        }

        let result = Self::handle_request(method, params, snapshot, token);
        self.registry
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .complete(id_key);

        if token.is_cancelled() {
            let _ = write_cancelled(writer_mutex, id);
            return;
        }
        if let (Some(path), Some(exp_gen)) = (target_path, expected_gen) {
            let docs = self
                .docs
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if !docs.is_current(path, exp_gen) {
                let _ = write_serialized(
                    writer_mutex,
                    &json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "error": { "code": -32801, "message": "Document modified" }
                    }),
                );
                return;
            }
        }
        if let Some(value) = result {
            let _ = write_serialized(
                writer_mutex,
                &json!({ "jsonrpc": "2.0", "id": id, "result": value }),
            );
        } else {
            let _ = write_cancelled(writer_mutex, id);
        }
    }

    fn execute_diagnostics_task<W: Write>(
        &self,
        path: &Path,
        expected_gen: u64,
        snapshot: &DocumentSnapshot,
        token: &CancellationToken,
        writer_mutex: &Mutex<&mut W>,
    ) {
        if token.is_cancelled() {
            return;
        }
        if let Some(hook) = &self.active_hook {
            hook("diagnostics", token);
        }
        if token.is_cancelled() {
            return;
        }
        let token_for_cancel = token.clone();
        let cancel_predicate: &CancellationPredicate = &move || token_for_cancel.is_cancelled();
        let Ok(Some(compilation)) = compile_path_with_overrides_cancellable(
            path,
            &snapshot.documents,
            cancel_predicate,
            |_| {},
        ) else {
            return;
        };
        if token.is_cancelled() {
            return;
        }
        {
            let docs = self
                .docs
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if !docs.is_current(path, expected_gen) {
                return;
            }
        }
        let _ = publish_diagnostics_from_compilation(
            path,
            &snapshot.documents,
            &compilation,
            writer_mutex,
        );
    }

    fn handle_request(
        method: &str,
        params: &Value,
        snapshot: &DocumentSnapshot,
        token: &CancellationToken,
    ) -> Option<Value> {
        if token.is_cancelled() {
            return None;
        }
        match method {
            "textDocument/hover" => hover(snapshot, params, token),
            "textDocument/definition" => definition(snapshot, params, token),
            "textDocument/documentSymbol" => document_symbols(snapshot, params, token),
            "workspace/symbol" => workspace_symbols(snapshot, params, token),
            "textDocument/completion" => completion(snapshot, params, token),
            "textDocument/formatting" => formatting(snapshot, params, token),
            _ => Some(Value::Null),
        }
    }

    fn handle_notification<W: Write>(
        &self,
        method: &str,
        params: &Value,
        queue: &TaskQueue,
        writer_mutex: &Mutex<&mut W>,
    ) -> anyhow::Result<()> {
        match method {
            "$/cancelRequest" => {
                if let Some(id) = params.get("id") {
                    self.registry
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner)
                        .cancel(&id.to_string());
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
                    let opened = self
                        .docs
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner)
                        .open_or_change(path.clone(), text.to_owned(), version);
                    if let Some((expected_gen, token, snapshot)) = opened {
                        let _ = queue.try_push(Task::Diagnostics {
                            path,
                            expected_gen,
                            snapshot,
                            token,
                        });
                    }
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
                    let changed = self
                        .docs
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner)
                        .open_or_change(path.clone(), text.to_owned(), version);
                    if let Some((expected_gen, token, snapshot)) = changed {
                        let _ = queue.try_push(Task::Diagnostics {
                            path,
                            expected_gen,
                            snapshot,
                            token,
                        });
                    }
                }
            }
            "textDocument/didSave" => {
                if let Some(uri) = params.pointer("/textDocument/uri").and_then(Value::as_str)
                    && let Some(path) = uri_to_path(uri)
                {
                    let (expected_gen, token, snapshot) = self
                        .docs
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner)
                        .save(&path);
                    let _ = queue.try_push(Task::Diagnostics {
                        path,
                        expected_gen,
                        snapshot,
                        token,
                    });
                }
            }
            "textDocument/didClose" => {
                if let Some(uri) = params.pointer("/textDocument/uri").and_then(Value::as_str)
                    && let Some(path) = uri_to_path(uri)
                {
                    self.docs
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner)
                        .close(&path);
                    write_serialized(
                        writer_mutex,
                        &json!({
                            "jsonrpc": "2.0",
                            "method": "textDocument/publishDiagnostics",
                            "params": {
                                "uri": path_to_uri(&path),
                                "diagnostics": []
                            }
                        }),
                    )?;
                }
            }
            _ => {}
        }
        Ok(())
    }
}

fn initialize_result() -> Value {
    json!({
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
    })
}

fn write_serialized<W: Write>(writer_mutex: &Mutex<&mut W>, value: &Value) -> anyhow::Result<()> {
    let mut guard = writer_mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    write_frame(*guard, value)
}

fn write_cancelled<W: Write>(writer_mutex: &Mutex<&mut W>, id: &Value) -> anyhow::Result<()> {
    write_serialized(
        writer_mutex,
        &json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": { "code": -32800, "message": "Request cancelled" }
        }),
    )
}

fn publish_diagnostics_from_compilation<W: Write>(
    path: &Path,
    documents: &BTreeMap<PathBuf, String>,
    compilation: &syllog_workspace::WorkspaceCompilation,
    writer_mutex: &Mutex<&mut W>,
) -> anyhow::Result<()> {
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
        let source = documents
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
        write_serialized(
            writer_mutex,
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

fn read_doc(snapshot: &DocumentSnapshot, path: &Path) -> Option<String> {
    if let Some(text) = snapshot.documents.get(path) {
        return Some(text.clone());
    }
    std::fs::read_to_string(path).ok()
}

fn collect_symbols_for(
    snapshot: &DocumentSnapshot,
    path: &Path,
    token: &CancellationToken,
) -> Option<Vec<SymbolEntry>> {
    let mut out = Vec::new();
    if token.is_cancelled() {
        return None;
    }
    if let Some(text) = read_doc(snapshot, path)
        && let Ok(ast) = syllog_parser::parse_syl(&text)
    {
        out.extend(extract_ast_symbols(path, &ast));
    }
    for (doc_path, text) in &snapshot.documents {
        if token.is_cancelled() {
            return None;
        }
        if doc_path != path
            && let Ok(ast) = syllog_parser::parse_syl(text)
        {
            out.extend(extract_ast_symbols(doc_path, &ast));
        }
    }
    Some(out)
}

fn hover(snapshot: &DocumentSnapshot, params: &Value, token: &CancellationToken) -> Option<Value> {
    let Some((path, line, character)) = text_doc_position(params) else {
        return Some(Value::Null);
    };
    let Some(text) = read_doc(snapshot, &path) else {
        return Some(Value::Null);
    };
    if token.is_cancelled() {
        return None;
    }
    let Some(word) = identifier_at(&text, line, character) else {
        return Some(Value::Null);
    };
    let symbols = collect_symbols_for(snapshot, &path, token)?;
    if let Some(sym) = symbols.into_iter().find(|s| s.name == word) {
        return Some(json!({
            "contents": {
                "kind": "markdown",
                "value": format!("```syllog\n{}\n```\n*Syllog {}*", sym.detail, sym.kind_name)
            }
        }));
    }
    Some(Value::Null)
}

fn definition(
    snapshot: &DocumentSnapshot,
    params: &Value,
    token: &CancellationToken,
) -> Option<Value> {
    let Some((path, line, character)) = text_doc_position(params) else {
        return Some(Value::Null);
    };
    let Some(text) = read_doc(snapshot, &path) else {
        return Some(Value::Null);
    };
    if token.is_cancelled() {
        return None;
    }
    let Some(word) = identifier_at(&text, line, character) else {
        return Some(Value::Null);
    };
    let symbols = collect_symbols_for(snapshot, &path, token)?;
    if let Some(sym) = symbols.into_iter().find(|s| s.name == word) {
        let target_src = read_doc(snapshot, &sym.path).unwrap_or_default();
        let range = span_to_lsp_range(&target_src, sym.span);
        return Some(json!({
            "uri": path_to_uri(&sym.path),
            "range": range
        }));
    }
    Some(Value::Null)
}

fn document_symbols(
    snapshot: &DocumentSnapshot,
    params: &Value,
    token: &CancellationToken,
) -> Option<Value> {
    let Some(uri) = params.pointer("/textDocument/uri").and_then(Value::as_str) else {
        return Some(json!([]));
    };
    let Some(path) = uri_to_path(uri) else {
        return Some(json!([]));
    };
    let Some(text) = read_doc(snapshot, &path) else {
        return Some(json!([]));
    };
    if token.is_cancelled() {
        return None;
    }
    let Ok(ast) = syllog_parser::parse_syl(&text) else {
        return Some(json!([]));
    };
    if token.is_cancelled() {
        return None;
    }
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
    Some(Value::Array(mapped))
}

fn workspace_symbols(
    snapshot: &DocumentSnapshot,
    params: &Value,
    token: &CancellationToken,
) -> Option<Value> {
    let query = params
        .get("query")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_lowercase();
    let mut results = Vec::new();
    for (path, text) in &snapshot.documents {
        if token.is_cancelled() {
            return None;
        }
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
    Some(Value::Array(results))
}

fn completion(
    snapshot: &DocumentSnapshot,
    params: &Value,
    token: &CancellationToken,
) -> Option<Value> {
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
        for sym in collect_symbols_for(snapshot, &path, token)? {
            items.push(json!({
                "label": sym.name,
                "kind": if sym.lsp_kind == 12 { 3 } else { 22 },
                "detail": sym.detail
            }));
        }
    }
    Some(Value::Array(items))
}

fn formatting(
    snapshot: &DocumentSnapshot,
    params: &Value,
    token: &CancellationToken,
) -> Option<Value> {
    let Some(uri) = params.pointer("/textDocument/uri").and_then(Value::as_str) else {
        return Some(Value::Null);
    };
    let Some(path) = uri_to_path(uri) else {
        return Some(Value::Null);
    };
    let Some(text) = read_doc(snapshot, &path) else {
        return Some(Value::Null);
    };
    if token.is_cancelled() {
        return None;
    }
    let Ok(formatted) = syllog_fmt::format_source(&text) else {
        return Some(Value::Null);
    };
    if token.is_cancelled() {
        return None;
    }
    let end_pos = offset_to_lsp_position(&text, text.len());
    Some(json!([{
        "range": {
            "start": { "line": 0, "character": 0 },
            "end": end_pos
        },
        "newText": formatted
    }]))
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
