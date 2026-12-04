//! Explicit RT-01 through RT-07 qualification for the Wasmtime sandbox.

use std::borrow::Cow;
use std::collections::BTreeSet;

use syllog_codegen_wasm::{WasmOptions, emit_with_capabilities};
use syllog_ir::{
    BasicBlock, CapabilityManifest, Constant, DefId, Effect, LocalId, MirFunction, MirProgram,
    MirType, Operand, Place, Rvalue, Statement, Terminator,
};
use syllog_runtime::{Sandbox, SandboxError, SandboxPolicy};

fn wasm(source: &str) -> Vec<u8> {
    wat::parse_str(source).expect("test module must be valid WAT")
}

fn policy() -> SandboxPolicy {
    SandboxPolicy::new(10_000, 64 * 1024).expect("policy should be valid")
}

#[test]
fn rt_01_valid_program_execution_succeeds() {
    let sandbox = Sandbox::new().expect("engine should initialize");
    let module = wasm(r#"(module (func (export "answer") (result i32) i32.const 42))"#);

    assert_eq!(
        sandbox
            .execute_i32(&module, "answer", &policy())
            .expect("valid module should execute"),
        42
    );
}

#[test]
fn rt_02_invalid_module_is_rejected() {
    let sandbox = Sandbox::new().expect("engine should initialize");

    assert!(sandbox.compile(b"not a wasm module").is_err());
    assert!(
        sandbox
            .execute_i32(b"not a wasm module", "main", &policy())
            .is_err()
    );
}

#[test]
fn rt_03_fuel_exhaustion_is_a_typed_stop() {
    let sandbox = Sandbox::new().expect("engine should initialize");
    let module = wasm(
        r#"(module
            (func (export "spin") (result i32)
                (loop $forever br $forever)
                i32.const 0))"#,
    );
    let bounded = SandboxPolicy::new(1_000, 64 * 1024).unwrap();

    assert!(matches!(
        sandbox.execute_i32(&module, "spin", &bounded),
        Err(SandboxError::FuelExhausted)
    ));
}

#[test]
fn rt_04_memory_limits_are_enforced_at_instantiation_and_growth() {
    let sandbox = Sandbox::new().expect("engine should initialize");
    let oversized = wasm(
        r#"(module
            (memory 2)
            (func (export "answer") (result i32) i32.const 42))"#,
    );
    assert!(matches!(
        sandbox.execute_i32(&oversized, "answer", &policy()),
        Err(SandboxError::MemoryLimitExceeded)
    ));

    let growing = wasm(
        r#"(module
            (memory 1)
            (func (export "grow") (result i32)
                i32.const 1
                memory.grow))"#,
    );
    assert!(matches!(
        sandbox.execute_i32(&growing, "grow", &policy()),
        Err(SandboxError::MemoryLimitExceeded)
    ));
}

#[test]
fn rt_05_unauthorized_host_import_is_rejected() {
    let sandbox = Sandbox::new().expect("engine should initialize");
    let module = wasm(
        r#"(module
            (import "syllog" "log_i32" (func $log (param i32)))
            (func (export "answer") (result i32)
                i32.const 7
                call $log
                i32.const 42))"#,
    );

    assert!(matches!(
        sandbox.execute_i32(&module, "answer", &policy()),
        Err(SandboxError::CapabilityDenied { module, name })
            if module == "syllog" && name == "log_i32"
    ));
}

fn capability_artifact(effect: Effect) -> Vec<u8> {
    let id = DefId {
        module: 0,
        index: 0,
    };
    let program = MirProgram {
        entry: Some(id),
        functions: vec![MirFunction {
            id,
            parameter_count: 0,
            return_type: MirType::U64,
            locals: vec![MirType::U64],
            blocks: vec![BasicBlock {
                statements: vec![Statement::Assign {
                    destination: Place::Local(LocalId(0)),
                    value: Rvalue::Use(Operand::Constant(Constant::U64(42))),
                }],
                terminator: Some(Terminator::Return),
            }],
        }],
    };
    emit_with_capabilities(
        &program,
        &[],
        &CapabilityManifest {
            format_version: 1,
            required: BTreeSet::from([effect]),
        },
        &WasmOptions::default(),
    )
    .unwrap()
    .bytes
}

#[test]
fn rt_06_capability_manifest_is_enforced() {
    let sandbox = Sandbox::new().unwrap();
    let module = capability_artifact(Effect::Network);

    assert!(matches!(
        sandbox.execute_i64(&module, "main", &policy()),
        Err(SandboxError::EffectDenied { effect: "network" })
    ));

    let granted = policy().allow_effect(Effect::Network);
    assert_eq!(sandbox.execute_i64(&module, "main", &granted).unwrap(), 42);
}

#[test]
fn rt_07_runtime_traps_propagate_without_being_masked() {
    let sandbox = Sandbox::new().expect("engine should initialize");
    let module = wasm(
        r#"(module
            (func (export "boom") (result i32)
                unreachable))"#,
    );

    assert!(matches!(
        sandbox.execute_i32(&module, "boom", &policy()),
        Err(SandboxError::Execution { export, .. }) if export == "boom"
    ));
}

#[test]
fn rt_06b_malformed_capability_manifest_fails_closed() {
    let sandbox = Sandbox::new().unwrap();
    let mut malformed = wasm_encoder::Module::new();
    malformed.section(&wasm_encoder::CustomSection {
        name: Cow::Borrowed("syllog.capabilities"),
        data: Cow::Borrowed(b"not-json"),
    });

    assert!(matches!(
        sandbox.execute_i64(&malformed.finish(), "main", &policy()),
        Err(SandboxError::InvalidCapabilityManifest { .. })
    ));
}
