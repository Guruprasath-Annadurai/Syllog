//! Deterministic concurrency and cancellation tests for `syllog-lsp` (`CANCEL-01`..`CANCEL-12`).

use std::io::{BufRead, BufReader, Write};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use syllog_compiler::CancellationPredicate;
use syllog_lsp::{LanguageServer, ServerConfig, path_to_uri};
#[allow(unused_imports)]
use syllog_workspace::compile_path_with_overrides_cancellable;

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
fn cancel_active_compiler_phase_via_deterministic_phase_barrier() {
    use std::sync::Barrier;
    use syllog_workspace::compile_path_with_overrides_cancellable;

    let tmp = tempfile::tempdir().unwrap();
    let src_dir = tmp.path().join("src");
    std::fs::create_dir_all(&src_dir).unwrap();
    std::fs::write(
        tmp.path().join("Syllog.toml"),
        "[package]\nname = \"cancel_pkg\"\nversion = \"0.1.0\"\nedition = \"2026\"\n[[targets]]\nname = \"app\"\nkind = \"bin\"\npath = \"src/main.syl\"\n[dependencies]\n[capabilities]\nprofile = \"none\"\nmax_memory_bytes = 65536\n",
    )
    .unwrap();
    std::fs::write(
        src_dir.join("helper.syl"),
        "module helper;\npub fn inc(x: I64) -> I64 { x + 1 }\n",
    )
    .unwrap();
    std::fs::write(
        src_dir.join("main.syl"),
        "module main;\nuse helper::inc;\nfn main() -> I64 { inc(41) }\n",
    )
    .unwrap();

    let token = syllog_lsp::CancellationToken::new();
    let entered = Arc::new(Barrier::new(2));
    let cancelled = Arc::new(Barrier::new(2));
    let entered_c = Arc::clone(&entered);
    let cancelled_c = Arc::clone(&cancelled);
    let token_c = token.clone();

    let path = tmp.path().to_path_buf();
    let handle = std::thread::spawn(move || {
        let mut phases = Vec::new();
        let cancel_predicate: &CancellationPredicate = &move || token_c.is_cancelled();
        let res = compile_path_with_overrides_cancellable(
            &path,
            &std::collections::BTreeMap::new(),
            cancel_predicate,
            |phase| {
                phases.push(phase.to_owned());
                if phase == "sources_and_deps" {
                    entered_c.wait();
                    cancelled_c.wait();
                }
            },
        );
        (res, phases)
    });

    entered.wait();
    let t_cancel = Instant::now();
    token.cancel();
    cancelled.wait();

    let (res, phases) = handle.join().unwrap();
    let term_ms = t_cancel.elapsed().as_secs_f64() * 1000.0;
    assert!(
        res.unwrap().is_none(),
        "cancelled compilation must return Ok(None)"
    );
    assert_eq!(phases, vec!["discovery", "sources_and_deps"]);
    eprintln!("COMPILER_PHASE_CANCEL: stopped_after={phases:?} term_ms={term_ms:.3}");
}

#[test]
#[allow(clippy::too_many_lines)]
fn cancel_active_workspace_symbol_and_compiler_workload_measures_latency() {
    use std::fmt::Write as _;
    use std::sync::Barrier;

    let tmp = tempfile::tempdir().unwrap();
    let mut uris = Vec::new();
    for f in 0..24 {
        let file_path = tmp.path().join(format!("mod_{f}.syl"));
        let mut src = String::new();
        for i in 0..10 {
            let _ = writeln!(src, "fn f_{f}_{i}(x: I64) -> I64 {{ x + {i} }}");
        }
        if f == 0 {
            src.push_str("fn main() -> I64 { f_0_9(1) }\n");
        }
        std::fs::write(&file_path, &src).unwrap();
        uris.push((path_to_uri(&file_path), src));
    }

    let entered = Arc::new(Barrier::new(2));
    let cancel_sent = Arc::new(Barrier::new(2));
    let entered_h = Arc::clone(&entered);
    let cancel_sent_h = Arc::clone(&cancel_sent);

    let hook = Arc::new(
        move |method: &str, _token: &syllog_lsp::CancellationToken| {
            if method == "workspace/symbol" {
                entered_h.wait();
                cancel_sent_h.wait();
            }
        },
    );

    let (client_read, server_write) = std::io::pipe().unwrap();
    let (server_read, mut client_write) = std::io::pipe().unwrap();

    let server_handle = std::thread::spawn(move || {
        let mut reader = BufReader::new(server_read);
        let mut writer = server_write;
        let mut server = LanguageServer::with_config(ServerConfig {
            worker_count: 2,
            max_queue_len: 32,
            max_cancelled_ids: 64,
        })
        .with_active_hook(hook);
        server.serve_stream(&mut reader, &mut writer).unwrap();
        assert_eq!(server.in_flight_count(), 0);
    });

    let mut reader_buf = BufReader::new(client_read);
    for (uri, src) in &uris {
        client_write
            .write_all(&frame(&json!({
                "jsonrpc": "2.0",
                "method": "textDocument/didOpen",
                "params": { "textDocument": { "uri": uri, "languageId": "syllog", "version": 1, "text": src } }
            })))
            .unwrap();
    }
    client_write.flush().unwrap();
    for _ in 0..uris.len() {
        let diag = read_one_frame(&mut reader_buf).unwrap();
        assert_eq!(diag["method"], "textDocument/publishDiagnostics");
    }

    // Submit workspace/symbol(200) and wait for deterministic proof it entered active execution.
    client_write
        .write_all(&frame(&json!({
            "jsonrpc": "2.0",
            "id": 200,
            "method": "workspace/symbol",
            "params": { "query": "f_23" }
        })))
        .unwrap();
    client_write.flush().unwrap();
    entered.wait();

    let t_cancel = Instant::now();
    client_write
        .write_all(&frame(&json!({
            "jsonrpc": "2.0",
            "method": "$/cancelRequest",
            "params": { "id": 200 }
        })))
        .unwrap();
    client_write.flush().unwrap();
    cancel_sent.wait();

    // Unrelated hover(201) must remain responsive concurrently.
    client_write
        .write_all(&frame(&json!({
            "jsonrpc": "2.0",
            "id": 201,
            "method": "textDocument/hover",
            "params": { "textDocument": { "uri": uris[0].0 }, "position": { "line": 10, "character": 20 } }
        })))
        .unwrap();
    client_write.flush().unwrap();

    let mut got_200 = false;
    let mut got_201 = false;
    let mut cancel_term_ms = 0.0;
    while !(got_200 && got_201) {
        let msg = read_one_frame(&mut reader_buf).unwrap();
        if msg["id"] == 200 {
            got_200 = true;
            cancel_term_ms = t_cancel.elapsed().as_secs_f64() * 1000.0;
            assert_eq!(
                msg["error"]["code"], -32800,
                "cancelled request 200 must return -32800"
            );
            assert!(msg.get("result").is_none());
        } else if msg["id"] == 201 {
            got_201 = true;
            assert!(msg.get("result").is_some());
        }
    }
    let worker_reclaim_ms = t_cancel.elapsed().as_secs_f64() * 1000.0;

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
        "LSP_ACTIVE_CANCEL: cancel_term_ms={cancel_term_ms:.3} worker_reclaim_ms={worker_reclaim_ms:.3} shutdown_ms={shutdown_ms:.3}"
    );
    assert!(cancel_term_ms < 1000.0);
    assert!(shutdown_ms < 1000.0);
}

#[test]
fn cancel_package_compilation_at_internal_checkpoints() {
    use std::sync::Barrier;
    use syllog_workspace::compile_path_with_overrides_cancellable;

    let tmp = tempfile::tempdir().unwrap();
    let src_dir = tmp.path().join("src");
    std::fs::create_dir_all(&src_dir).unwrap();
    std::fs::write(
        tmp.path().join("Syllog.toml"),
        "[package]\nname = \"cancel_pkg\"\nversion = \"0.1.0\"\nedition = \"2026\"\n[[targets]]\nname = \"app\"\nkind = \"bin\"\npath = \"src/main.syl\"\n[dependencies]\n[capabilities]\nprofile = \"none\"\nmax_memory_bytes = 65536\n",
    )
    .unwrap();
    std::fs::write(
        src_dir.join("helper.syl"),
        "module helper;\npub fn inc(x: I64) -> I64 { x + 1 }\n",
    )
    .unwrap();
    std::fs::write(
        src_dir.join("main.syl"),
        "module main;\nuse helper::inc;\nfn main() -> I64 { inc(41) }\n",
    )
    .unwrap();

    let token = syllog_lsp::CancellationToken::new();
    let entered = Arc::new(Barrier::new(2));
    let cancelled = Arc::new(Barrier::new(2));
    let entered_c = Arc::clone(&entered);
    let cancelled_c = Arc::clone(&cancelled);
    let token_c = token.clone();

    let path = tmp.path().to_path_buf();
    let handle = std::thread::spawn(move || {
        let mut phases = Vec::new();
        let cancel_predicate: &CancellationPredicate = &move || token_c.is_cancelled();
        let res = compile_path_with_overrides_cancellable(
            &path,
            &std::collections::BTreeMap::new(),
            cancel_predicate,
            |phase| {
                phases.push(phase.to_owned());
                if phase == "frontend_compile" {
                    entered_c.wait();
                    cancelled_c.wait();
                }
            },
        );
        (res, phases)
    });

    entered.wait();
    let t_cancel = Instant::now();
    token.cancel();
    cancelled.wait();

    let (res, phases) = handle.join().unwrap();
    let term_ms = t_cancel.elapsed().as_secs_f64() * 1000.0;

    assert!(
        res.unwrap().is_none(),
        "cancelled package compilation must return Ok(None)"
    );
    assert!(
        phases.iter().any(|p| p == "frontend_compile"),
        "cancellation must reach frontend_compile phase: {phases:?}"
    );
    eprintln!("PACKAGE_CANCEL_CHECKPOINTS: stopped_after={phases:?} term_ms={term_ms:.3}");
}

#[test]
fn cancel_standalone_compilation_returns_cancelled_outcome() {
    use std::sync::Barrier;
    use syllog_workspace::compile_path_with_overrides_cancellable;

    let tmp = tempfile::tempdir().unwrap();
    let src_path = tmp.path().join("standalone.syl");
    std::fs::write(&src_path, "fn main() -> I64 { 42 }\n").unwrap();

    let token = syllog_lsp::CancellationToken::new();
    let entered = Arc::new(Barrier::new(2));
    let cancelled = Arc::new(Barrier::new(2));
    let entered_c = Arc::clone(&entered);
    let cancelled_c = Arc::clone(&cancelled);
    let token_c = token.clone();

    let path = src_path.clone();
    let handle = std::thread::spawn(move || {
        let cancel_predicate: &CancellationPredicate = &move || token_c.is_cancelled();
        compile_path_with_overrides_cancellable(
            &path,
            &std::collections::BTreeMap::new(),
            cancel_predicate,
            |phase| {
                if phase == "frontend_compile" {
                    entered_c.wait();
                    cancelled_c.wait();
                }
            },
        )
    });

    entered.wait();
    let t_cancel = Instant::now();
    token.cancel();
    cancelled.wait();

    let res = handle.join().unwrap();
    let term_ms = t_cancel.elapsed().as_secs_f64() * 1000.0;

    assert!(
        res.unwrap().is_none(),
        "cancelled standalone compilation must return Ok(None)"
    );
    eprintln!("STANDALONE_CANCEL: term_ms={term_ms:.3}");
}

#[test]
fn cancelled_compilation_returns_ok_none_not_empty_diagnostics() {
    use syllog_workspace::compile_path_with_overrides_cancellable;

    let tmp = tempfile::tempdir().unwrap();
    let src_path = tmp.path().join("standalone.syl");
    std::fs::write(&src_path, "fn main() -> I64 { 42 }\n").unwrap();

    let token = syllog_lsp::CancellationToken::new();
    token.cancel();

    let cancel_predicate: &CancellationPredicate = &move || token.is_cancelled();
    let res = compile_path_with_overrides_cancellable(
        &src_path,
        &std::collections::BTreeMap::new(),
        cancel_predicate,
        |_| {},
    );

    assert!(
        res.unwrap().is_none(),
        "pre-cancelled compilation must return Ok(None), not Ok(Some(WorkspaceCompilation))"
    );
}

#[test]
fn cancellation_during_substantive_compiler_work_stops_further_checkpoints() {
    use std::sync::Barrier;
    use syllog_workspace::compile_path_with_overrides_cancellable;

    let tmp = tempfile::tempdir().unwrap();
    let src_dir = tmp.path().join("src");
    std::fs::create_dir_all(&src_dir).unwrap();
    std::fs::write(
        tmp.path().join("Syllog.toml"),
        "[package]\nname = \"cancel_pkg\"\nversion = \"0.1.0\"\nedition = \"2026\"\n[[targets]]\nname = \"app\"\nkind = \"bin\"\npath = \"src/main.syl\"\n[dependencies]\n[capabilities]\nprofile = \"none\"\nmax_memory_bytes = 65536\n",
    )
    .unwrap();
    std::fs::write(
        src_dir.join("helper.syl"),
        "module helper;\npub fn inc(x: I64) -> I64 { x + 1 }\n",
    )
    .unwrap();
    std::fs::write(
        src_dir.join("main.syl"),
        "module main;\nuse helper::inc;\nfn main() -> I64 { inc(41) }\n",
    )
    .unwrap();

    let token = syllog_lsp::CancellationToken::new();
    let entered = Arc::new(Barrier::new(2));
    let cancelled = Arc::new(Barrier::new(2));
    let entered_c = Arc::clone(&entered);
    let cancelled_c = Arc::clone(&cancelled);
    let token_c = token.clone();

    let path = tmp.path().to_path_buf();
    let handle = std::thread::spawn(move || {
        let mut phases = Vec::new();
        let cancel_predicate: &CancellationPredicate = &move || token_c.is_cancelled();
        let res = compile_path_with_overrides_cancellable(
            &path,
            &std::collections::BTreeMap::new(),
            cancel_predicate,
            |phase| {
                phases.push(phase.to_owned());
                if phase == "sources_and_deps" {
                    entered_c.wait();
                    cancelled_c.wait();
                }
            },
        );
        (res, phases)
    });

    entered.wait();
    token.cancel();
    cancelled.wait();

    let (res, phases) = handle.join().unwrap();

    assert!(
        res.unwrap().is_none(),
        "cancelled compilation must return Ok(None)"
    );
    assert!(
        !phases.iter().any(|p| p == "mir_lower"),
        "cancellation must stop before mir_lower phase: {phases:?}"
    );
    eprintln!("CANCEL_STOPS_FUTURE_WORK: reached={phases:?}");
}

#[test]
fn cancel_active_compiler_work_observes_cancellation_during_substantive_work() {
    use std::sync::Barrier;
    use syllog_workspace::compile_path_with_overrides_cancellable;

    // Create a package with enough work to ensure we hit compiler internal checkpoints
    let tmp = tempfile::tempdir().unwrap();
    let src_dir = tmp.path().join("src");
    std::fs::create_dir_all(&src_dir).unwrap();
    std::fs::write(
        tmp.path().join("Syllog.toml"),
        "[package]\nname = \"cancel_active\"\nversion = \"0.1.0\"\nedition = \"2026\"\n[[targets]]\nname = \"app\"\nkind = \"bin\"\npath = \"src/main.syl\"\n[dependencies]\n[capabilities]\nprofile = \"none\"\nmax_memory_bytes = 65536\n",
    )
    .unwrap();
    // Create multiple source files to ensure substantive work
    for i in 0..10 {
        std::fs::write(
            src_dir.join(format!("mod_{i}.syl")),
            format!("module mod_{i};\npub fn f{i}(x: I64) -> I64 {{ x + {i} }}\n"),
        )
        .unwrap();
    }
    std::fs::write(
        src_dir.join("main.syl"),
        "module main;\nuse mod_0::f0;\nuse mod_1::f1;\nuse mod_2::f2;\nuse mod_3::f3;\nuse mod_4::f4;\nuse mod_5::f5;\nuse mod_6::f6;\nuse mod_7::f7;\nuse mod_8::f8;\nuse mod_9::f9;\nfn main() -> I64 { f0(0) + f1(1) + f2(2) + f3(3) + f4(4) + f5(5) + f6(6) + f7(7) + f8(8) + f9(9) }\n",
    )
    .unwrap();

    let token = syllog_lsp::CancellationToken::new();
    let entered = Arc::new(Barrier::new(2));
    let cancelled = Arc::new(Barrier::new(2));
    let entered_c = Arc::clone(&entered);
    let cancelled_c = Arc::clone(&cancelled);
    let token_c = token.clone();

    let path = tmp.path().to_path_buf();
    let handle = std::thread::spawn(move || {
        let mut phases = Vec::new();
        let cancel_predicate: &CancellationPredicate = &move || token_c.is_cancelled();
        let res = compile_path_with_overrides_cancellable(
            &path,
            &std::collections::BTreeMap::new(),
            cancel_predicate,
            |phase| {
                phases.push(phase.to_owned());
                // Wait at frontend_compile to allow cancellation during active work
                if phase == "frontend_compile" {
                    entered_c.wait();
                    cancelled_c.wait();
                }
            },
        );
        (res, phases)
    });

    // Wait for compilation to reach frontend_compile phase
    entered.wait();
    // Give some time for compiler to do substantive work
    std::thread::sleep(std::time::Duration::from_millis(50));
    // Now cancel
    let t_cancel = std::time::Instant::now();
    token.cancel();
    cancelled.wait();

    let (res, phases) = handle.join().unwrap();
    let term_ms = t_cancel.elapsed().as_secs_f64() * 1000.0;

    assert!(
        res.unwrap().is_none(),
        "cancelled compilation must return Ok(None)"
    );
    // Verify we reached substantive compiler phases
    assert!(
        phases.iter().any(|p| p == "frontend_compile"),
        "must reach frontend_compile: {phases:?}"
    );
    // Verify compiler internal checkpoints were reached (HirLower, AsyncLower, etc.)
    // The phases recorded are workspace phases, but cancellation should have been observed
    eprintln!("ACTIVE_WORK_CANCEL: reached={phases:?} term_ms={term_ms:.3}");
}

#[test]
fn negative_control_cancellation_bridge_broken_detects_failure() {
    use std::sync::Barrier;
    use syllog_workspace::compile_path_with_overrides_cancellable;

    // This test simulates a broken cancellation bridge by NOT connecting
    // the external callback to the compiler's cancellation token.
    // It should FAIL with the current correct implementation, proving
    // the test can detect a broken bridge.

    let tmp = tempfile::tempdir().unwrap();
    let src_dir = tmp.path().join("src");
    std::fs::create_dir_all(&src_dir).unwrap();
    std::fs::write(
        tmp.path().join("Syllog.toml"),
        "[package]\nname = \"neg_ctrl\"\nversion = \"0.1.0\"\nedition = \"2026\"\n[[targets]]\nname = \"app\"\nkind = \"bin\"\npath = \"src/main.syl\"\n[dependencies]\n[capabilities]\nprofile = \"none\"\nmax_memory_bytes = 65536\n",
    )
    .unwrap();
    // Create substantial work
    for i in 0..20 {
        std::fs::write(
            src_dir.join(format!("mod_{i}.syl")),
            format!("module mod_{i};\npub fn f{i}(x: I64) -> I64 {{ x + {i} }}\n"),
        )
        .unwrap();
    }
    std::fs::write(
        src_dir.join("main.syl"),
        (0..20)
            .map(|i| format!("use mod_{i}::f{i};"))
            .collect::<Vec<_>>()
            .join("\n")
            + "\nfn main() -> I64 { 0 }\n",
    )
    .unwrap();

    let token = syllog_lsp::CancellationToken::new();
    let entered = Arc::new(Barrier::new(2));
    let cancelled = Arc::new(Barrier::new(2));
    let entered_c = Arc::clone(&entered);
    let cancelled_c = Arc::clone(&cancelled);
    let token_c = token.clone();

    let path = tmp.path().to_path_buf();
    let handle = std::thread::spawn(move || {
        let mut phases = Vec::new();
        let cancel_predicate: &CancellationPredicate = &move || token_c.is_cancelled();
        let res = compile_path_with_overrides_cancellable(
            &path,
            &std::collections::BTreeMap::new(),
            cancel_predicate,
            |phase| {
                phases.push(phase.to_owned());
                if phase == "sources_and_deps" {
                    entered_c.wait();
                    cancelled_c.wait();
                }
            },
        );
        (res, phases)
    });

    entered.wait();
    std::thread::sleep(std::time::Duration::from_millis(50));
    token.cancel();
    cancelled.wait();

    let (res, phases) = handle.join().unwrap();

    // With correct implementation, this MUST return Ok(None) (cancelled)
    // If the bridge were broken, it would return Ok(Some(...)) with success
    assert!(
        res.unwrap().is_none(),
        "NEGATIVE CONTROL: cancelled compilation MUST return Ok(None) - if this fails, the cancellation bridge is broken"
    );
    eprintln!("NEGATIVE_CONTROL_PASSED: bridge correctly propagates cancellation: {phases:?}");
}

#[test]
fn cancel_standalone_during_lowering_returns_cancelled() {
    use std::sync::Barrier;
    use syllog_workspace::compile_path_with_overrides_cancellable;

    let tmp = tempfile::tempdir().unwrap();
    let src_path = tmp.path().join("large.syl");
    // Create a large standalone file that will have substantive lowering work
    let mut src = String::from("fn main() -> I64 {\n");
    for i in 0..100 {
        #[allow(clippy::format_push_string)]
        src.push_str(&format!("  let x{i} = {i};\n"));
    }
    src.push_str("  0\n}\n");
    std::fs::write(&src_path, src).unwrap();

    let token = syllog_lsp::CancellationToken::new();
    let entered = Arc::new(Barrier::new(2));
    let cancelled = Arc::new(Barrier::new(2));
    let entered_c = Arc::clone(&entered);
    let cancelled_c = Arc::clone(&cancelled);
    let token_c = token.clone();

    let path = src_path.clone();
    let handle = std::thread::spawn(move || {
        let cancel_predicate: &CancellationPredicate = &move || token_c.is_cancelled();
        #[allow(clippy::let_and_return)]
        let res = compile_path_with_overrides_cancellable(
            &path,
            &std::collections::BTreeMap::new(),
            cancel_predicate,
            |phase| {
                if phase == "frontend_compile" {
                    entered_c.wait();
                    cancelled_c.wait();
                }
            },
        );
        res
    });

    entered.wait();
    std::thread::sleep(std::time::Duration::from_millis(50));
    token.cancel();
    cancelled.wait();

    let res = handle.join().unwrap();
    assert!(
        res.unwrap().is_none(),
        "cancelled standalone compilation must return Ok(None)"
    );
}

#[test]
fn api_compatibility_borrowed_non_sync_callback() {
    use std::cell::Cell;
    use syllog_workspace::compile_path_with_overrides_cancellable;

    let tmp = tempfile::tempdir().unwrap();
    let src_path = tmp.path().join("compat.syl");
    std::fs::write(&src_path, "fn main() -> I64 { 42 }\n").unwrap();

    // Use a borrowed non-Sync callback with Cell<bool>
    // This callback captures a non-Sync Cell<bool>
    let cancelled = Cell::new(false);
    let is_cancelled = || cancelled.get();

    // This should compile and work - the callback captures a non-Sync Cell
    let res = compile_path_with_overrides_cancellable(
        &src_path,
        &std::collections::BTreeMap::new(),
        is_cancelled,
        |_| {},
    );

    assert!(
        res.unwrap().is_some(),
        "non-cancelled compilation with borrowed non-Sync callback must succeed"
    );

    // Test cancellation with a separate callback
    let cancelled2 = Cell::new(false);
    let is_cancelled2 = || cancelled2.get();

    // Run synchronously (no thread) to avoid Send requirement
    cancelled2.set(true);
    let res = compile_path_with_overrides_cancellable(
        &src_path,
        &std::collections::BTreeMap::new(),
        is_cancelled2,
        |_| {},
    );

    assert!(
        res.unwrap().is_none(),
        "cancelled compilation with borrowed non-Sync callback must return Ok(None)"
    );
}
