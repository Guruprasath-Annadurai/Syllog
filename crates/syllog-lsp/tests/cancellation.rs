//! Deterministic concurrency and cancellation tests for `syllog-lsp` (`CANCEL-01`..`CANCEL-12`).

use std::io::{BufRead, BufReader, Write};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use syllog_lsp::{LanguageServer, ServerConfig, path_to_uri};

fn frame(msg: &Value) -> Vec<u8> {
    let body = serde_json::to_vec(msg).unwrap();
    format!("Content-Length: {}\r\n\r\n", body.len())
        .into_bytes()
        .into_iter()
        .chain(body)
        .collect()
}

fn read_one_frame<R: BufRead>(reader: &mut R) -> Option<Value> {
    let mut content_length: Option<usize> = None;
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line).ok()?;
        if n == 0 {
            return None;
        }
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if trimmed.is_empty() {
            break;
        }
        if let Some(val) = trimmed.strip_prefix("Content-Length:") {
            content_length = val.trim().parse().ok();
        }
    }
    let len = content_length?;
    let mut buf = vec![0_u8; len];
    reader.read_exact(&mut buf).ok()?;
    serde_json::from_slice(&buf).ok()
}

#[test]
fn cancel_02_03_04_05_07_active_cancellation_and_concurrent_unrelated_request() {
    let tmp = tempfile::tempdir().unwrap();
    let file_path = tmp.path().join("active.syl");
    let src = "fn helper(x: I64) -> I64 { x + 1 }\nfn main() -> I64 { helper(41) }\n";
    std::fs::write(&file_path, src).unwrap();
    let uri = path_to_uri(&file_path);

    let (started_tx, started_rx) = mpsc::channel::<()>();
    let hover_calls = Arc::new(AtomicUsize::new(0));
    let hover_calls_hook = Arc::clone(&hover_calls);

    let hook = Arc::new(move |method: &str, token: &syllog_lsp::CancellationToken| {
        if method == "textDocument/hover" {
            let _ = started_tx.send(());
            hover_calls_hook.fetch_add(1, Ordering::SeqCst);
            let deadline = Instant::now() + Duration::from_secs(3);
            while !token.is_cancelled() && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(5));
            }
        }
    });

    let (client_read, server_write) = std::io::pipe().unwrap();
    let (server_read, mut client_write) = std::io::pipe().unwrap();

    let server_handle = std::thread::spawn(move || {
        let mut reader = BufReader::new(server_read);
        let mut writer = server_write;
        let mut server = LanguageServer::with_config(ServerConfig {
            worker_count: 2,
            max_queue_len: 16,
            max_cancelled_ids: 64,
        })
        .with_active_hook(hook);
        server.serve_stream(&mut reader, &mut writer).unwrap();
        assert_eq!(server.in_flight_count(), 0);
    });

    client_write
        .write_all(&frame(&json!({
            "jsonrpc": "2.0",
            "method": "textDocument/didOpen",
            "params": { "textDocument": { "uri": uri, "languageId": "syllog", "version": 1, "text": src } }
        })))
        .unwrap();

    // Wait for initial diagnostics so worker is free.
    let mut reader_buf = BufReader::new(client_read);
    let diag = read_one_frame(&mut reader_buf).unwrap();
    assert_eq!(diag["method"], "textDocument/publishDiagnostics");

    // Start active hover(10) and wait until hook confirms it entered active work.
    client_write
        .write_all(&frame(&json!({
            "jsonrpc": "2.0",
            "id": 10,
            "method": "textDocument/hover",
            "params": { "textDocument": { "uri": uri }, "position": { "line": 1, "character": 20 } }
        })))
        .unwrap();
    client_write.flush().unwrap();
    started_rx
        .recv_timeout(Duration::from_secs(2))
        .expect("hover(10) must start active execution before cancel");

    // While hover(10) is blocked in active work, an unrelated definition(11) succeeds concurrently (CANCEL-07).
    client_write
        .write_all(&frame(&json!({
            "jsonrpc": "2.0",
            "id": 11,
            "method": "textDocument/definition",
            "params": { "textDocument": { "uri": uri }, "position": { "line": 1, "character": 20 } }
        })))
        .unwrap();
    client_write.flush().unwrap();

    let def_resp = read_one_frame(&mut reader_buf).unwrap();
    assert_eq!(def_resp["id"], 11);
    assert_eq!(def_resp["result"]["uri"], uri);

    // Now cancel active hover(10) (CANCEL-02, CANCEL-03, CANCEL-04, CANCEL-05).
    client_write
        .write_all(&frame(&json!({
            "jsonrpc": "2.0",
            "method": "$/cancelRequest",
            "params": { "id": 10 }
        })))
        .unwrap();
    client_write.flush().unwrap();

    let cancel_resp = read_one_frame(&mut reader_buf).unwrap();
    assert_eq!(cancel_resp["id"], 10);
    assert_eq!(cancel_resp["error"]["code"], -32800);
    assert!(cancel_resp.get("result").is_none());

    client_write
        .write_all(&frame(
            &json!({ "jsonrpc": "2.0", "id": 12, "method": "shutdown" }),
        ))
        .unwrap();
    client_write
        .write_all(&frame(&json!({ "jsonrpc": "2.0", "method": "exit" })))
        .unwrap();
    drop(client_write);

    let shutdown_resp = read_one_frame(&mut reader_buf).unwrap();
    assert_eq!(shutdown_resp["id"], 12);
    assert_eq!(shutdown_resp["result"], Value::Null);
    assert!(read_one_frame(&mut reader_buf).is_none());
    server_handle.join().unwrap();
    assert_eq!(hover_calls.load(Ordering::SeqCst), 1);
}

#[test]
#[allow(clippy::too_many_lines)]
fn cancel_01_08_10_queued_cancel_queue_bounds_and_id_cleanup() {
    let tmp = tempfile::tempdir().unwrap();
    let file_path = tmp.path().join("queue.syl");
    let src = "fn main() -> I64 { 42 }\n";
    std::fs::write(&file_path, src).unwrap();
    let uri = path_to_uri(&file_path);

    let (started_tx, started_rx) = mpsc::channel::<()>();
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let release_rx = Arc::new(std::sync::Mutex::new(release_rx));
    let def_calls = Arc::new(AtomicUsize::new(0));
    let def_calls_hook = Arc::clone(&def_calls);

    let hook = Arc::new(
        move |method: &str, _token: &syllog_lsp::CancellationToken| {
            if method == "textDocument/hover" {
                let _ = started_tx.send(());
                let _ = release_rx
                    .lock()
                    .unwrap()
                    .recv_timeout(Duration::from_secs(3));
            } else if method == "textDocument/definition" {
                def_calls_hook.fetch_add(1, Ordering::SeqCst);
            }
        },
    );

    let (client_read, server_write) = std::io::pipe().unwrap();
    let (server_read, mut client_write) = std::io::pipe().unwrap();

    let server_handle = std::thread::spawn(move || {
        let mut reader = BufReader::new(server_read);
        let mut writer = server_write;
        let mut server = LanguageServer::with_config(ServerConfig {
            worker_count: 1,
            max_queue_len: 2,
            max_cancelled_ids: 16,
        })
        .with_active_hook(hook);
        server.serve_stream(&mut reader, &mut writer).unwrap();
        assert_eq!(server.in_flight_count(), 0);
        assert!(server.cancelled_cache_len() <= 16);
    });

    let mut reader_buf = BufReader::new(client_read);

    // Send 100 unknown $/cancelRequest IDs; cache must stay bounded <= 16 (CANCEL-08).
    for i in 1000..1100 {
        client_write
            .write_all(&frame(&json!({
                "jsonrpc": "2.0",
                "method": "$/cancelRequest",
                "params": { "id": i }
            })))
            .unwrap();
    }

    // Occupy the single worker with hover(1).
    client_write
        .write_all(&frame(&json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "textDocument/hover",
            "params": { "textDocument": { "uri": uri }, "position": { "line": 0, "character": 3 } }
        })))
        .unwrap();
    client_write.flush().unwrap();
    started_rx.recv_timeout(Duration::from_secs(2)).unwrap();

    // Queue 2 items (fills max_queue_len = 2): definition(2) and documentSymbol(3).
    client_write
        .write_all(&frame(&json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "textDocument/definition",
            "params": { "textDocument": { "uri": uri }, "position": { "line": 0, "character": 3 } }
        })))
        .unwrap();
    client_write
        .write_all(&frame(&json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "textDocument/documentSymbol",
            "params": { "textDocument": { "uri": uri } }
        })))
        .unwrap();

    // Cancel queued definition(2) while still queued (CANCEL-01).
    client_write
        .write_all(&frame(&json!({
            "jsonrpc": "2.0",
            "method": "$/cancelRequest",
            "params": { "id": 2 }
        })))
        .unwrap();

    // 4th request exceeds max_queue_len = 2 and must be rejected immediately (CANCEL-10).
    client_write
        .write_all(&frame(&json!({
            "jsonrpc": "2.0",
            "id": 4,
            "method": "textDocument/documentSymbol",
            "params": { "textDocument": { "uri": uri } }
        })))
        .unwrap();
    client_write.flush().unwrap();

    let busy_resp = read_one_frame(&mut reader_buf).unwrap();
    assert_eq!(busy_resp["id"], 4);
    assert_eq!(busy_resp["error"]["code"], -32803);

    // Release hover(1) so queued items drain.
    release_tx.send(()).unwrap();
    client_write
        .write_all(&frame(&json!({ "jsonrpc": "2.0", "method": "exit" })))
        .unwrap();
    drop(client_write);

    let mut responses = Vec::new();
    while let Some(msg) = read_one_frame(&mut reader_buf) {
        responses.push(msg);
    }
    server_handle.join().unwrap();

    let r2 = responses.iter().find(|m| m["id"] == 2).unwrap();
    assert_eq!(r2["error"]["code"], -32800);
    assert_eq!(
        def_calls.load(Ordering::SeqCst),
        0,
        "queued cancelled request must never enter active execution"
    );
    let r3 = responses.iter().find(|m| m["id"] == 3).unwrap();
    assert!(r3.get("result").is_some());
}

#[test]
fn cancel_06_11_version_superseding_and_did_close_clears_diagnostics() {
    let tmp = tempfile::tempdir().unwrap();
    let file_path = tmp.path().join("supersede.syl");
    let bad_src = "fn main() -> I64 { true }\n";
    let good_src = "fn main() -> I64 { 7 }\n";
    std::fs::write(&file_path, bad_src).unwrap();
    let uri = path_to_uri(&file_path);

    let diag_calls = Arc::new(AtomicUsize::new(0));
    let diag_calls_hook = Arc::clone(&diag_calls);
    let (v1_started_tx, v1_started_rx) = mpsc::channel::<()>();

    let hook = Arc::new(move |method: &str, token: &syllog_lsp::CancellationToken| {
        if method == "diagnostics" {
            let n = diag_calls_hook.fetch_add(1, Ordering::SeqCst);
            if n == 0 {
                let _ = v1_started_tx.send(());
                let deadline = Instant::now() + Duration::from_secs(3);
                while !token.is_cancelled() && Instant::now() < deadline {
                    std::thread::sleep(Duration::from_millis(5));
                }
            }
        }
    });

    let (client_read, server_write) = std::io::pipe().unwrap();
    let (server_read, mut client_write) = std::io::pipe().unwrap();

    let server_handle = std::thread::spawn(move || {
        let mut reader = BufReader::new(server_read);
        let mut writer = server_write;
        let mut server = LanguageServer::with_config(ServerConfig {
            worker_count: 2,
            max_queue_len: 16,
            max_cancelled_ids: 64,
        })
        .with_active_hook(hook);
        server.serve_stream(&mut reader, &mut writer).unwrap();
        assert_eq!(server.open_document_count(), 0);
    });

    client_write
        .write_all(&frame(&json!({
            "jsonrpc": "2.0",
            "method": "textDocument/didOpen",
            "params": { "textDocument": { "uri": uri, "languageId": "syllog", "version": 1, "text": bad_src } }
        })))
        .unwrap();
    client_write.flush().unwrap();

    // Wait until v1 diagnostics is actively running, then supersede with v2.
    v1_started_rx.recv_timeout(Duration::from_secs(2)).unwrap();

    client_write
        .write_all(&frame(&json!({
            "jsonrpc": "2.0",
            "method": "textDocument/didChange",
            "params": {
                "textDocument": { "uri": uri, "version": 2 },
                "contentChanges": [{ "text": good_src }]
            }
        })))
        .unwrap();
    client_write.flush().unwrap();

    let mut reader_buf = BufReader::new(client_read);
    let diag_v2 = read_one_frame(&mut reader_buf).unwrap();
    assert_eq!(diag_v2["method"], "textDocument/publishDiagnostics");
    assert!(
        diag_v2["params"]["diagnostics"]
            .as_array()
            .unwrap()
            .is_empty(),
        "superseded v1 error diagnostics must not be published; only v2 empty diagnostics"
    );

    // didClose must clear diagnostics and state (CANCEL-11).
    client_write
        .write_all(&frame(&json!({
            "jsonrpc": "2.0",
            "method": "textDocument/didClose",
            "params": { "textDocument": { "uri": uri } }
        })))
        .unwrap();
    client_write
        .write_all(&frame(&json!({ "jsonrpc": "2.0", "method": "exit" })))
        .unwrap();
    drop(client_write);

    let close_diag = read_one_frame(&mut reader_buf).unwrap();
    assert_eq!(close_diag["method"], "textDocument/publishDiagnostics");
    assert!(
        close_diag["params"]["diagnostics"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert!(read_one_frame(&mut reader_buf).is_none());
    server_handle.join().unwrap();
}

#[test]
fn cancel_real_workload_without_hooks_measures_latency_and_cleanup() {
    use std::fmt::Write as _;

    let tmp = tempfile::tempdir().unwrap();
    let file_path = tmp.path().join("heavy.syl");
    let mut src = String::new();
    for i in 0..80 {
        let _ = writeln!(src, "fn f_{i}(x: I64) -> I64 {{ x + {i} }}");
    }
    src.push_str("fn main() -> I64 { f_79(1) }\n");
    std::fs::write(&file_path, &src).unwrap();
    let uri = path_to_uri(&file_path);

    let (client_read, server_write) = std::io::pipe().unwrap();
    let (server_read, mut client_write) = std::io::pipe().unwrap();

    let server_handle = std::thread::spawn(move || {
        let mut reader = BufReader::new(server_read);
        let mut writer = server_write;
        let mut server = LanguageServer::new();
        server.serve_stream(&mut reader, &mut writer).unwrap();
        assert_eq!(server.in_flight_count(), 0);
    });

    let mut reader_buf = BufReader::new(client_read);
    client_write
        .write_all(&frame(&json!({
            "jsonrpc": "2.0",
            "method": "textDocument/didOpen",
            "params": { "textDocument": { "uri": uri, "languageId": "syllog", "version": 1, "text": src } }
        })))
        .unwrap();
    client_write.flush().unwrap();
    let diag = read_one_frame(&mut reader_buf).unwrap();
    assert_eq!(diag["method"], "textDocument/publishDiagnostics");

    // Measure cancellation + unrelated request + shutdown without any artificial hooks
    let t_req = Instant::now();
    client_write
        .write_all(&frame(&json!({
            "jsonrpc": "2.0",
            "id": 200,
            "method": "workspace/symbol",
            "params": { "query": "f_79" }
        })))
        .unwrap();
    client_write
        .write_all(&frame(&json!({
            "jsonrpc": "2.0",
            "method": "$/cancelRequest",
            "params": { "id": 200 }
        })))
        .unwrap();
    client_write
        .write_all(&frame(&json!({
            "jsonrpc": "2.0",
            "id": 201,
            "method": "textDocument/hover",
            "params": { "textDocument": { "uri": uri }, "position": { "line": 80, "character": 20 } }
        })))
        .unwrap();
    client_write.flush().unwrap();

    let mut got_200 = false;
    let mut got_201 = false;
    while !(got_200 && got_201) {
        let msg = read_one_frame(&mut reader_buf).unwrap();
        if msg["id"] == 200 {
            got_200 = true;
        } else if msg["id"] == 201 {
            got_201 = true;
            assert!(msg.get("result").is_some());
        }
    }
    let cancel_and_hover_ms = t_req.elapsed().as_secs_f64() * 1000.0;

    let t_shut = Instant::now();
    client_write
        .write_all(&frame(
            &json!({ "jsonrpc": "2.0", "id": 202, "method": "shutdown" }),
        ))
        .unwrap();
    client_write
        .write_all(&frame(&json!({ "jsonrpc": "2.0", "method": "exit" })))
        .unwrap();
    drop(client_write);

    let shut_resp = read_one_frame(&mut reader_buf).unwrap();
    assert_eq!(shut_resp["id"], 202);
    assert!(read_one_frame(&mut reader_buf).is_none());
    server_handle.join().unwrap();
    let shutdown_ms = t_shut.elapsed().as_secs_f64() * 1000.0;

    eprintln!(
        "LSP_REAL_WORKLOAD: cancel_plus_hover_ms={cancel_and_hover_ms:.2} shutdown_ms={shutdown_ms:.2}"
    );
    assert!(cancel_and_hover_ms < 2000.0);
    assert!(shutdown_ms < 1000.0);
}
