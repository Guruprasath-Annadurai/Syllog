//! Protocol, diagnostics, navigation, formatting, cancellation, and UTF-16 tests for syllog-lsp.

use std::io::Cursor;

use serde_json::{Value, json};
use syllog_lsp::{LanguageServer, path_to_uri};

fn frame(msg: &Value) -> Vec<u8> {
    let body = serde_json::to_vec(msg).unwrap();
    format!("Content-Length: {}\r\n\r\n", body.len())
        .into_bytes()
        .into_iter()
        .chain(body)
        .collect()
}

fn parse_frames(raw: &[u8]) -> Vec<Value> {
    let mut out = Vec::new();
    let mut pos = 0;
    while pos < raw.len() {
        let rest = &raw[pos..];
        let header_end = rest
            .windows(4)
            .position(|w| w == b"\r\n\r\n")
            .expect("header terminator");
        let header = std::str::from_utf8(&rest[..header_end]).unwrap();
        let len: usize = header
            .strip_prefix("Content-Length:")
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        let body_start = pos + header_end + 4;
        let val: Value = serde_json::from_slice(&raw[body_start..body_start + len]).unwrap();
        out.push(val);
        pos = body_start + len;
    }
    out
}

#[test]
#[allow(clippy::too_many_lines)]
fn lsp_full_lifecycle_diagnostics_navigation_formatting_and_cancel() {
    let tmp = tempfile::tempdir().unwrap();
    let file_path = tmp.path().join("demo.syl");
    let bad_src = "// 🚀\nfn helper(x: I64) -> I64 { x + 1 }\nfn main() -> I64 { helper(true) }\n";
    std::fs::write(&file_path, bad_src).unwrap();
    let uri = path_to_uri(&file_path);

    let mut input = Vec::new();
    input.extend(frame(
        &json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {} }),
    ));
    input.extend(frame(&json!({
        "jsonrpc": "2.0",
        "method": "textDocument/didOpen",
        "params": { "textDocument": { "uri": uri, "languageId": "syllog", "version": 1, "text": bad_src } }
    })));
    input.extend(frame(&json!({
        "jsonrpc": "2.0",
        "id": 2,
        "method": "textDocument/hover",
        "params": { "textDocument": { "uri": uri }, "position": { "line": 2, "character": 21 } }
    })));
    input.extend(frame(&json!({
        "jsonrpc": "2.0",
        "id": 3,
        "method": "textDocument/definition",
        "params": { "textDocument": { "uri": uri }, "position": { "line": 2, "character": 21 } }
    })));
    input.extend(frame(&json!({
        "jsonrpc": "2.0",
        "id": 4,
        "method": "textDocument/documentSymbol",
        "params": { "textDocument": { "uri": uri } }
    })));
    input.extend(frame(&json!({
        "jsonrpc": "2.0",
        "id": 5,
        "method": "workspace/symbol",
        "params": { "query": "help" }
    })));
    input.extend(frame(&json!({
        "jsonrpc": "2.0",
        "id": 6,
        "method": "textDocument/completion",
        "params": { "textDocument": { "uri": uri }, "position": { "line": 2, "character": 20 } }
    })));
    input.extend(frame(&json!({
        "jsonrpc": "2.0",
        "id": 7,
        "method": "textDocument/formatting",
        "params": { "textDocument": { "uri": uri } }
    })));
    input.extend(frame(&json!({
        "jsonrpc": "2.0",
        "method": "$/cancelRequest",
        "params": { "id": 8 }
    })));
    input.extend(frame(&json!({
        "jsonrpc": "2.0",
        "id": 8,
        "method": "textDocument/hover",
        "params": { "textDocument": { "uri": uri }, "position": { "line": 2, "character": 21 } }
    })));
    input.extend(frame(&json!({
        "jsonrpc": "2.0",
        "method": "textDocument/didChange",
        "params": {
            "textDocument": { "uri": uri, "version": 2 },
            "contentChanges": [{ "text": "fn helper(x: I64) -> I64 { x + 1 }\nfn main() -> I64 { helper(41) }\n" }]
        }
    })));
    input.extend(frame(
        &json!({ "jsonrpc": "2.0", "id": 9, "method": "shutdown" }),
    ));
    input.extend(frame(&json!({ "jsonrpc": "2.0", "method": "exit" })));

    let mut reader = Cursor::new(input);
    let mut output = Vec::new();
    LanguageServer::new()
        .serve_stream(&mut reader, &mut output)
        .unwrap();

    let messages = parse_frames(&output);
    let init = messages.iter().find(|m| m["id"] == 1).unwrap();
    assert_eq!(init["result"]["capabilities"]["hoverProvider"], true);
    assert_eq!(
        init["result"]["capabilities"]["documentFormattingProvider"],
        true
    );

    let diag_msgs: Vec<_> = messages
        .iter()
        .filter(|m| m["method"] == "textDocument/publishDiagnostics")
        .collect();
    assert_eq!(diag_msgs.len(), 2);
    assert!(
        !diag_msgs[0]["params"]["diagnostics"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert!(
        diag_msgs[1]["params"]["diagnostics"]
            .as_array()
            .unwrap()
            .is_empty()
    );

    let hover = messages.iter().find(|m| m["id"] == 2).unwrap();
    assert!(
        hover["result"]["contents"]["value"]
            .as_str()
            .unwrap()
            .contains("fn helper")
    );

    let def = messages.iter().find(|m| m["id"] == 3).unwrap();
    assert_eq!(def["result"]["uri"], uri);

    let doc_syms = messages.iter().find(|m| m["id"] == 4).unwrap();
    assert_eq!(doc_syms["result"].as_array().unwrap().len(), 2);

    let ws_syms = messages.iter().find(|m| m["id"] == 5).unwrap();
    assert_eq!(ws_syms["result"].as_array().unwrap().len(), 1);

    let comp = messages.iter().find(|m| m["id"] == 6).unwrap();
    assert!(
        comp["result"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["label"] == "helper")
    );

    let fmt = messages.iter().find(|m| m["id"] == 7).unwrap();
    assert!(!fmt["result"].as_array().unwrap().is_empty());

    let cancelled = messages.iter().find(|m| m["id"] == 8).unwrap();
    assert_eq!(cancelled["error"]["code"], -32800);
}
