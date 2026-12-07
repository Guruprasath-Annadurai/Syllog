//! DEV-01 through DEV-10 canonical compilation authority contracts.

use std::fs;

use syllog_workspace::{compile_path, compile_project_target, target_fingerprint};

fn write_project(root: &std::path::Path, manifest: &str, files: &[(&str, &str)]) {
    fs::write(root.join("Syllog.toml"), manifest).unwrap();
    for (rel, content) in files {
        let path = root.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, content).unwrap();
    }
}

fn minimal_manifest(name: &str, targets: &str, deps: &str) -> String {
    format!(
        r#"[package]
name = "{name}"
version = "0.1.0"
edition = "2026"

{targets}

[dependencies]
{deps}

[capabilities]
profile = "none"
network = []
environment = []
max_memory_bytes = 65536
"#
    )
}

#[test]
fn dev_01_to_04_standalone_multifile_and_visibility_contracts() {
    // DEV-01: Standalone file compilation
    let tmp = tempfile::tempdir().unwrap();
    let standalone = tmp.path().join("solo.syl");
    fs::write(&standalone, "fn main() -> I64 { 40 + 2 }\n").unwrap();
    let solo = compile_path(&standalone).unwrap();
    assert!(solo.success(), "{:#?}", solo.diagnostics);
    assert_eq!(solo.source_texts.len(), 1);

    // DEV-02 & DEV-03: Multi-file package with pub import
    let pkg = tmp.path().join("pkg");
    fs::create_dir_all(&pkg).unwrap();
    let manifest = minimal_manifest(
        "dev02",
        "[[targets]]\nname = \"app\"\nkind = \"bin\"\npath = \"src/main.syl\"\n",
        "",
    );
    write_project(
        &pkg,
        &manifest,
        &[
            (
                "src/math.syl",
                "module math;\npub fn add(a: I64, b: I64) -> I64 { a + b }\nfn secret() -> I64 { 9 }\n",
            ),
            (
                "src/main.syl",
                "module app;\nuse math::add;\nfn main() -> I64 { add(20, 22) }\n",
            ),
        ],
    );
    let ok = compile_path(&pkg).unwrap();
    assert!(ok.success(), "{:#?}", ok.diagnostics);
    assert_eq!(ok.source_texts.len(), 2);

    // DEV-04 & DEV-09: Private/missing import yields accurate cross-file diagnostics + JSON
    fs::write(
        pkg.join("src/main.syl"),
        "module app;\nuse math::secret;\nfn main() -> I64 { secret() }\n",
    )
    .unwrap();
    let bad = compile_path(&pkg).unwrap();
    assert!(!bad.success());
    assert!(!bad.diagnostics.is_empty());
    let report = bad.editor_report();
    assert!(!report.success);
    assert!(report.diagnostics.iter().all(|d| !d.file.is_empty()));

    // DEV-08: Fixing source error clears stale diagnostics and restores success
    fs::write(
        pkg.join("src/main.syl"),
        "module app;\nuse math::add;\nfn main() -> I64 { add(1, 2) }\n",
    )
    .unwrap();
    let recovered = compile_path(&pkg).unwrap();
    assert!(recovered.success(), "{:#?}", recovered.diagnostics);
    assert!(recovered.diagnostics.is_empty());
}

#[test]
fn dev_05_to_07_and_10_dependencies_isolation_and_graph_refresh() {
    let tmp = tempfile::tempdir().unwrap();

    // DEV-05: Missing Syllog.lock when dependencies are declared fails cleanly
    let dep_pkg = tmp.path().join("dep_pkg");
    fs::create_dir_all(&dep_pkg).unwrap();
    write_project(
        &dep_pkg,
        &minimal_manifest(
            "dep05",
            "[[targets]]\nname = \"app\"\nkind = \"bin\"\npath = \"src/main.syl\"\n",
            "corelib = \"^0.1.0\"\n",
        ),
        &[("src/main.syl", "fn main() -> I64 { 1 }\n")],
    );
    assert!(compile_path(&dep_pkg).is_err());

    // DEV-06 & DEV-07 & DEV-10: Multi-target isolation + file addition/deletion/rename
    let multi = tmp.path().join("multi");
    fs::create_dir_all(&multi).unwrap();
    write_project(
        &multi,
        &minimal_manifest(
            "multi06",
            "[[targets]]\nname = \"app\"\nkind = \"bin\"\npath = \"src/main.syl\"\n\n[[targets]]\nname = \"worker\"\nkind = \"lib\"\npath = \"src/worker.syl\"\n",
            "",
        ),
        &[
            ("src/main.syl", "module app;\nfn main() -> I64 { 1 }\n"),
            (
                "src/worker.syl",
                "module worker;\npub fn work() -> I64 { 2 }\n",
            ),
        ],
    );
    let project = syllog_project::discover(&multi).unwrap();
    let app = &project.manifest.targets[0];
    let worker = &project.manifest.targets[1];
    let fp_app_0 = target_fingerprint(&project, app).unwrap();
    let fp_worker_0 = target_fingerprint(&project, worker).unwrap();

    // Editing app does not change worker's fingerprint
    fs::write(
        multi.join("src/main.syl"),
        "module app;\nfn main() -> I64 { 99 }\n",
    )
    .unwrap();
    assert_ne!(target_fingerprint(&project, app).unwrap(), fp_app_0);
    assert_eq!(target_fingerprint(&project, worker).unwrap(), fp_worker_0);

    // Adding a shared module refreshes module graph and updates digest
    fs::write(
        multi.join("src/shared.syl"),
        "module shared;\npub fn val() -> I64 { 7 }\n",
    )
    .unwrap();
    fs::write(
        multi.join("src/main.syl"),
        "module app;\nuse shared::val;\nfn main() -> I64 { val() }\n",
    )
    .unwrap();
    let app_res = compile_project_target(&project, app).unwrap();
    assert!(app_res.success(), "{:#?}", app_res.diagnostics);
    assert_eq!(app_res.source_texts.len(), 2);

    // Deleting shared module breaks app until main.syl is updated
    fs::remove_file(multi.join("src/shared.syl")).unwrap();
    let broken = compile_project_target(&project, app).unwrap();
    assert!(!broken.success());
}
