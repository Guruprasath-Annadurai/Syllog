# Syllog M2 Dev Server Report

## 1. Overview

`crates/syllog-dev-server/src/lib.rs` and `crates/syllog-cli/src/commands/dev.rs` implement the live development watcher powered by `syllog-workspace`.

## 2. Truthful Lifecycle Events

- Watches `Syllog.toml`, `Syllog.lock`, and target `.syl` sources via `target_watched_files` and `target_fingerprint`.
- Reloads `Syllog.toml` when the manifest changes.
- Emits truthful `DevEvent::Building`, `DevEvent::Diagnostics`, and `DevEvent::Ready` events without fabricated `RuntimeRestarted` events.
- Clears stale diagnostics on recovery when source errors are fixed (`DEV-08`).

## 3. Verification

- `cargo test -p syllog-dev-server` passes all rebuild and diagnostic recovery tests.
- `crates/syllog-cli/tests/dev.rs` verifies `syllog dev` CLI behavior.
