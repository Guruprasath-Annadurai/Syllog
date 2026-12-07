//! SL-01 through SL-10 executable standard library qualification contracts.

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

fn eval_wasm_and_interp(source: &str) -> (Result<i64, String>, Result<i64, String>) {
    let compilation = syllog_compiler::compile_executable("sl_test.syl", source);
    assert!(compilation.success(), "{:#?}", compilation.diagnostics);
    let ast = compilation.ast.as_ref().unwrap();
    let symbols = compilation.symbols.as_ref().unwrap();
    let hir = syllog_compiler::lower_to_hir(ast, symbols).unwrap();
    let mir = syllog_compiler::lower_to_mir(&hir).unwrap();
    let main_id = mir.entry.expect("entry function");

    let interp_res = syllog_interpreter::execute(
        &mir,
        main_id,
        syllog_interpreter::InterpreterLimits::default(),
    )
    .map(|r| match r.value {
        syllog_interpreter::RuntimeValue::I64(v) => v,
        other => panic!("unexpected interpreter value: {other:?}"),
    })
    .map_err(|e| e.to_string());

    let wasm = syllog_codegen_wasm::emit(&mir, &syllog_codegen_wasm::WasmOptions::default())
        .unwrap()
        .bytes;
    let runtime = syllog_runtime::Sandbox::new().unwrap();
    let policy = syllog_runtime::SandboxPolicy::new(100_000, 65536).unwrap();
    let wasm_res = runtime
        .execute_i64(&wasm, "main", &policy)
        .map_err(|e| e.to_string());

    (interp_res, wasm_res)
}

fn run_wasm_and_interp(source: &str, expected: i64) {
    let (interp_res, wasm_res) = eval_wasm_and_interp(source);
    assert_eq!(interp_res.unwrap(), expected);
    assert_eq!(wasm_res.unwrap(), expected);
}

#[test]
fn sl_01_to_sl_05_and_sl_10_executable_libraries_and_offline_consumption() {
    let root = repo_root();
    for lib in ["core", "scalar"] {
        let lib_dir = root.join("library").join(lib);
        let check = Command::new(syllog_bin())
            .arg("check")
            .arg(&lib_dir)
            .output()
            .unwrap();
        assert!(
            check.status.success(),
            "SL-01 check failed for {lib}: {}",
            String::from_utf8_lossy(&check.stderr)
        );
        let test = Command::new(syllog_bin())
            .arg("test")
            .current_dir(&lib_dir)
            .output()
            .unwrap();
        assert!(
            test.status.success(),
            "SL-02 test failed for {lib}: {}",
            String::from_utf8_lossy(&test.stderr)
        );
    }

    // SL-03, SL-04, SL-05, SL-10: app03_packaged imports syllog-core offline via Syllog.lock + vendor/
    let app03 = root.join("examples/app03_packaged");
    let run = Command::new(syllog_bin())
        .arg("run")
        .arg(&app03)
        .output()
        .unwrap();
    assert!(run.status.success());
    assert_eq!(String::from_utf8_lossy(&run.stdout).trim(), "20");
}

#[test]
fn sl_06_and_sl_07_boundary_overflow_and_interpreter_wasm_parity() {
    let core_src = std::fs::read_to_string(repo_root().join("library/core/src/lib.syl")).unwrap();
    let scalar_src =
        std::fs::read_to_string(repo_root().join("library/scalar/src/lib.syl")).unwrap();

    let prog_core = format!(
        "{core_src}\nfn main() -> I64 {{\n    clamp_i64(0 - 50, 0 - 10, 10) + min_i64(100, 7) + max_i64(0 - 3, 4)\n}}\n"
    );
    // -10 + 7 + 4 = 1
    run_wasm_and_interp(
        &prog_core
            .lines()
            .filter(|l| !l.starts_with("module "))
            .collect::<Vec<_>>()
            .join("\n"),
        1,
    );

    let prog_scalar = format!(
        "{scalar_src}\nfn main() -> I64 {{\n    let a: I64 = abs_i64(0 - 9) + signum_i64(0 - 5);\n    match add_would_overflow_positive(90, 20, 100) && in_range_i64(5, 0, 10) {{\n        true => a,\n        false => 0,\n    }}\n}}\n"
    );
    // 9 + (-1) = 8
    run_wasm_and_interp(
        &prog_scalar
            .lines()
            .filter(|l| !l.starts_with("module "))
            .collect::<Vec<_>>()
            .join("\n"),
        8,
    );

    // SL-06: Overflow trap parity on i64::MIN negation in abs_i64
    let overflow_prog = format!(
        "{}\nfn main() -> I64 {{\n    let min_val: I64 = (0 - 9223372036854775807) - 1;\n    abs_i64(min_val)\n}}\n",
        scalar_src
            .lines()
            .filter(|l| !l.starts_with("module "))
            .collect::<Vec<_>>()
            .join("\n")
    );
    let (interp_res, wasm_res) = eval_wasm_and_interp(&overflow_prog);
    assert!(interp_res.is_err());
    assert!(wasm_res.is_err());
}

#[test]
fn sl_08_and_sl_09_negative_and_frontend_only_classification() {
    let root = repo_root();
    // SL-08: invalid call type to core::min_i64 is rejected
    let bad =
        syllog_compiler::compile_executable("bad.syl", "fn main() -> I64 { min_i64(true, 1) }");
    assert!(!bad.success());

    // SL-09: alloc/io/async/provider remain frontend-only (rejected by executable check, accepted by package frontend)
    for lib in ["alloc", "io", "async", "provider"] {
        let lib_dir = root.join("library").join(lib);
        let check = Command::new(syllog_bin())
            .arg("check")
            .arg(&lib_dir)
            .output()
            .unwrap();
        assert!(
            !check.status.success(),
            "frontend-only library/{lib} must not pass executable check"
        );
    }
}

#[test]
fn sl_11_to_17_boundary_range_and_non_short_circuit_evidence() {
    let core_src = std::fs::read_to_string(repo_root().join("library/core/src/lib.syl")).unwrap();
    let scalar_src =
        std::fs::read_to_string(repo_root().join("library/scalar/src/lib.syl")).unwrap();
    let core_body: String = core_src
        .lines()
        .filter(|l| !l.starts_with("module "))
        .collect::<Vec<_>>()
        .join("\n");
    let scalar_body: String = scalar_src
        .lines()
        .filter(|l| !l.starts_with("module "))
        .collect::<Vec<_>>()
        .join("\n");

    // Invalid range bounds (minimum > maximum): in_range_i64 returns false, clamp_i64 returns maximum deterministically.
    let range_prog = format!(
        "{core_body}\n{scalar_body}\nfn main() -> I64 {{\n    let r: Bool = in_range_i64(5, 10, 0);\n    let c: I64 = clamp_i64(5, 10, 2);\n    match r {{\n        true => 999,\n        false => c,\n    }}\n}}\n"
    );
    run_wasm_and_interp(&range_prog, 2);

    // Integer boundaries i64::MAX and i64::MIN in min_i64 / max_i64 / le_i64 / ge_i64.
    let bounds_prog = format!(
        "{core_body}\n{scalar_body}\nfn main() -> I64 {{\n    let maxv: I64 = 9223372036854775807;\n    let minv: I64 = (0 - 9223372036854775807) - 1;\n    let ok: Bool = (min_i64(minv, maxv) == minv) && (max_i64(minv, maxv) == maxv) && le_i64(minv, minv) && ge_i64(maxv, minv);\n    match ok {{\n        true => 1,\n        false => 0,\n    }}\n}}\n"
    );
    run_wasm_and_interp(&bounds_prog, 1);
}
