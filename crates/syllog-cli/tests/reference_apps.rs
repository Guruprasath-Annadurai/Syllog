//! End-to-end tests for M2 reference applications.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn syllog_bin() -> &'static str {
    env!("CARGO_BIN_EXE_syllog")
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

fn verify_reference_app(app_dir: &Path, expected_output: &str, expected_tests: usize) {
    let check = Command::new(syllog_bin())
        .arg("check")
        .arg(app_dir)
        .output()
        .unwrap();
    assert!(
        check.status.success(),
        "syllog check failed for {}: {}",
        app_dir.display(),
        String::from_utf8_lossy(&check.stderr)
    );

    let inspect = Command::new(syllog_bin())
        .args(["inspect", "project"])
        .current_dir(app_dir)
        .output()
        .unwrap();
    assert!(
        inspect.status.success(),
        "syllog inspect failed for {}: {}",
        app_dir.display(),
        String::from_utf8_lossy(&inspect.stderr)
    );

    let fmt = Command::new(syllog_bin())
        .arg("fmt")
        .arg("--check")
        .arg(app_dir.join("src"))
        .output()
        .unwrap();
    assert!(
        fmt.status.success(),
        "syllog fmt --check failed for {}: {}",
        app_dir.display(),
        String::from_utf8_lossy(&fmt.stderr)
    );

    let tmp = tempfile::tempdir().unwrap();
    let wasm_out = tmp.path().join("app.wasm");
    let build = Command::new(syllog_bin())
        .arg("build")
        .arg(app_dir)
        .arg("--output")
        .arg(&wasm_out)
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "syllog build failed for {}: {}",
        app_dir.display(),
        String::from_utf8_lossy(&build.stderr)
    );
    assert!(wasm_out.is_file());

    let run = Command::new(syllog_bin())
        .arg("run")
        .arg(app_dir)
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "syllog run failed for {}: {}",
        app_dir.display(),
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&run.stdout).trim(), expected_output);

    let test = Command::new(syllog_bin())
        .arg("test")
        .current_dir(app_dir)
        .output()
        .unwrap();
    assert!(
        test.status.success(),
        "syllog test failed for {}: {}",
        app_dir.display(),
        String::from_utf8_lossy(&test.stderr)
    );
    let test_stdout = String::from_utf8_lossy(&test.stdout);
    assert!(
        test_stdout.contains(&format!("test result: ok. {expected_tests} tests")),
        "unexpected test output: {test_stdout}"
    );
}

#[test]
fn all_three_reference_apps_check_format_build_run_and_test() {
    let examples = repo_root().join("examples");
    verify_reference_app(&examples.join("app01_compute"), "25", 1);
    verify_reference_app(&examples.join("app02_decision"), "2", 1);
    verify_reference_app(&examples.join("app03_packaged"), "20", 2);
}

#[test]
fn tampered_locked_dependency_is_rejected() {
    let src_app = repo_root().join("examples").join("app03_packaged");
    let tmp = tempfile::tempdir().unwrap();
    let dst = tmp.path().join("app03_packaged");
    fs::create_dir_all(dst.join("src")).unwrap();
    fs::create_dir_all(dst.join("vendor/helpermath-0.1.0")).unwrap();
    fs::copy(src_app.join("Syllog.toml"), dst.join("Syllog.toml")).unwrap();
    fs::copy(src_app.join("Syllog.lock"), dst.join("Syllog.lock")).unwrap();
    fs::copy(src_app.join("src/main.syl"), dst.join("src/main.syl")).unwrap();
    fs::write(
        dst.join("vendor/helpermath-0.1.0/.syllog-package"),
        b"{\"tampered\":true}",
    )
    .unwrap();

    let check = Command::new(syllog_bin())
        .arg("check")
        .arg(&dst)
        .output()
        .unwrap();
    assert!(
        !check.status.success(),
        "tampered vendored package must fail check"
    );
}
