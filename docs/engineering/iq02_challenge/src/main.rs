use syllog_codegen_wasm::{CodegenError, WasmOptions, emit};
use syllog_compiler::compile_executable;
use syllog_interpreter::{InterpreterLimits, RuntimeError, RuntimeValue, execute};
use syllog_ir::{
    BasicBlock, BinaryOp, BlockId, Constant, DefId, LocalId, MirFunction, MirProgram, MirType,
    Operand, Place, Rvalue, Statement, Terminator, VerificationError, verify,
};
use syllog_runtime::{Sandbox, SandboxPolicy};

fn main() {
    let policy = SandboxPolicy::new(1_000_000, 64 * 1024).unwrap();
    let sandbox = Sandbox::new().unwrap();
    let entry = DefId { module: 0, index: 0 };
    let agg_ty = DefId { module: 0, index: 99 };

    // --- Original AGG-01..AGG-10 ---
    let make_agg_eq = |d1: u64, f1: Vec<Operand>, d2: u64, f2: Vec<Operand>| MirProgram {
        entry: Some(entry),
        functions: vec![MirFunction {
            id: entry,
            parameter_count: 0,
            return_type: MirType::Bool,
            locals: vec![MirType::Bool, MirType::Aggregate(agg_ty), MirType::Aggregate(agg_ty)],
            blocks: vec![BasicBlock {
                statements: vec![
                    Statement::Assign {
                        destination: Place::Local(LocalId(1)),
                        value: Rvalue::Aggregate { ty: agg_ty, discriminant: d1, fields: f1 },
                    },
                    Statement::Assign {
                        destination: Place::Local(LocalId(2)),
                        value: Rvalue::Aggregate { ty: agg_ty, discriminant: d2, fields: f2 },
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

    // AGG-01: Same discriminant, different payloads -> interp false, wasm rejected
    let agg01 = make_agg_eq(0, vec![Operand::Constant(Constant::I64(1))], 0, vec![Operand::Constant(Constant::I64(2))]);
    assert_eq!(execute(&agg01, entry, InterpreterLimits::default()).unwrap().value, RuntimeValue::Bool(false));
    assert!(matches!(emit(&agg01, &WasmOptions::default()), Err(CodegenError::UnsupportedOperation(_))));

    // AGG-02: Same discriminant, identical payloads -> interp true, wasm rejected
    let agg02 = make_agg_eq(0, vec![Operand::Constant(Constant::I64(7))], 0, vec![Operand::Constant(Constant::I64(7))]);
    assert_eq!(execute(&agg02, entry, InterpreterLimits::default()).unwrap().value, RuntimeValue::Bool(true));
    assert!(matches!(emit(&agg02, &WasmOptions::default()), Err(CodegenError::UnsupportedOperation(_))));

    // AGG-03: Different discriminants with payloads -> interp false, wasm rejected
    let agg03 = make_agg_eq(0, vec![Operand::Constant(Constant::I64(7))], 1, vec![Operand::Constant(Constant::I64(7))]);
    assert_eq!(execute(&agg03, entry, InterpreterLimits::default()).unwrap().value, RuntimeValue::Bool(false));
    assert!(matches!(emit(&agg03, &WasmOptions::default()), Err(CodegenError::UnsupportedOperation(_))));

    // AGG-04: Payload-free identical discriminants -> true in both
    let agg04 = make_agg_eq(2, vec![], 2, vec![]);
    assert_eq!(execute(&agg04, entry, InterpreterLimits::default()).unwrap().value, RuntimeValue::Bool(true));
    let art04 = emit(&agg04, &WasmOptions::default()).unwrap();
    assert_eq!(sandbox.execute_i64(&art04.bytes, "main", &policy).unwrap(), 1);

    // AGG-05: Payload-free different discriminants -> false in both
    let agg05 = make_agg_eq(1, vec![], 2, vec![]);
    assert_eq!(execute(&agg05, entry, InterpreterLimits::default()).unwrap().value, RuntimeValue::Bool(false));
    let art05 = emit(&agg05, &WasmOptions::default()).unwrap();
    assert_eq!(sandbox.execute_i64(&art05.bytes, "main", &policy).unwrap(), 0);

    // AGG-07: Payload-bearing aggregates passed through Call & Return cannot bypass Wasm admission
    let helper = DefId { module: 0, index: 1 };
    let agg07 = MirProgram {
        entry: Some(entry),
        functions: vec![
            MirFunction {
                id: entry,
                parameter_count: 0,
                return_type: MirType::U64,
                locals: vec![MirType::U64, MirType::Aggregate(agg_ty), MirType::Aggregate(agg_ty)],
                blocks: vec![
                    BasicBlock {
                        statements: vec![Statement::Assign {
                            destination: Place::Local(LocalId(1)),
                            value: Rvalue::Aggregate { ty: agg_ty, discriminant: 1, fields: vec![Operand::Constant(Constant::I64(9))] },
                        }],
                        terminator: Some(Terminator::Call {
                            function: helper,
                            args: vec![Operand::Move(LocalId(1))],
                            destination: Place::Local(LocalId(2)),
                            next: BlockId(1),
                        }),
                    },
                    BasicBlock {
                        statements: vec![Statement::Assign {
                            destination: Place::Local(LocalId(0)),
                            value: Rvalue::Discriminant(Operand::Move(LocalId(2))),
                        }],
                        terminator: Some(Terminator::Return),
                    },
                ],
            },
            MirFunction {
                id: helper,
                parameter_count: 1,
                return_type: MirType::Aggregate(agg_ty),
                locals: vec![MirType::Aggregate(agg_ty), MirType::Aggregate(agg_ty)],
                blocks: vec![BasicBlock {
                    statements: vec![Statement::Assign {
                        destination: Place::Local(LocalId(0)),
                        value: Rvalue::Use(Operand::Move(LocalId(1))),
                    }],
                    terminator: Some(Terminator::Return),
                }],
            },
        ],
    };
    assert_eq!(execute(&agg07, entry, InterpreterLimits::default()).unwrap().value, RuntimeValue::U64(1));
    assert!(matches!(emit(&agg07, &WasmOptions::default()), Err(CodegenError::UnsupportedOperation(_))));

    // AGG-08: Source-level payload enum & struct rejected with SYL3003
    let bad_struct = compile_executable("s.syl", "state Pt { x: I64, y: I64 }\nfn f(p: Pt) -> I64 { p.x }\nfn main() -> I64 { 0 }");
    assert!(bad_struct.diagnostics.iter().any(|d| d.diagnostic.code == "SYL3003"));

    // --- Original DISC-01..DISC-13 precise error assertions ---
    let disc_const = |c: Constant| MirProgram {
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
    for c in [Constant::I64(1), Constant::U64(1), Constant::Unit, Constant::String("a".into())] {
        let p = disc_const(c);
        let errs = verify(&p).unwrap_err();
        assert!(errs.iter().any(|e| matches!(e, VerificationError::TypeMismatch { .. })), "expected TypeMismatch, got {errs:?}");
        assert!(matches!(execute(&p, entry, InterpreterLimits::default()), Err(RuntimeError::InvalidMir(_))));
        assert!(matches!(emit(&p, &WasmOptions::default()), Err(CodegenError::InvalidMir(_))));
    }

    // AGG-06: Nested aggregate payloads explicitly rejected by Wasm
    let agg06 = MirProgram {
        entry: Some(entry),
        functions: vec![MirFunction {
            id: entry,
            parameter_count: 0,
            return_type: MirType::Aggregate(agg_ty),
            locals: vec![MirType::Aggregate(agg_ty), MirType::Aggregate(agg_ty)],
            blocks: vec![BasicBlock {
                statements: vec![
                    Statement::Assign {
                        destination: Place::Local(LocalId(1)),
                        value: Rvalue::Aggregate { ty: agg_ty, discriminant: 1, fields: Vec::new() },
                    },
                    Statement::Assign {
                        destination: Place::Local(LocalId(0)),
                        value: Rvalue::Aggregate { ty: agg_ty, discriminant: 0, fields: vec![Operand::Move(LocalId(1))] },
                    },
                ],
                terminator: Some(Terminator::Return),
            }],
        }],
    };
    assert!(matches!(emit(&agg06, &WasmOptions::default()), Err(CodegenError::UnsupportedOperation(_))));

    // DISC-09a: Undefined local in Discriminant -> UseBeforeDefinition
    let disc09_undef = MirProgram {
        entry: Some(entry),
        functions: vec![MirFunction {
            id: entry,
            parameter_count: 0,
            return_type: MirType::U64,
            locals: vec![MirType::U64, MirType::Bool],
            blocks: vec![BasicBlock {
                statements: vec![Statement::Assign {
                    destination: Place::Local(LocalId(0)),
                    value: Rvalue::Discriminant(Operand::Copy(LocalId(1))),
                }],
                terminator: Some(Terminator::Return),
            }],
        }],
    };
    let errs09a = verify(&disc09_undef).unwrap_err();
    assert!(errs09a.iter().any(|e| matches!(e, VerificationError::UseBeforeDefinition { local: LocalId(1), .. })));

    // DISC-09b: Moved affine local in Discriminant -> UseAfterMove
    let disc09_moved = MirProgram {
        entry: Some(entry),
        functions: vec![MirFunction {
            id: entry,
            parameter_count: 0,
            return_type: MirType::U64,
            locals: vec![MirType::U64, MirType::Aggregate(agg_ty), MirType::U64],
            blocks: vec![BasicBlock {
                statements: vec![
                    Statement::Assign {
                        destination: Place::Local(LocalId(1)),
                        value: Rvalue::Aggregate { ty: agg_ty, discriminant: 1, fields: Vec::new() },
                    },
                    Statement::Assign {
                        destination: Place::Local(LocalId(2)),
                        value: Rvalue::Discriminant(Operand::Move(LocalId(1))),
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
    let errs09b = verify(&disc09_moved).unwrap_err();
    assert!(errs09b.iter().any(|e| matches!(e, VerificationError::UseAfterMove { local: LocalId(1), .. })));

    // DISC-09c: Corrupted out-of-bounds local in Discriminant -> InvalidLocal
    let disc09_oob = MirProgram {
        entry: Some(entry),
        functions: vec![MirFunction {
            id: entry,
            parameter_count: 0,
            return_type: MirType::U64,
            locals: vec![MirType::U64],
            blocks: vec![BasicBlock {
                statements: vec![Statement::Assign {
                    destination: Place::Local(LocalId(0)),
                    value: Rvalue::Discriminant(Operand::Copy(LocalId(99))),
                }],
                terminator: Some(Terminator::Return),
            }],
        }],
    };
    let errs09c = verify(&disc09_oob).unwrap_err();
    assert!(errs09c.iter().any(|e| matches!(e, VerificationError::InvalidLocal { local: LocalId(99), .. })));

    // DISC-10: Incorrect result type (I64 destination for Discriminant) -> TypeMismatch
    let disc10 = MirProgram {
        entry: Some(entry),
        functions: vec![MirFunction {
            id: entry,
            parameter_count: 0,
            return_type: MirType::I64,
            locals: vec![MirType::I64],
            blocks: vec![BasicBlock {
                statements: vec![Statement::Assign {
                    destination: Place::Local(LocalId(0)),
                    value: Rvalue::Discriminant(Operand::Constant(Constant::Bool(true))),
                }],
                terminator: Some(Terminator::Return),
            }],
        }],
    };
    let errs10 = verify(&disc10).unwrap_err();
    assert!(errs10.iter().any(|e| matches!(e, VerificationError::TypeMismatch { .. })));

    // --- Section 07: Public MIR Trust Boundary (scalar-copy reference behavior) ---
    let ref_prog = MirProgram {
        entry: Some(entry),
        functions: vec![MirFunction {
            id: entry,
            parameter_count: 0,
            return_type: MirType::Reference { mutable: false, inner: Box::new(MirType::I64) },
            locals: vec![
                MirType::Reference { mutable: false, inner: Box::new(MirType::I64) },
                MirType::I64,
            ],
            blocks: vec![BasicBlock {
                statements: vec![
                    Statement::Assign { destination: Place::Local(LocalId(1)), value: Rvalue::Use(Operand::Constant(Constant::I64(42))) },
                    Statement::Assign { destination: Place::Local(LocalId(0)), value: Rvalue::Borrow { mutable: false, place: Place::Local(LocalId(1)) } },
                ],
                terminator: Some(Terminator::Return),
            }],
        }],
    };
    let ref_interp = execute(&ref_prog, entry, InterpreterLimits::default()).unwrap().value;
    let ref_wasm = sandbox.execute_i64(&emit(&ref_prog, &WasmOptions::default()).unwrap().bytes, "main", &policy).unwrap();
    println!("IQ02_CHALLENGE_ALL_PASS ref_interp={ref_interp:?} ref_wasm={ref_wasm}");
}
