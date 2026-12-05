//! Package compiler input and linking contracts.

use syllog_compiler::{PackageSource, compile_package, compile_package_executable};

#[test]
fn package_compiler_rejects_empty_and_duplicate_source_sets() {
    let empty = compile_package(Vec::new());
    assert!(!empty.success());
    assert_eq!(empty.diagnostics[0].code, "SYL9001");

    let source = PackageSource {
        file: "src/main.syl".into(),
        source: "module app;\nfn main() -> I64 { 0 }\n".into(),
    };
    let duplicate = compile_package(vec![source.clone(), source]);
    assert!(!duplicate.success());
    assert_eq!(duplicate.diagnostics[0].code, "SYL9002");
    assert!(duplicate.hir.is_none());
}

#[test]
fn executable_package_compilation_applies_the_closed_profile() {
    let compilation = compile_package_executable(vec![PackageSource {
        file: "src/main.syl".into(),
        source: "module app; async fn main() -> U64 { 1 }".into(),
    }]);

    assert!(!compilation.success());
    assert!(compilation.diagnostics.iter().any(|diagnostic| {
        diagnostic.phase == syllog_compiler::CompilationPhase::ExecutableCheck
            && diagnostic.code == "SYL3003"
    }));
}
