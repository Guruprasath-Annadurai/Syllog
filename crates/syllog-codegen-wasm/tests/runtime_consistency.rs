//! RT-08 differential consistency between the reference interpreter and Wasm.

use syllog_codegen_wasm::{WasmOptions, emit};
use syllog_compiler::{lower_to_hir, lower_to_mir};
use syllog_interpreter::{InterpreterLimits, RuntimeValue, execute};
use syllog_parser::parse_syl;
use syllog_runtime::{Sandbox, SandboxPolicy};
use syllog_semantic::analyze;

fn compile(source: &str) -> (syllog_ir::MirProgram, syllog_ir::DefId) {
    let ast = parse_syl(source).expect("fixture should parse");
    let analysis = analyze("rt08.syl", &ast);
    assert!(
        analysis.diagnostics.is_empty(),
        "{:#?}",
        analysis.diagnostics
    );
    let hir = lower_to_hir(&ast, &analysis.symbols).expect("fixture should lower to HIR");
    let entry = hir.entry.expect("fixture should declare main");
    let mir = lower_to_mir(&hir).expect("fixture should lower to MIR");
    (
        mir,
        syllog_ir::DefId {
            module: entry.module.0,
            index: entry.index,
        },
    )
}

#[test]
fn rt_08_interpreter_and_wasm_agree_for_supported_language_subset() {
    let cases = [
        ("fn main() -> U64 { 42 }", 42),
        (
            r"
fn increment(value: U64) -> U64 { value + 2 }
fn main() -> U64 { increment(40) }
",
            42,
        ),
        (
            r"
enum Choice { left, right }
fn score(choice: Choice) -> U64 {
    match choice {
        Choice::left => 20,
        Choice::right => 40,
    }
}
fn increment(value: U64) -> U64 { value + 2 }
fn main() -> U64 { increment(score(Choice::right)) }
",
            42,
        ),
    ];
    let policy = SandboxPolicy::new(1_000_000, 64 * 1024).expect("policy should be valid");
    let sandbox = Sandbox::new().expect("sandbox should initialize");

    for (source, expected) in cases {
        let (program, entry) = compile(source);
        let interpreted = execute(&program, entry, InterpreterLimits::default())
            .expect("reference interpreter should execute");
        assert_eq!(interpreted.value, RuntimeValue::U64(expected));

        let artifact = emit(&program, &WasmOptions::default()).expect("Wasm emission should pass");
        let wasm_result = sandbox
            .execute_i64(&artifact.bytes, "main", &policy)
            .expect("emitted Wasm should execute in the production sandbox");
        assert_eq!(wasm_result, i64::try_from(expected).unwrap());
    }
}
