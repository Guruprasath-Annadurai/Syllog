//! Phase G: Deterministic differential conformance between the reference
//! interpreter (`syllog-interpreter`) and the Wasm backend (`syllog-codegen-wasm`
//! + `syllog-runtime`) across the frozen Syllog 0.1 executable profile.

use syllog_codegen_wasm::{CodegenError, WasmOptions, emit};
use syllog_compiler::{
    PackageSource, compile_executable, compile_package_executable, lower_to_hir, lower_to_mir,
};
use syllog_interpreter::{InterpreterLimits, RuntimeError, RuntimeValue, execute};
use syllog_ir::{
    BasicBlock, BinaryOp, BlockId, Constant, DefId, LocalId, MirFunction, MirProgram, MirType,
    Operand, Place, Rvalue, Statement, Terminator,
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

fn assert_backends_trap(source: &str, case_id: &str) {
    let (program, entry) = compile_single(source);
    assert_mir_backends_trap(&program, entry, case_id);
}

fn assert_mir_backends_trap(program: &MirProgram, entry: DefId, case_id: &str) {
    let interp_err = execute(program, entry, InterpreterLimits::default())
        .expect_err(&format!("{case_id}: reference interpreter must trap"));
    assert!(
        matches!(interp_err, RuntimeError::Trap { .. }),
        "{case_id}: expected interpreter Trap, got {interp_err:?}"
    );

    let artifact = emit(program, &WasmOptions::default())
        .unwrap_or_else(|e| panic!("{case_id}: Wasm emission failed: {e}"));
    let policy = SandboxPolicy::new(1_000_000, 64 * 1024).expect("valid policy");
    let sandbox = Sandbox::new().expect("sandbox must initialize");
    let wasm_err = sandbox
        .execute_i64(&artifact.bytes, "main", &policy)
        .expect_err(&format!("{case_id}: Wasm sandbox must trap"));
    assert!(
        matches!(wasm_err, SandboxError::Execution { .. }),
        "{case_id}: expected Wasm Execution trap, got {wasm_err:?}"
    );
}

fn mir_binary_program(
    ty: MirType,
    op: BinaryOp,
    left: Constant,
    right: Constant,
) -> (MirProgram, DefId) {
    let entry = DefId {
        module: 0,
        index: 0,
    };
    let program = MirProgram {
        entry: Some(entry),
        functions: vec![MirFunction {
            id: entry,
            parameter_count: 0,
            return_type: ty.clone(),
            locals: vec![ty],
            blocks: vec![BasicBlock {
                statements: vec![Statement::Assign {
                    destination: Place::Local(LocalId(0)),
                    value: Rvalue::Binary {
                        operator: op,
                        left: Operand::Constant(left),
                        right: Operand::Constant(right),
                    },
                }],
                terminator: Some(Terminator::Return),
            }],
        }],
    };
    (program, entry)
}

#[test]
fn diff_arith_01_to_13_overflow_underflow_and_div_by_zero_parity() {
    // Source-constructed I64 boundary: i64::MAX = 9223372036854775807, i64::MIN = (0 - 9223372036854775807) - 1
    // ARITH-01: I64 maximum + 1
    assert_backends_trap(
        "fn add_i64(a: I64, b: I64) -> I64 { a + b }\nfn main() -> I64 { add_i64(9223372036854775807, 1) }",
        "ARITH-01 (source)",
    );
    let (m, e) = mir_binary_program(
        MirType::I64,
        BinaryOp::Add,
        Constant::I64(i64::MAX),
        Constant::I64(1),
    );
    assert_mir_backends_trap(&m, e, "ARITH-01 (MIR)");

    // ARITH-02: I64 minimum + (-1)
    assert_backends_trap(
        "fn min_i64() -> I64 { (0 - 9223372036854775807) - 1 }\nfn neg1() -> I64 { 0 - 1 }\nfn main() -> I64 { min_i64() + neg1() }",
        "ARITH-02 (source)",
    );
    let (m, e) = mir_binary_program(
        MirType::I64,
        BinaryOp::Add,
        Constant::I64(i64::MIN),
        Constant::I64(-1),
    );
    assert_mir_backends_trap(&m, e, "ARITH-02 (MIR)");

    // ARITH-03: I64 minimum - 1
    assert_backends_trap(
        "fn min_i64() -> I64 { (0 - 9223372036854775807) - 1 }\nfn main() -> I64 { min_i64() - 1 }",
        "ARITH-03 (source)",
    );

    // ARITH-04: I64 maximum - (-1)
    assert_backends_trap(
        "fn neg1() -> I64 { 0 - 1 }\nfn main() -> I64 { 9223372036854775807 - neg1() }",
        "ARITH-04 (source)",
    );

    // ARITH-05: I64 multiplication positive overflow
    assert_backends_trap(
        "fn mul_i64(a: I64, b: I64) -> I64 { a * b }\nfn main() -> I64 { mul_i64(9223372036854775807, 2) }",
        "ARITH-05 (source)",
    );

    // ARITH-06: I64 multiplication negative overflow
    assert_backends_trap(
        "fn min_i64() -> I64 { (0 - 9223372036854775807) - 1 }\nfn main() -> I64 { min_i64() * 2 }",
        "ARITH-06 (MIN * 2)",
    );
    assert_backends_trap(
        "fn neg2() -> I64 { 0 - 2 }\nfn main() -> I64 { 9223372036854775807 * neg2() }",
        "ARITH-06 (MAX * -2)",
    );

    // ARITH-07: I64 minimum * -1
    assert_backends_trap(
        "fn min_i64() -> I64 { (0 - 9223372036854775807) - 1 }\nfn neg1() -> I64 { 0 - 1 }\nfn main() -> I64 { min_i64() * neg1() }",
        "ARITH-07 (source)",
    );
    let (m, e) = mir_binary_program(
        MirType::I64,
        BinaryOp::Multiply,
        Constant::I64(i64::MIN),
        Constant::I64(-1),
    );
    assert_mir_backends_trap(&m, e, "ARITH-07 (MIR)");

    // ARITH-08: I64 minimum / -1
    assert_backends_trap(
        "fn min_i64() -> I64 { (0 - 9223372036854775807) - 1 }\nfn neg1() -> I64 { 0 - 1 }\nfn main() -> I64 { min_i64() / neg1() }",
        "ARITH-08 (source)",
    );

    // ARITH-09: I64 division by zero
    assert_backends_trap(
        "fn div_i64(a: I64, b: I64) -> I64 { a / b }\nfn main() -> I64 { div_i64(42, 0) }",
        "ARITH-09 (source)",
    );

    // ARITH-10: U64 maximum + 1
    // Note: parser integer literals are bounded to i64::MAX (9223372036854775807);
    // construct u64::MAX legally via (9223372036854775807 + 9223372036854775807) + 1 and via MIR.
    assert_backends_trap(
        "fn max_u64() -> U64 { (9223372036854775807 + 9223372036854775807) + 1 }\nfn main() -> U64 { max_u64() + 1 }",
        "ARITH-10 (source)",
    );
    let (m, e) = mir_binary_program(
        MirType::U64,
        BinaryOp::Add,
        Constant::U64(u64::MAX),
        Constant::U64(1),
    );
    assert_mir_backends_trap(&m, e, "ARITH-10 (MIR)");

    // ARITH-11: U64 zero - 1
    assert_backends_trap(
        "fn sub_u64(a: U64, b: U64) -> U64 { a - b }\nfn main() -> U64 { sub_u64(0, 1) }",
        "ARITH-11 (source)",
    );

    // ARITH-12: U64 multiplication overflow
    assert_backends_trap(
        "fn max_u64() -> U64 { (9223372036854775807 + 9223372036854775807) + 1 }\nfn main() -> U64 { max_u64() * 2 }",
        "ARITH-12 (MAX * 2)",
    );
    assert_backends_trap(
        "fn mul_u64(a: U64, b: U64) -> U64 { a * b }\nfn main() -> U64 { mul_u64(4294967296, 4294967296) }",
        "ARITH-12 (2^32 * 2^32)",
    );

    // ARITH-13: U64 division by zero
    assert_backends_trap(
        "fn max_u64() -> U64 { (9223372036854775807 + 9223372036854775807) + 1 }\nfn div_u64(a: U64, b: U64) -> U64 { a / b }\nfn main() -> U64 { div_u64(max_u64(), 0) }",
        "ARITH-13 (source)",
    );
}

#[test]
fn diff_arith_14_15_non_overflowing_boundaries() {
    // ARITH-14: Non-overflowing signed boundary operations
    assert_backends_agree(
        "fn main() -> I64 { 9223372036854775807 + 0 }",
        RuntimeValue::I64(i64::MAX),
    );
    assert_backends_agree(
        "fn min_i64() -> I64 { (0 - 9223372036854775807) - 1 }\nfn main() -> I64 { min_i64() + 1 }",
        RuntimeValue::I64(i64::MIN + 1),
    );
    assert_backends_agree(
        "fn neg1() -> I64 { 0 - 1 }\nfn main() -> I64 { 9223372036854775807 * neg1() }",
        RuntimeValue::I64(-i64::MAX),
    );
    assert_backends_agree(
        "fn min_i64() -> I64 { (0 - 9223372036854775807) - 1 }\nfn main() -> I64 { min_i64() - min_i64() }",
        RuntimeValue::I64(0),
    );
    assert_backends_agree(
        "fn min_i64() -> I64 { (0 - 9223372036854775807) - 1 }\nfn main() -> I64 { min_i64() / 2 }",
        RuntimeValue::I64(i64::MIN / 2),
    );

    // ARITH-15: Non-overflowing unsigned boundary operations
    assert_backends_agree(
        "fn max_u64() -> U64 { (9223372036854775807 + 9223372036854775807) + 1 }\nfn main() -> U64 { max_u64() + 0 }",
        RuntimeValue::U64(u64::MAX),
    );
    assert_backends_agree(
        "fn max_u64() -> U64 { (9223372036854775807 + 9223372036854775807) + 1 }\nfn main() -> U64 { max_u64() - 1 }",
        RuntimeValue::U64(u64::MAX - 1),
    );
    assert_backends_agree(
        "fn max_u64() -> U64 { (9223372036854775807 + 9223372036854775807) + 1 }\nfn main() -> U64 { max_u64() * 0 }",
        RuntimeValue::U64(0),
    );
    assert_backends_agree(
        "fn max_u64() -> U64 { (9223372036854775807 + 9223372036854775807) + 1 }\nfn main() -> U64 { 0 * max_u64() }",
        RuntimeValue::U64(0),
    );
    assert_backends_agree(
        "fn max_u64() -> U64 { (9223372036854775807 + 9223372036854775807) + 1 }\nfn main() -> U64 { max_u64() / 1 }",
        RuntimeValue::U64(u64::MAX),
    );
    assert_backends_agree(
        "fn max_u64() -> U64 { (9223372036854775807 + 9223372036854775807) + 1 }\nfn main() -> U64 { max_u64() - max_u64() }",
        RuntimeValue::U64(0),
    );
}

#[test]
fn diff_arith_16_17_nested_and_cross_module_failure_propagation() {
    // ARITH-16: Arithmetic failures propagated through nested function calls
    assert_backends_trap(
        r"
fn leaf(x: I64) -> I64 { x + 1 }
fn mid(x: I64) -> I64 { leaf(x) + 2 }
fn main() -> I64 { mid(9223372036854775807) }
",
        "ARITH-16 (nested I64 overflow)",
    );
    assert_backends_trap(
        r"
fn leaf(x: U64) -> U64 { x - 1 }
fn mid(x: U64) -> U64 { leaf(x) * 2 }
fn main() -> U64 { mid(0) }
",
        "ARITH-16 (nested U64 underflow)",
    );

    // ARITH-17: Arithmetic failures propagated through cross-module function calls
    let compilation = compile_package_executable(vec![
        PackageSource {
            file: "src/math.syl".into(),
            source: r"
module math;
pub fn checked_inc(x: I64) -> I64 { x + 1 }
"
            .into(),
        },
        PackageSource {
            file: "src/main.syl".into(),
            source: r"
module app;
use math::checked_inc;
fn main() -> I64 { checked_inc(9223372036854775807) }
"
            .into(),
        },
    ]);
    assert!(compilation.success(), "{:#?}", compilation.diagnostics);
    let hir = compilation.hir.expect("linked HIR");
    let mir = lower_to_mir(&hir).expect("MIR lowering");
    let entry = mir.entry.expect("entry main");
    assert_mir_backends_trap(&mir, entry, "ARITH-17 (cross-module overflow)");
}

#[test]
fn diff_arith_18_generated_boundary_corpus() {
    let i64_vals = [
        0_i64,
        1,
        -1,
        2,
        -2,
        i64::MAX - 1,
        i64::MAX,
        i64::MIN + 1,
        i64::MIN,
    ];
    let ops = [
        BinaryOp::Add,
        BinaryOp::Subtract,
        BinaryOp::Multiply,
        BinaryOp::Divide,
    ];
    for &op in &ops {
        for &a in &i64_vals {
            for &b in &i64_vals {
                let expected = match op {
                    BinaryOp::Add => a.checked_add(b),
                    BinaryOp::Subtract => a.checked_sub(b),
                    BinaryOp::Multiply => a.checked_mul(b),
                    BinaryOp::Divide => a.checked_div(b),
                    _ => unreachable!(),
                };
                let (program, entry) =
                    mir_binary_program(MirType::I64, op, Constant::I64(a), Constant::I64(b));
                match expected {
                    Some(v) => assert_mir_backends_agree(&program, entry, RuntimeValue::I64(v)),
                    None => assert_mir_backends_trap(
                        &program,
                        entry,
                        &format!("ARITH-18 I64 {op:?}({a}, {b})"),
                    ),
                }
            }
        }
    }

    let u64_vals = [0_u64, 1, 2, 1 << 32, u64::MAX - 1, u64::MAX];
    for &op in &ops {
        for &a in &u64_vals {
            for &b in &u64_vals {
                let expected = match op {
                    BinaryOp::Add => a.checked_add(b),
                    BinaryOp::Subtract => a.checked_sub(b),
                    BinaryOp::Multiply => a.checked_mul(b),
                    BinaryOp::Divide => a.checked_div(b),
                    _ => unreachable!(),
                };
                let (program, entry) =
                    mir_binary_program(MirType::U64, op, Constant::U64(a), Constant::U64(b));
                match expected {
                    Some(v) => assert_mir_backends_agree(&program, entry, RuntimeValue::U64(v)),
                    None => assert_mir_backends_trap(
                        &program,
                        entry,
                        &format!("ARITH-18 U64 {op:?}({a}, {b})"),
                    ),
                }
            }
        }
    }
}

#[test]
fn diff_malformed_binary_mir_rejected_by_both_backends() {
    let cases = [
        (
            "Bool + Bool",
            MirType::Bool,
            BinaryOp::Add,
            Constant::Bool(true),
            Constant::Bool(false),
        ),
        (
            "Unit - Unit",
            MirType::Unit,
            BinaryOp::Subtract,
            Constant::Unit,
            Constant::Unit,
        ),
        (
            "Bool < Bool",
            MirType::Bool,
            BinaryOp::Less,
            Constant::Bool(false),
            Constant::Bool(true),
        ),
        (
            "I64 + U64",
            MirType::I64,
            BinaryOp::Add,
            Constant::I64(1),
            Constant::U64(2),
        ),
        (
            "I64 && I64",
            MirType::Bool,
            BinaryOp::And,
            Constant::I64(1),
            Constant::I64(1),
        ),
        (
            "I64 + I64 -> Bool",
            MirType::Bool,
            BinaryOp::Add,
            Constant::I64(1),
            Constant::I64(2),
        ),
    ];
    for (label, ret_ty, op, left, right) in cases {
        let (program, entry) = mir_binary_program(ret_ty, op, left, right);
        assert!(
            matches!(
                execute(&program, entry, InterpreterLimits::default()),
                Err(RuntimeError::InvalidMir(_))
            ),
            "{label}: interpreter must reject malformed MIR"
        );
        assert!(
            matches!(
                emit(&program, &WasmOptions::default()),
                Err(CodegenError::InvalidMir(_))
            ),
            "{label}: Wasm codegen must reject malformed MIR"
        );
    }
}

#[test]
fn diff_unit_and_enum_equality_and_unit_return() {
    assert_backends_agree(
        "fn noop() -> () { return; }\nfn main() -> () { noop() }",
        RuntimeValue::Unit,
    );
    assert_backends_agree(
        "fn noop() -> () { return; }\nfn same_unit(a: (), b: ()) -> Bool { a == b }\nfn main() -> Bool { same_unit(noop(), noop()) }",
        RuntimeValue::Bool(true),
    );
    assert_backends_agree(
        "enum Color { red, green, blue }\nfn main() -> Bool { (Color::red == Color::red) && ((Color::red == Color::blue) == false) }",
        RuntimeValue::Bool(true),
    );
}

#[test]
fn diff_agg_01_to_06_payload_bearing_aggregates_rejected_by_wasm() {
    let entry = DefId {
        module: 0,
        index: 0,
    };
    let agg_ty = DefId {
        module: 0,
        index: 99,
    };
    let make_agg_prog = |stmts: Vec<Statement>, locals: Vec<MirType>, ret: MirType| MirProgram {
        entry: Some(entry),
        functions: vec![MirFunction {
            id: entry,
            parameter_count: 0,
            return_type: ret,
            locals,
            blocks: vec![BasicBlock {
                statements: stmts,
                terminator: Some(Terminator::Return),
            }],
        }],
    };

    // AGG-01: Single payload-bearing Aggregate rejected by Wasm emit
    let agg_01 = make_agg_prog(
        vec![Statement::Assign {
            destination: Place::Local(LocalId(0)),
            value: Rvalue::Aggregate {
                ty: agg_ty,
                discriminant: 0,
                fields: vec![Operand::Constant(Constant::I64(1))],
            },
        }],
        vec![MirType::Aggregate(agg_ty)],
        MirType::Aggregate(agg_ty),
    );
    assert!(matches!(
        emit(&agg_01, &WasmOptions::default()),
        Err(CodegenError::UnsupportedOperation(_))
    ));

    // AGG-02: IQ-DEF-01 regression — same discriminant, different fields equality must NOT silently return true
    let agg_02 = make_agg_prog(
        vec![
            Statement::Assign {
                destination: Place::Local(LocalId(1)),
                value: Rvalue::Aggregate {
                    ty: agg_ty,
                    discriminant: 0,
                    fields: vec![Operand::Constant(Constant::I64(1))],
                },
            },
            Statement::Assign {
                destination: Place::Local(LocalId(2)),
                value: Rvalue::Aggregate {
                    ty: agg_ty,
                    discriminant: 0,
                    fields: vec![Operand::Constant(Constant::I64(2))],
                },
            },
            Statement::Assign {
                destination: Place::Local(LocalId(0)),
                value: Rvalue::Binary {
                    operator: BinaryOp::Equal,
                    left: Operand::Move(LocalId(1)),
                    right: Operand::Move(LocalId(2)),
                },
            },
        ],
        vec![
            MirType::Bool,
            MirType::Aggregate(agg_ty),
            MirType::Aggregate(agg_ty),
        ],
        MirType::Bool,
    );
    assert_eq!(
        execute(&agg_02, entry, InterpreterLimits::default())
            .unwrap()
            .value,
        RuntimeValue::Bool(false)
    );
    assert!(matches!(
        emit(&agg_02, &WasmOptions::default()),
        Err(CodegenError::UnsupportedOperation(_))
    ));
}

#[test]
fn diff_agg_03_to_06_payload_fields_and_place_field_rejected() {
    let entry = DefId {
        module: 0,
        index: 0,
    };
    let agg_ty = DefId {
        module: 0,
        index: 99,
    };
    let make_agg_prog = |stmts: Vec<Statement>, locals: Vec<MirType>, ret: MirType| MirProgram {
        entry: Some(entry),
        functions: vec![MirFunction {
            id: entry,
            parameter_count: 0,
            return_type: ret,
            locals,
            blocks: vec![BasicBlock {
                statements: stmts,
                terminator: Some(Terminator::Return),
            }],
        }],
    };

    // AGG-03..AGG-06: String field, nested aggregate field, Place::Field borrow/drop rejected by Wasm emit
    let agg_03 = make_agg_prog(
        vec![Statement::Assign {
            destination: Place::Local(LocalId(0)),
            value: Rvalue::Aggregate {
                ty: agg_ty,
                discriminant: 0,
                fields: vec![Operand::Constant(Constant::String("s".into()))],
            },
        }],
        vec![MirType::Aggregate(agg_ty)],
        MirType::Aggregate(agg_ty),
    );
    assert!(emit(&agg_03, &WasmOptions::default()).is_err());

    // AGG-04: Nested Aggregate field rejected by Wasm emit
    let agg_04 = make_agg_prog(
        vec![
            Statement::Assign {
                destination: Place::Local(LocalId(1)),
                value: Rvalue::Aggregate {
                    ty: agg_ty,
                    discriminant: 1,
                    fields: Vec::new(),
                },
            },
            Statement::Assign {
                destination: Place::Local(LocalId(0)),
                value: Rvalue::Aggregate {
                    ty: agg_ty,
                    discriminant: 0,
                    fields: vec![Operand::Move(LocalId(1))],
                },
            },
        ],
        vec![MirType::Aggregate(agg_ty), MirType::Aggregate(agg_ty)],
        MirType::Aggregate(agg_ty),
    );
    assert!(matches!(
        emit(&agg_04, &WasmOptions::default()),
        Err(CodegenError::UnsupportedOperation(_))
    ));
}

#[test]
fn diff_agg_05_to_06_place_field_rejected_by_wasm() {
    let entry = DefId {
        module: 0,
        index: 0,
    };
    let agg_ty = DefId {
        module: 0,
        index: 99,
    };
    let make_agg_prog = |stmts: Vec<Statement>, locals: Vec<MirType>, ret: MirType| MirProgram {
        entry: Some(entry),
        functions: vec![MirFunction {
            id: entry,
            parameter_count: 0,
            return_type: ret,
            locals,
            blocks: vec![BasicBlock {
                statements: stmts,
                terminator: Some(Terminator::Return),
            }],
        }],
    };

    // AGG-05: Place::Field in Statement::Drop rejected by Wasm emit
    let agg_05 = make_agg_prog(
        vec![
            Statement::Assign {
                destination: Place::Local(LocalId(1)),
                value: Rvalue::Aggregate {
                    ty: agg_ty,
                    discriminant: 0,
                    fields: Vec::new(),
                },
            },
            Statement::Drop(Place::Field {
                base: LocalId(1),
                field: 0,
            }),
            Statement::Assign {
                destination: Place::Local(LocalId(0)),
                value: Rvalue::Use(Operand::Constant(Constant::Unit)),
            },
        ],
        vec![MirType::Unit, MirType::Aggregate(agg_ty)],
        MirType::Unit,
    );
    assert!(matches!(
        emit(&agg_05, &WasmOptions::default()),
        Err(CodegenError::UnsupportedOperation(_))
    ));

    let agg_06 = make_agg_prog(
        vec![
            Statement::Assign {
                destination: Place::Local(LocalId(1)),
                value: Rvalue::Aggregate {
                    ty: agg_ty,
                    discriminant: 0,
                    fields: Vec::new(),
                },
            },
            Statement::Assign {
                destination: Place::Local(LocalId(0)),
                value: Rvalue::Borrow {
                    mutable: false,
                    place: Place::Field {
                        base: LocalId(1),
                        field: 0,
                    },
                },
            },
        ],
        vec![
            MirType::Reference {
                mutable: false,
                inner: Box::new(MirType::I64),
            },
            MirType::Aggregate(agg_ty),
        ],
        MirType::Reference {
            mutable: false,
            inner: Box::new(MirType::I64),
        },
    );
    assert!(emit(&agg_06, &WasmOptions::default()).is_err());
}

#[test]
fn diff_agg_07_to_10_payload_free_enums_and_source_rejection() {
    let entry = DefId {
        module: 0,
        index: 0,
    };
    let agg_ty = DefId {
        module: 0,
        index: 99,
    };
    // AGG-07..AGG-08: Payload-free Aggregate equality matches in both backends
    let agg_eq = MirProgram {
        entry: Some(entry),
        functions: vec![MirFunction {
            id: entry,
            parameter_count: 0,
            return_type: MirType::Bool,
            locals: vec![
                MirType::Bool,
                MirType::Aggregate(agg_ty),
                MirType::Aggregate(agg_ty),
            ],
            blocks: vec![BasicBlock {
                statements: vec![
                    Statement::Assign {
                        destination: Place::Local(LocalId(1)),
                        value: Rvalue::Aggregate {
                            ty: agg_ty,
                            discriminant: 2,
                            fields: Vec::new(),
                        },
                    },
                    Statement::Assign {
                        destination: Place::Local(LocalId(2)),
                        value: Rvalue::Aggregate {
                            ty: agg_ty,
                            discriminant: 2,
                            fields: Vec::new(),
                        },
                    },
                    Statement::Assign {
                        destination: Place::Local(LocalId(0)),
                        value: Rvalue::Binary {
                            operator: BinaryOp::Equal,
                            left: Operand::Move(LocalId(1)),
                            right: Operand::Move(LocalId(2)),
                        },
                    },
                ],
                terminator: Some(Terminator::Return),
            }],
        }],
    };
    assert_mir_backends_agree(&agg_eq, entry, RuntimeValue::Bool(true));

    // AGG-09: Payload-free enum returned from helper and matched in SwitchInt
    assert_backends_agree(
        r"
enum Tier { low, mid, high }
fn pick(x: I64) -> Tier { match x < 10 { true => Tier::low, false => Tier::high } }
fn main() -> I64 { match pick(15) { Tier::low => 1, Tier::mid => 2, Tier::high => 3 } }
",
        RuntimeValue::I64(3),
    );

    // AGG-10: Source-level payload-bearing enum rejected by compile_executable (SYL3003)
    let bad_enum = compile_executable(
        "payload_enum.syl",
        "enum Val { num(I64), none }\nfn main() -> I64 { match Val::none { Val::num(v) => v, Val::none => 0 } }",
    );
    assert!(!bad_enum.success());
}

#[test]
fn diff_disc_08_to_13_discriminant_admission_and_parity() {
    let entry = DefId {
        module: 0,
        index: 0,
    };
    let disc_const_prog = |c: Constant| MirProgram {
        entry: Some(entry),
        functions: vec![MirFunction {
            id: entry,
            parameter_count: 0,
            return_type: MirType::U64,
            locals: vec![MirType::U64],
            blocks: vec![BasicBlock {
                statements: vec![Statement::Assign {
                    destination: Place::Local(LocalId(0)),
                    value: Rvalue::Discriminant(Operand::Constant(c)),
                }],
                terminator: Some(Terminator::Return),
            }],
        }],
    };

    // DISC-08..DISC-10: Discriminant on I64, U64, Unit rejected with InvalidMir by both backends
    for bad_const in [Constant::I64(42), Constant::U64(42), Constant::Unit] {
        let prog = disc_const_prog(bad_const);
        assert!(matches!(
            execute(&prog, entry, InterpreterLimits::default()),
            Err(RuntimeError::InvalidMir(_))
        ));
        assert!(matches!(
            emit(&prog, &WasmOptions::default()),
            Err(CodegenError::InvalidMir(_))
        ));
    }

    // DISC-11: Discriminant on Bool(false/true) -> U64(0/1) in both backends
    assert_mir_backends_agree(
        &disc_const_prog(Constant::Bool(false)),
        entry,
        RuntimeValue::U64(0),
    );
    assert_mir_backends_agree(
        &disc_const_prog(Constant::Bool(true)),
        entry,
        RuntimeValue::U64(1),
    );
}

#[test]
fn diff_disc_12_to_13_aggregate_discriminant_and_switch_parity() {
    let entry = DefId {
        module: 0,
        index: 0,
    };

    // DISC-12: Discriminant on payload-free Aggregate -> U64(3) in both backends
    let agg_ty = DefId {
        module: 0,
        index: 7,
    };
    let agg_disc = MirProgram {
        entry: Some(entry),
        functions: vec![MirFunction {
            id: entry,
            parameter_count: 0,
            return_type: MirType::U64,
            locals: vec![MirType::U64, MirType::Aggregate(agg_ty)],
            blocks: vec![BasicBlock {
                statements: vec![
                    Statement::Assign {
                        destination: Place::Local(LocalId(1)),
                        value: Rvalue::Aggregate {
                            ty: agg_ty,
                            discriminant: 3,
                            fields: Vec::new(),
                        },
                    },
                    Statement::Assign {
                        destination: Place::Local(LocalId(0)),
                        value: Rvalue::Discriminant(Operand::Move(LocalId(1))),
                    },
                ],
                terminator: Some(Terminator::Return),
            }],
        }],
    };
    assert_mir_backends_agree(&agg_disc, entry, RuntimeValue::U64(3));

    // DISC-13: Discriminant(Aggregate) feeding Terminator::SwitchInt dispatches identically
    let disc_switch = MirProgram {
        entry: Some(entry),
        functions: vec![MirFunction {
            id: entry,
            parameter_count: 0,
            return_type: MirType::I64,
            locals: vec![MirType::I64, MirType::Aggregate(agg_ty), MirType::U64],
            blocks: vec![
                BasicBlock {
                    statements: vec![
                        Statement::Assign {
                            destination: Place::Local(LocalId(1)),
                            value: Rvalue::Aggregate {
                                ty: agg_ty,
                                discriminant: 2,
                                fields: Vec::new(),
                            },
                        },
                        Statement::Assign {
                            destination: Place::Local(LocalId(2)),
                            value: Rvalue::Discriminant(Operand::Move(LocalId(1))),
                        },
                    ],
                    terminator: Some(Terminator::SwitchInt {
                        value: Operand::Copy(LocalId(2)),
                        targets: vec![(0, BlockId(1)), (2, BlockId(2))],
                        otherwise: BlockId(1),
                    }),
                },
                BasicBlock {
                    statements: vec![Statement::Assign {
                        destination: Place::Local(LocalId(0)),
                        value: Rvalue::Use(Operand::Constant(Constant::I64(-1))),
                    }],
                    terminator: Some(Terminator::Return),
                },
                BasicBlock {
                    statements: vec![Statement::Assign {
                        destination: Place::Local(LocalId(0)),
                        value: Rvalue::Use(Operand::Constant(Constant::I64(77))),
                    }],
                    terminator: Some(Terminator::Return),
                },
            ],
        }],
    };
    assert_mir_backends_agree(&disc_switch, entry, RuntimeValue::I64(77));
}

#[test]
fn diff_independent_splitmix64_256_case_oracle() {
    let mut state = 0x1234_5678_9ABC_DEF0_u64;
    let mut next_u64 = || {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    };
    let ops = [
        BinaryOp::Add,
        BinaryOp::Subtract,
        BinaryOp::Multiply,
        BinaryOp::Divide,
    ];
    for i in 0..128_usize {
        let raw_a = next_u64();
        let raw_b = next_u64();
        let op = ops[i % 4];

        let a_i = if i % 8 == 0 {
            i64::MAX - i64::try_from(raw_a % 5).unwrap()
        } else if i % 8 == 1 {
            i64::MIN + i64::try_from(raw_a % 5).unwrap()
        } else {
            i64::from_le_bytes(raw_a.to_le_bytes())
        };
        let b_i = if i % 8 == 2 {
            -1
        } else if i % 8 == 3 {
            0
        } else {
            i64::from_le_bytes(raw_b.to_le_bytes())
        };
        let exp_i = match op {
            BinaryOp::Add => a_i.checked_add(b_i),
            BinaryOp::Subtract => a_i.checked_sub(b_i),
            BinaryOp::Multiply => a_i.checked_mul(b_i),
            BinaryOp::Divide => a_i.checked_div(b_i),
            _ => unreachable!(),
        };
        let (prog_i, entry_i) =
            mir_binary_program(MirType::I64, op, Constant::I64(a_i), Constant::I64(b_i));
        match exp_i {
            Some(v) => assert_mir_backends_agree(&prog_i, entry_i, RuntimeValue::I64(v)),
            None => assert_mir_backends_trap(&prog_i, entry_i, "SplitMix64 I64"),
        }

        let a_u = if i % 8 == 0 {
            u64::MAX - (raw_a % 5)
        } else {
            raw_a
        };
        let b_u = if i % 8 == 3 { 0 } else { raw_b };
        let exp_u = match op {
            BinaryOp::Add => a_u.checked_add(b_u),
            BinaryOp::Subtract => a_u.checked_sub(b_u),
            BinaryOp::Multiply => a_u.checked_mul(b_u),
            BinaryOp::Divide => a_u.checked_div(b_u),
            _ => unreachable!(),
        };
        let (prog_u, entry_u) =
            mir_binary_program(MirType::U64, op, Constant::U64(a_u), Constant::U64(b_u));
        match exp_u {
            Some(v) => assert_mir_backends_agree(&prog_u, entry_u, RuntimeValue::U64(v)),
            None => assert_mir_backends_trap(&prog_u, entry_u, "SplitMix64 U64"),
        }
    }
}
