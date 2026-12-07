//! FMT-07, FMT-09, and FMT-10 CLI formatting and semantic parity contracts.

use std::fs;
use std::process::Command;

fn syllog_bin() -> &'static str {
    env!("CARGO_BIN_EXE_syllog")
}

#[test]
fn fmt_07_09_10_multifile_atomic_and_executable_semantic_parity() {
    let tmp = tempfile::tempdir().unwrap();

    // FMT-10: Executable semantic parity before and after formatting
    let prog = tmp.path().join("parity.syl");
    let unformatted = "fn  helper(x:I64,y:I64)->I64{x*2+y}\nfn  main()->I64{helper(10,5)}\n";
    fs::write(&prog, unformatted).unwrap();

    let run_before = Command::new(syllog_bin())
        .arg("run")
        .arg(&prog)
        .output()
        .unwrap();
    assert!(run_before.status.success());
    let out_before = String::from_utf8_lossy(&run_before.stdout)
        .trim()
        .to_owned();
    assert_eq!(out_before, "25");

    let fmt_ok = Command::new(syllog_bin())
        .arg("fmt")
        .arg(&prog)
        .output()
        .unwrap();
    assert!(fmt_ok.status.success());

    let run_after = Command::new(syllog_bin())
        .arg("run")
        .arg(&prog)
        .output()
        .unwrap();
    assert!(run_after.status.success());
    assert_eq!(
        String::from_utf8_lossy(&run_after.stdout).trim(),
        out_before
    );

    // FMT-07 & FMT-09: Multi-file formatting with invalid sibling does not partially corrupt invalid file
    let dir = tmp.path().join("batch");
    fs::create_dir_all(&dir).unwrap();
    let valid_a = dir.join("a.syl");
    let invalid_b = dir.join("b.syl");
    let valid_raw = "fn   a()->I64{1}\n";
    let invalid_raw = "fn broken( { -> }\n";
    fs::write(&valid_a, valid_raw).unwrap();
    fs::write(&invalid_b, invalid_raw).unwrap();

    let fmt_batch = Command::new(syllog_bin())
        .arg("fmt")
        .arg(&dir)
        .output()
        .unwrap();
    assert!(!fmt_batch.status.success());
    assert_eq!(fs::read_to_string(&invalid_b).unwrap(), invalid_raw);
}
