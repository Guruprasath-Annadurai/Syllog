#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
prefix="$(mktemp -d)"
ws="$(mktemp -d)"
trap 'rm -rf "$prefix" "$ws"' EXIT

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

syllog --version
(
  cd "$ws"
  syllog new demo --template basic
  cd "$ws/demo"
  syllog check .
  syllog fmt --check .
  syllog build . --target wasm32-syllog --output "$ws/demo.wasm"
  syllog run .
  syllog test
  syllog inspect project >/dev/null
  syllog dev --once
  init='{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}'
  shut='{"jsonrpc":"2.0","id":2,"method":"shutdown"}'
  exit_msg='{"jsonrpc":"2.0","method":"exit"}'
  lsp_out="$(printf 'Content-Length: %d\r\n\r\n%sContent-Length: %d\r\n\r\n%sContent-Length: %d\r\n\r\n%s' \
    "${#init}" "$init" "${#shut}" "$shut" "${#exit_msg}" "$exit_msg" | syllog lsp)"
  if [[ -z "$lsp_out" ]]; then
    echo "error: syllog lsp produced empty response" >&2
    exit 1
  fi
)

(
  cd "$repo_root/examples/app03_packaged"
  syllog check .
  syllog fmt --check .
  syllog run .
  syllog test
)

echo "clean_install_qualification: PASS"
