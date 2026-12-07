# Syllog M2 LSP Report

## 1. Implementation (`crates/syllog-lsp`)

`crates/syllog-lsp/src/lib.rs` implements a JSON-RPC 2.0 Language Server over stdio (`LanguageServer::run_stdio` and `serve_stream`):

- **Lifecycle & Versioning (`LSP-01`–`LSP-03`)**: `initialize`, `initialized`, `shutdown`, `exit`, `didOpen`, `didChange`, `didSave`, `didClose` with `doc_versions` tracking (stale lower-version updates ignored).
- **URI & Path Normalization (`LSP-16`)**: `uri_to_path` / `path_to_uri` support spaces, UTF-8 percent-encoding/decoding, Linux paths, macOS `/private/var` canonical equivalence, Windows drive letters (`file:///C:/...` & `file://C:/...`), and explicitly reject non-`file://` URIs, UNC network hosts, and invalid percent-encodings.
- **Diagnostics & Navigation (`LSP-04`–`LSP-11`, `LSP-15`)**: `publishDiagnostics`, `hover`, `definition`, `documentSymbol`, `workspace/symbol`, context-aware `completion` (AST symbols + keywords), `formatting` (`syllog_fmt::format_source`), UTF-16 positions, and multi-file unsaved changes.
- **Framing & Bounds (`LSP-13`–`LSP-14`)**: `MAX_HEADER_BYTES` (16 KiB), `MAX_MESSAGE_BYTES` (8 MiB), `MAX_DOCUMENT_BYTES` (2 MiB), `MAX_OPEN_DOCUMENTS` (128), and malformed JSON/header rejection.

## 2. Truthful Cancellation Classification (`LSP-12`)

`serve_stream` processes requests synchronously on a single thread. `$/cancelRequest` cancels queued requests before execution (`-32800`), but cannot preempt an already-executing synchronous compilation mid-flight (`PARTIAL` for `LSP-12`).

## 3. Verification

- `cargo test -p syllog-lsp` (`lsp_protocol.rs`): `2/2` passed.
