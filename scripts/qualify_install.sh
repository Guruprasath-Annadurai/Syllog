#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
prefix_base="$(mktemp -d)"
ws_base="$(mktemp -d)"
trap 'rm -rf "$prefix_base" "$ws_base"' EXIT

prefix="$prefix_base/install prefix"
ws="$ws_base/work space"
mkdir -p "$prefix" "$ws"

cargo install --path "$repo_root/crates/syllog-cli" --locked --root "$prefix" --offline >/dev/null
export PATH="$prefix/bin:$PATH"

resolved="$(command -v syllog)"
case "$resolved" in
  "$prefix"/bin/*) ;;
  *)
    echo "error: syllog resolved to $resolved instead of $prefix/bin" >&2
    exit 1
    ;;
esac

echo "installed_binary=$resolved"
echo "arch=$(uname -m)"
version_out="$(syllog --version)"
echo "version=$version_out"
[[ "$version_out" == "syllog "* ]] || { echo "unexpected version: $version_out" >&2; exit 1; }

(
  cd "$ws"
  syllog new demo --template basic
  cd "$ws/demo"
  syllog check .
  syllog fmt .
  syllog fmt --check .
  syllog build . --target wasm32-syllog --output "$ws/demo.wasm"
  test -s "$ws/demo.wasm"
  run_out="$(syllog run .)"
  [[ "$run_out" == "0" ]] || { echo "unexpected demo run output: $run_out" >&2; exit 1; }
  syllog test
  syllog inspect project >/dev/null
  syllog dev --once
)

python3 - "$resolved" <<'PY'
import json, subprocess, sys

syllog_bin = sys.argv[1]

def frame(obj):
    b = json.dumps(obj).encode("utf-8")
    return f"Content-Length: {len(b)}\r\n\r\n".encode("ascii") + b

payload = (
    frame({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"capabilities": {}}})
    + frame({"jsonrpc": "2.0", "method": "initialized", "params": {}})
    + frame({"jsonrpc": "2.0", "id": 2, "method": "shutdown"})
    + frame({"jsonrpc": "2.0", "method": "exit"})
)

proc = subprocess.run([syllog_bin, "lsp"], input=payload, stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=True)
raw = proc.stdout
pos = 0
msgs = []
while pos < len(raw):
    end = raw.find(b"\r\n\r\n", pos)
    assert end != -1, f"malformed LSP header at {pos}"
    hdr = raw[pos:end].decode("ascii")
    assert hdr.startswith("Content-Length:"), f"unexpected header: {hdr}"
    length = int(hdr.split(":", 1)[1].strip())
    body_start = end + 4
    body = raw[body_start:body_start + length]
    assert len(body) == length, "truncated LSP frame"
    msgs.append(json.loads(body.decode("utf-8")))
    pos = body_start + length

init_resp = next((m for m in msgs if m.get("id") == 1), None)
assert init_resp is not None and "error" not in init_resp, f"bad initialize response: {init_resp}"
assert init_resp["result"]["serverInfo"]["name"] == "syllog-lsp"
assert init_resp["result"]["capabilities"]["hoverProvider"] is True

shut_resp = next((m for m in msgs if m.get("id") == 2), None)
assert shut_resp is not None and "error" not in shut_resp, f"bad shutdown response: {shut_resp}"
assert shut_resp["result"] is None
print("lsp_protocol_install_check: PASS")
PY

(
  cd "$repo_root/examples/app03_packaged"
  syllog check .
  syllog fmt --check .
  app_out="$(syllog run .)"
  [[ "$app_out" == "20" ]] || { echo "unexpected app03 output: $app_out" >&2; exit 1; }
  syllog test
)

echo "clean_install_qualification: PASS"
