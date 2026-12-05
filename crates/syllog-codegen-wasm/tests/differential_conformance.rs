//! Phase G: Deterministic differential conformance between the reference
//! interpreter (`syllog-interpreter`) and the Wasm backend (`syllog-codegen-wasm`
//! + `syllog-runtime`) across the frozen Syllog 0.1 executable profile.

use syllog_codegen_wasm::{CodegenError, WasmOptions, emit};
use syllog_compiler::{
    PackageSource, compile_executable, compile_package_executable, lower_to_hir, lower_to_mir,
};
use syllog_interpreter::{InterpreterLimits, RuntimeError, RuntimeValue, execute};
use syllog_ir::{
    BasicBlock, DefId, LocalId, MirFunction, MirProgram, MirType, Operand, Place, Rvalue,
    Statement, Terminator,
};
use syllog_parser::parse_syl;
use syllog_runtime::{Sandbox, SandboxError, SandboxPolicy};
use syllog_semantic::analyze;

fn compile_single(source: &str) -> (syllog_ir::MirProgram, DefId) {
    let compilation = compile_executable("differential.syl", source);
    assert!(
        compilation.success(),
        "expected executable compilation to succeed, got: {:#?}",
        compilation.diagnostics
    );
    let ast = parse_syl(source).expect("source should parse");
    let analysis = analyze("differential.syl", &ast);
    let hir = lower_to_hir(&ast, &analysis.symbols).expect("HIR lowering should pass");
    let entry = hir.entry.expect("fixture must define main");
    let mir = lower_to_mir(&hir).expect("MIR lowering should pass");
    (
        mir,
        DefId {
            module: entry.module.0,
            index: entry.index,
        },
    )
}

fn assert_backends_agree(source: &str, expected: RuntimeValue) {
    let (program, entry) = compile_single(source);
    assert_mir_backends_agree(&program, entry, expected);
}

fn assert_mir_backends_agree(
    program: &syllog_ir::MirProgram,
    entry: DefId,
    expected: RuntimeValue,
) {
    let interpreted = execute(program, entry, InterpreterLimits::default())
        .expect("reference interpreter must succeed");
    assert_eq!(interpreted.value, expected, "interpreter mismatch");

    let artifact = emit(program, &WasmOptions::default()).expect("Wasm emission must succeed");
    let policy = SandboxPolicy::new(1_000_000, 64 * 1024).expect("valid policy");
    let sandbox = Sandbox::new().expect("sandbox must initialize");
    let wasm_raw = sandbox
        .execute_i64(&artifact.bytes, "main", &policy)
        .expect("Wasm execution must succeed");

    match expected {
        RuntimeValue::U64(v) => assert_eq!(wasm_raw, i64::from_le_bytes(v.to_le_bytes())),
        RuntimeValue::I64(v) => assert_eq!(wasm_raw, v),
        RuntimeValue::Bool(v) => assert_eq!(wasm_raw, i64::from(v)),
        RuntimeValue::Unit => assert_eq!(wasm_raw, 0),
        other => panic!("unexpected 0.1 executable return value {other:?}"),
    }
}

#[test]
fn diff_arithmetic_and_signed_boundaries() {
    assert_backends_agree(
        "fn neg(x: I64) -> I64 { 0 - x }\nfn main() -> I64 { neg(10) + 3 }",
        RuntimeValue::I64(-7),
    );
    assert_backends_agree(
        "fn div_signed(a: I64, b: I64) -> I64 { a / b }\nfn main() -> I64 { div_signed(0 - 42, 6) }",
        RuntimeValue::I64(-7),
    );
    assert_backends_agree(
        "fn calc(a: U64, b: U64) -> U64 { (a * b) - (a / 2) }\nfn main() -> U64 { calc(10, 5) }",
        RuntimeValue::U64(45),
    );
}

#[test]
fn diff_comparisons_and_boolean_expressions() {
    // Signed comparison: -5 < 3 must be true (I64LtS, not I64LtU).
    assert_backends_agree(
        "fn lt_signed(a: I64, b: I64) -> Bool { a < b }\nfn main() -> Bool { lt_signed(0 - 5, 3) }",
        RuntimeValue::Bool(true),
    );
    assert_backends_agree(
        "fn lt_signed(a: I64, b: I64) -> Bool { a < b }\nfn main() -> Bool { lt_signed(3, 0 - 5) }",
        RuntimeValue::Bool(false),
    );
    // Literal-left comparison against concrete I64 parameter (regression for comparison operand typing).
    assert_backends_agree(
        "fn above_ten(x: I64) -> Bool { 10 < x }\nfn main() -> Bool { above_ten(15) && (42 == 42) }",
        RuntimeValue::Bool(true),
    );
    assert_backends_agree(
        "fn main() -> Bool { (1 == 2) || (3 < 4) && (5 == 5) }",
        RuntimeValue::Bool(true),
    );
    assert_backends_agree(
        "fn same_bool(a: Bool, b: Bool) -> Bool { a == b }\nfn main() -> Bool { same_bool(true, false) }",
        RuntimeValue::Bool(false),
    );
}

#[test]
fn diff_nested_control_flow_and_enums() {
    assert_backends_agree(
        r"
enum Mode { fast, safe, strict }
fn weight(m: Mode) -> I64 {
    match m {
        Mode::fast => 10,
        Mode::safe => 20,
        Mode::strict => 30,
    }
}
fn choose(flag: Bool, m: Mode) -> I64 {
    match flag {
        true => weight(m) + 12,
        false => weight(m) - 5,
    }
}
fn main() -> I64 { choose(true, Mode::strict) }
",
        RuntimeValue::I64(42),
    );
}

#[test]
fn diff_cross_module_boolean_comparisons() {
    let compilation = compile_package_executable(vec![
        PackageSource {
            file: "src/logic.syl".into(),
            source: r"
module logic;
pub fn in_range(x: I64) -> Bool {
    (0 < x) && (x < 100)
}
pub fn is_answer(x: I64) -> Bool {
    42 == x
}
"
            .into(),
        },
        PackageSource {
            file: "src/main.syl".into(),
            source: r"
module app;
use logic::in_range;
use logic::is_answer as check_answer;
fn main() -> Bool {
    in_range(42) && check_answer(42)
}
"
            .into(),
        },
    ]);
    assert!(
        compilation.success(),
        "package compilation failed: {:#?}",
        compilation.diagnostics
    );
    let hir = compilation.hir.expect("linked HIR");
    let mir = lower_to_mir(&hir).expect("MIR lowering");
    let entry = mir.entry.expect("entry main");
    assert_mir_backends_agree(&mir, entry, RuntimeValue::Bool(true));
}

#[test]
fn diff_deterministic_generated_corpus() {
    let mut seed: u64 = 0x5EED_C0DE_0001_0002;
    for case_idx in 0..24_u64 {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        let a = (seed >> 32) % 1000 + 1;
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        let b = (seed >> 32) % 1000 + 1;
        let expected_bool = (a < b) && ((a + b) == (b + a));
        let source = format!(
            "fn f(x: U64, y: U64) -> Bool {{ (x < y) && ((x + y) == (y + x)) }}\nfn main() -> Bool {{ f({a}, {b}) }}\n"
        );
        let (program, entry) = compile_single(&source);
        let interpreted = execute(&program, entry, InterpreterLimits::default())
            .unwrap_or_else(|e| panic!("case {case_idx} interpreter failed: {e}"));
        assert_eq!(interpreted.value, RuntimeValue::Bool(expected_bool));

        let artifact = emit(&program, &WasmOptions::default()).unwrap();
        let policy = SandboxPolicy::new(1_000_000, 64 * 1024).unwrap();
        let sandbox = Sandbox::new().unwrap();
        let wasm_val = sandbox
            .execute_i64(&artifact.bytes, "main", &policy)
            .unwrap();
        assert_eq!(
            wasm_val,
            i64::from(expected_bool),
            "case {case_idx} mismatch for a={a}, b={b}"
        );
    }
}

#[test]
fn diff_division_by_zero_traps_in_both_backends() {
    let (program, entry) =
        compile_single("fn div0(x: U64) -> U64 { 42 / x }\nfn main() -> U64 { div0(0) }");
    let interp_err = execute(&program, entry, InterpreterLimits::default())
        .expect_err("interpreter must trap on divide by zero");
    assert!(matches!(interp_err, RuntimeError::Trap { .. }));

    let artifact = emit(&program, &WasmOptions::default()).unwrap();
    let policy = SandboxPolicy::new(1_000_000, 64 * 1024).unwrap();
    let sandbox = Sandbox::new().unwrap();
    let wasm_err = sandbox
        .execute_i64(&artifact.bytes, "main", &policy)
        .expect_err("Wasm must trap on divide by zero");
    assert!(matches!(wasm_err, SandboxError::Execution { .. }));
}

#[test]
fn diff_resource_exhaustion_stops_both_backends() {
    // Recursive call chain exceeding tiny instruction/fuel budgets.
    let (program, entry) = compile_single(
        "fn spin(n: U64) -> U64 { match n == 0 { true => 0, false => spin(n - 1) } }\nfn main() -> U64 { spin(500) }",
    );
    let interp_err = execute(
        &program,
        entry,
        InterpreterLimits {
            max_instructions: 25,
            ..InterpreterLimits::default()
        },
    )
    .expect_err("interpreter must stop on instruction limit");
    assert!(matches!(
        interp_err,
        RuntimeError::InstructionLimitExceeded { .. }
    ));

    let artifact = emit(&program, &WasmOptions::default()).unwrap();
    let tiny_fuel = SandboxPolicy::new(50, 64 * 1024).unwrap();
    let sandbox = Sandbox::new().unwrap();
    let wasm_err = sandbox
        .execute_i64(&artifact.bytes, "main", &tiny_fuel)
        .expect_err("Wasm must stop on fuel exhaustion");
    assert!(matches!(wasm_err, SandboxError::FuelExhausted));
}

#[test]
fn diff_invalid_source_and_invalid_ir_are_rejected_by_both_backends() {
    let bad_source = compile_executable("bad.syl", "fn main() -> Bool { 1 + true }");
    assert!(!bad_source.success());

    let bad_mir = MirProgram {
        entry: Some(DefId {
            module: 0,
            index: 0,
        }),
        functions: vec![MirFunction {
            id: DefId {
                module: 0,
                index: 0,
            },
            parameter_count: 0,
            return_type: MirType::Bool,
            locals: vec![MirType::Bool],
            blocks: vec![BasicBlock {
                statements: vec![Statement::Assign {
                    destination: Place::Local(LocalId(0)),
                    value: Rvalue::Use(Operand::Copy(LocalId(0))),
                }],
                terminator: Some(Terminator::Return),
            }],
        }],
    };
    assert!(matches!(
        execute(
            &bad_mir,
            DefId {
                module: 0,
                index: 0
            },
            InterpreterLimits::default()
        ),
        Err(RuntimeError::InvalidMir(_))
    ));
    assert!(matches!(
        emit(&bad_mir, &WasmOptions::default()),
        Err(CodegenError::InvalidMir(_))
    ));
}
