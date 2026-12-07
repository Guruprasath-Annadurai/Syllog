# Syllog M2 Package Security Report

## 1. Lockfile & Archive Verification

`crates/syllog-workspace/src/lib.rs` enforces strict offline dependency verification before compilation:

- `validate_lock_graph`: rejects missing `Syllog.lock`, unsupported lockfile format versions, duplicate package entries, missing direct or transitive dependencies, version requirement mismatches, and unreachable/orphan packages.
- `load_locked_dependency_sources` & `verify_locked_archive`: loads archives from `vendor/<name>-<version>/.syllog-package` or `.syllog/cache/<checksum>`, validates `PackageArchive` structural invariants, verifies SHA-256 content digests, and confirms dependency metadata matches `Syllog.lock`.

## 2. Regression Evidence

- `DEV-05` (`crates/syllog-workspace/tests/dev_contracts.rs`): confirms missing `Syllog.lock` when `[dependencies]` is non-empty fails cleanly.
- `tampered_locked_dependency_is_rejected` (`crates/syllog-cli/tests/reference_apps.rs`): confirms modifying a vendored `.syllog-package` archive causes `syllog check` to reject the build.
