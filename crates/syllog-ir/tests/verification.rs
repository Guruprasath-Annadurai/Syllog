//! MIR verifier rejection contracts.

use syllog_ir::{
    BasicBlock, BinaryOp, BlockId, Constant, DefId, LocalId, MirFunction, MirProgram, MirType,
    Operand, Place, Rvalue, Statement, Terminator, VerificationError, verify,
};

fn function(blocks: Vec<BasicBlock>, locals: Vec<MirType>, result: MirType) -> MirProgram {
    MirProgram {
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
            return_type: result,
            locals,
            blocks,
        }],
    }
}

#[test]
fn rejects_a_missing_terminator() {
    let program = function(
        vec![BasicBlock {
            statements: Vec::new(),
            terminator: None,
        }],
        vec![MirType::Unit],
        MirType::Unit,
    );

    let errors = verify(&program).expect_err("unterminated block must be rejected");
    assert!(matches!(
        errors.as_slice(),
        [VerificationError::MissingTerminator { .. }]
    ));
}

#[test]
fn rejects_an_invalid_control_flow_target() {
    let program = function(
        vec![BasicBlock {
            statements: Vec::new(),
            terminator: Some(Terminator::Goto(BlockId(9))),
        }],
        vec![MirType::Unit],
        MirType::Unit,
    );

    let errors = verify(&program).expect_err("invalid target must be rejected");
    assert!(errors.iter().any(|error| matches!(
        error,
        VerificationError::InvalidBlockTarget {
            target: BlockId(9),
            ..
        }
    )));
}

#[test]
fn rejects_use_before_definition() {
    let program = function(
        vec![BasicBlock {
            statements: vec![Statement::Assign {
                destination: Place::Local(LocalId(0)),
                value: Rvalue::Use(Operand::Copy(LocalId(1))),
            }],
            terminator: Some(Terminator::Return),
        }],
        vec![MirType::U64, MirType::U64],
        MirType::U64,
    );

    let errors = verify(&program).expect_err("undefined local use must be rejected");
    assert!(errors.iter().any(|error| matches!(
        error,
        VerificationError::UseBeforeDefinition {
            local: LocalId(1),
            ..
        }
    )));
}

#[test]
fn rejects_return_destination_type_corruption() {
    let program = function(
        vec![BasicBlock {
            statements: vec![Statement::Assign {
                destination: Place::Local(LocalId(0)),
                value: Rvalue::Use(Operand::Constant(syllog_ir::Constant::U64(42))),
            }],
            terminator: Some(Terminator::Return),
        }],
        vec![MirType::U64],
        MirType::I64,
    );

    let errors = verify(&program).expect_err("corrupt return local type must be rejected");
    assert!(errors.iter().any(|error| matches!(
        error,
        VerificationError::TypeMismatch {
            expected: MirType::I64,
            actual: MirType::U64,
            ..
        }
    )));
}

#[test]
fn rejects_use_after_affine_move() {
    let program = function(
        vec![BasicBlock {
            statements: vec![
                Statement::Assign {
                    destination: Place::Local(LocalId(1)),
                    value: Rvalue::Use(Operand::Constant(syllog_ir::Constant::String("x".into()))),
                },
                Statement::Assign {
                    destination: Place::Local(LocalId(2)),
                    value: Rvalue::Use(Operand::Move(LocalId(1))),
                },
                Statement::Assign {
                    destination: Place::Local(LocalId(3)),
                    value: Rvalue::Use(Operand::Move(LocalId(1))),
                },
            ],
            terminator: Some(Terminator::Return),
        }],
        vec![
            MirType::Unit,
            MirType::String,
            MirType::String,
            MirType::String,
        ],
        MirType::Unit,
    );

    let errors = verify(&program).expect_err("a moved local cannot be consumed twice");
    assert!(errors.iter().any(|error| matches!(
        error,
        VerificationError::UseAfterMove {
            local: LocalId(1),
            ..
        }
    )));
}

#[test]
fn rejects_copy_and_double_drop_of_affine_values() {
    let program = function(
        vec![BasicBlock {
            statements: vec![
                Statement::Assign {
                    destination: Place::Local(LocalId(1)),
                    value: Rvalue::Use(Operand::Constant(syllog_ir::Constant::String("x".into()))),
                },
                Statement::Assign {
                    destination: Place::Local(LocalId(2)),
                    value: Rvalue::Use(Operand::Copy(LocalId(1))),
                },
                Statement::Drop(Place::Local(LocalId(1))),
                Statement::Drop(Place::Local(LocalId(1))),
            ],
            terminator: Some(Terminator::Return),
        }],
        vec![MirType::Unit, MirType::String, MirType::String],
        MirType::Unit,
    );

    let errors = verify(&program).expect_err("affine copy and repeated drop must be rejected");
    assert!(errors.iter().any(|error| matches!(
        error,
        VerificationError::InvalidCopy {
            local: LocalId(1),
            ..
        }
    )));
    assert!(errors.iter().any(|error| matches!(
        error,
        VerificationError::DoubleDrop {
            local: LocalId(1),
            ..
        }
    )));
}

#[test]
fn loop_backedges_cannot_resurrect_moved_parameters() {
    let id = DefId {
        module: 0,
        index: 0,
    };
    let program = MirProgram {
        entry: Some(id),
        functions: vec![MirFunction {
            id,
            parameter_count: 1,
            return_type: MirType::Unit,
            locals: vec![MirType::Unit, MirType::String, MirType::String],
            blocks: vec![BasicBlock {
                statements: vec![Statement::Assign {
                    destination: Place::Local(LocalId(2)),
                    value: Rvalue::Use(Operand::Move(LocalId(1))),
                }],
                terminator: Some(Terminator::Goto(BlockId(0))),
            }],
        }],
    };

    let errors = verify(&program).expect_err("a loop cannot move its parameter repeatedly");
    assert!(errors.iter().any(|error| matches!(
        error,
        VerificationError::UseAfterMove {
            local: LocalId(1),
            ..
        }
    )));
}

#[test]
fn rejects_overwriting_a_live_affine_local_without_drop() {
    let program = function(
        vec![BasicBlock {
            statements: vec![
                Statement::Assign {
                    destination: Place::Local(LocalId(1)),
                    value: Rvalue::Use(Operand::Constant(Constant::String("first".into()))),
                },
                Statement::Assign {
                    destination: Place::Local(LocalId(1)),
                    value: Rvalue::Use(Operand::Constant(Constant::String("second".into()))),
                },
            ],
            terminator: Some(Terminator::Return),
        }],
        vec![MirType::Unit, MirType::String],
        MirType::Unit,
    );

    let errors = verify(&program).expect_err("overwriting owned storage would leak its value");
    assert!(errors.iter().any(|error| matches!(
        error,
        VerificationError::OverwriteWithoutDrop {
            local: LocalId(1),
            ..
        }
    )));
}

fn binary_program(
    ret_ty: MirType,
    local_ty: MirType,
    op: BinaryOp,
    left: Constant,
    right: Constant,
) -> MirProgram {
    function(
        vec![BasicBlock {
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
        vec![local_ty],
        ret_ty,
    )
}

#[test]
fn rejects_invalid_binary_operator_operand_and_result_combinations() {
    assert!(
        verify(&binary_program(
            MirType::Bool,
            MirType::Bool,
            BinaryOp::Add,
            Constant::Bool(true),
            Constant::Bool(false),
        ))
        .is_err()
    );

    assert!(
        verify(&binary_program(
            MirType::Unit,
            MirType::Unit,
            BinaryOp::Subtract,
            Constant::Unit,
            Constant::Unit,
        ))
        .is_err()
    );

    let enum_def = DefId {
        module: 0,
        index: 7,
    };
    let enum_ty = MirType::Aggregate(enum_def);
    let enum_mul = function(
        vec![BasicBlock {
            statements: vec![
                Statement::Assign {
                    destination: Place::Local(LocalId(1)),
                    value: Rvalue::Aggregate {
                        ty: enum_def,
                        discriminant: 0,
                        fields: Vec::new(),
                    },
                },
                Statement::Assign {
                    destination: Place::Local(LocalId(0)),
                    value: Rvalue::Binary {
                        operator: BinaryOp::Multiply,
                        left: Operand::Copy(LocalId(1)),
                        right: Operand::Copy(LocalId(1)),
                    },
                },
            ],
            terminator: Some(Terminator::Return),
        }],
        vec![enum_ty.clone(), enum_ty],
        MirType::Aggregate(enum_def),
    );
    assert!(verify(&enum_mul).is_err(), "enum * enum must be rejected");

    assert!(
        verify(&binary_program(
            MirType::Bool,
            MirType::Bool,
            BinaryOp::Less,
            Constant::Bool(false),
            Constant::Bool(true),
        ))
        .is_err()
    );

    assert!(
        verify(&binary_program(
            MirType::I64,
            MirType::I64,
            BinaryOp::Add,
            Constant::I64(1),
            Constant::U64(2),
        ))
        .is_err()
    );

    assert!(
        verify(&binary_program(
            MirType::Bool,
            MirType::Bool,
            BinaryOp::And,
            Constant::I64(1),
            Constant::I64(1),
        ))
        .is_err()
    );
}

#[test]
fn rejects_invalid_binary_result_and_corrupted_locals() {
    assert!(
        verify(&binary_program(
            MirType::Bool,
            MirType::Bool,
            BinaryOp::Add,
            Constant::I64(1),
            Constant::I64(2),
        ))
        .is_err()
    );

    let corrupted_local = function(
        vec![BasicBlock {
            statements: vec![Statement::Assign {
                destination: Place::Local(LocalId(0)),
                value: Rvalue::Use(Operand::Constant(Constant::U64(1))),
            }],
            terminator: Some(Terminator::Return),
        }],
        vec![MirType::U64],
        MirType::I64,
    );
    assert!(verify(&corrupted_local).is_err());
}

#[test]
fn rejects_invalid_discriminant_operands_disc_01_to_07() {
    let disc_prog = |operand: Operand, dest_ty: MirType| {
        function(
            vec![BasicBlock {
                statements: vec![Statement::Assign {
                    destination: Place::Local(LocalId(0)),
                    value: Rvalue::Discriminant(operand),
                }],
                terminator: Some(Terminator::Return),
            }],
            vec![dest_ty.clone()],
            dest_ty,
        )
    };

    // DISC-01..DISC-04: I64, U64, Unit, String operands rejected
    assert!(
        verify(&disc_prog(
            Operand::Constant(Constant::I64(42)),
            MirType::U64
        ))
        .is_err()
    );
    assert!(
        verify(&disc_prog(
            Operand::Constant(Constant::U64(42)),
            MirType::U64
        ))
        .is_err()
    );
    assert!(verify(&disc_prog(Operand::Constant(Constant::Unit), MirType::U64)).is_err());
    assert!(
        verify(&disc_prog(
            Operand::Constant(Constant::String("x".into())),
            MirType::U64
        ))
        .is_err()
    );

    // DISC-05: Reference operand rejected
    let ref_disc = function(
        vec![BasicBlock {
            statements: vec![
                Statement::Assign {
                    destination: Place::Local(LocalId(1)),
                    value: Rvalue::Use(Operand::Constant(Constant::I64(7))),
                },
                Statement::Assign {
                    destination: Place::Local(LocalId(2)),
                    value: Rvalue::Borrow {
                        mutable: false,
                        place: Place::Local(LocalId(1)),
                    },
                },
                Statement::Assign {
                    destination: Place::Local(LocalId(0)),
                    value: Rvalue::Discriminant(Operand::Copy(LocalId(2))),
                },
            ],
            terminator: Some(Terminator::Return),
        }],
        vec![
            MirType::U64,
            MirType::I64,
            MirType::Reference {
                mutable: false,
                inner: Box::new(MirType::I64),
            },
        ],
        MirType::U64,
    );
    assert!(verify(&ref_disc).is_err());

    // DISC-06..DISC-07: Valid operand assigned to wrong destination type (I64 / Bool instead of U64)
    let agg_def = DefId {
        module: 0,
        index: 5,
    };
    let agg_bad_dest = function(
        vec![BasicBlock {
            statements: vec![
                Statement::Assign {
                    destination: Place::Local(LocalId(1)),
                    value: Rvalue::Aggregate {
                        ty: agg_def,
                        discriminant: 1,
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
        vec![MirType::I64, MirType::Aggregate(agg_def)],
        MirType::I64,
    );
    assert!(verify(&agg_bad_dest).is_err());
    assert!(
        verify(&disc_prog(
            Operand::Constant(Constant::Bool(true)),
            MirType::Bool
        ))
        .is_err()
    );
}
