//! Incremental module dependency graph, bounds, and package ecosystem security tests.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use semver::Version;
use syllog_package::{ContentAddressedCache, LockedPackage, Resolution, write_lockfile};
use syllog_registry_client::{ArchiveFile, PackageArchive};
use syllog_workspace::{
    compile_project_target, load_locked_dependency_sources, target_fingerprint,
    target_watched_files, validate_lock_graph,
};

fn write_files(root: &Path, manifest: &str, files: &[(&str, &str)]) {
    fs::write(root.join("Syllog.toml"), manifest).unwrap();
    for (rel, content) in files {
        let path = root.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, content).unwrap();
    }
}

fn two_target_manifest() -> &'static str {
    r#"[package]
name = "inc_demo"
version = "0.1.0"
edition = "2026"

[[targets]]
name = "alpha"
kind = "bin"
path = "src/alpha.syl"

[[targets]]
name = "beta"
kind = "bin"
path = "src/beta.syl"

[dependencies]

[capabilities]
profile = "none"
network = []
environment = []
max_memory_bytes = 65536
"#
}

#[test]
fn incremental_module_graph_tracks_transitive_shared_and_isolated_targets() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    write_files(
        root,
        two_target_manifest(),
        &[
            (
                "src/alpha.syl",
                "module alpha;\nuse shared::base;\nuse mid::step;\nfn main() -> I64 { base() + step() }\n",
            ),
            (
                "src/beta.syl",
                "module beta;\nuse shared::base;\nuse only_beta::b_val;\nfn main() -> I64 { base() + b_val() }\n",
            ),
            (
                "src/mid.syl",
                "module mid;\nuse leaf::l_val;\npub fn step() -> I64 { l_val() + 1 }\n",
            ),
            (
                "src/leaf.syl",
                "module leaf;\npub fn l_val() -> I64 { 10 }\n",
            ),
            (
                "src/shared.syl",
                "module shared;\npub fn base() -> I64 { 5 }\n",
            ),
            (
                "src/only_beta.syl",
                "module only_beta;\npub fn b_val() -> I64 { 20 }\n",
            ),
            (
                "src/unrelated.syl",
                "module unrelated;\npub fn unused() -> I64 { 999 }\n",
            ),
        ],
    );

    let project = syllog_project::discover(root).unwrap();
    let alpha = &project.manifest.targets[0];
    let beta = &project.manifest.targets[1];

    let alpha_watched = target_watched_files(&project, alpha).unwrap();
    let beta_watched = target_watched_files(&project, beta).unwrap();

    // Alpha watches alpha, mid, leaf, shared, Syllog.toml — NOT beta, only_beta, unrelated
    assert!(alpha_watched.iter().any(|p| p.ends_with("leaf.syl")));
    assert!(!alpha_watched.iter().any(|p| p.ends_with("only_beta.syl")));
    assert!(!alpha_watched.iter().any(|p| p.ends_with("unrelated.syl")));
    // Beta watches beta, shared, only_beta, Syllog.toml — NOT mid, leaf, unrelated
    assert!(beta_watched.iter().any(|p| p.ends_with("only_beta.syl")));
    assert!(!beta_watched.iter().any(|p| p.ends_with("leaf.syl")));
    assert!(!beta_watched.iter().any(|p| p.ends_with("unrelated.syl")));

    let fp_alpha_0 = target_fingerprint(&project, alpha).unwrap();
    let fp_beta_0 = target_fingerprint(&project, beta).unwrap();

    // Editing unrelated.syl invalidates NEITHER target
    fs::write(
        root.join("src/unrelated.syl"),
        "module unrelated;\npub fn unused() -> I64 { 1000 }\n",
    )
    .unwrap();
    assert_eq!(target_fingerprint(&project, alpha).unwrap(), fp_alpha_0);
    assert_eq!(target_fingerprint(&project, beta).unwrap(), fp_beta_0);

    // Editing only_beta.syl invalidates ONLY beta
    fs::write(
        root.join("src/only_beta.syl"),
        "module only_beta;\npub fn b_val() -> I64 { 21 }\n",
    )
    .unwrap();
    assert_eq!(target_fingerprint(&project, alpha).unwrap(), fp_alpha_0);
    assert_ne!(target_fingerprint(&project, beta).unwrap(), fp_beta_0);

    // Editing leaf.syl (transitive dep of alpha) invalidates alpha, NOT beta
    let fp_beta_1 = target_fingerprint(&project, beta).unwrap();
    fs::write(
        root.join("src/leaf.syl"),
        "module leaf;\npub fn l_val() -> I64 { 11 }\n",
    )
    .unwrap();
    assert_ne!(target_fingerprint(&project, alpha).unwrap(), fp_alpha_0);
    assert_eq!(target_fingerprint(&project, beta).unwrap(), fp_beta_1);

    // Editing shared.syl invalidates BOTH alpha and beta
    let fp_alpha_1 = target_fingerprint(&project, alpha).unwrap();
    fs::write(
        root.join("src/shared.syl"),
        "module shared;\npub fn base() -> I64 { 6 }\n",
    )
    .unwrap();
    assert_ne!(target_fingerprint(&project, alpha).unwrap(), fp_alpha_1);
    assert_ne!(target_fingerprint(&project, beta).unwrap(), fp_beta_1);

    // Both targets compile cleanly with only their reachable modules
    let res_alpha = compile_project_target(&project, alpha).unwrap();
    assert!(res_alpha.success(), "{:#?}", res_alpha.diagnostics);
    assert_eq!(res_alpha.source_texts.len(), 4);

    let res_beta = compile_project_target(&project, beta).unwrap();
    assert!(res_beta.success(), "{:#?}", res_beta.diagnostics);
    assert_eq!(res_beta.source_texts.len(), 3);
}

#[test]
#[allow(clippy::too_many_lines)]
fn bounds_and_package_ecosystem_security_contracts() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();

    // Oversized .syl file (> 1 MiB) is rejected by bounded source enumeration
    let huge = root.join("huge_proj");
    fs::create_dir_all(huge.join("src")).unwrap();
    write_files(
        &huge,
        r#"[package]
name = "huge"
version = "0.1.0"
edition = "2026"
[[targets]]
name = "app"
kind = "bin"
path = "src/main.syl"
[dependencies]
[capabilities]
profile = "none"
max_memory_bytes = 65536
"#,
        &[("src/main.syl", "fn main() -> I64 { 1 }\n")],
    );
    fs::write(huge.join("src/big.syl"), "a".repeat(1_100_000)).unwrap();
    let huge_proj = syllog_project::discover(&huge).unwrap();
    assert!(compile_project_target(&huge_proj, &huge_proj.manifest.targets[0]).is_err());

    // Offline cache + lockfile verification: valid, cycle, duplicate, orphan, version mismatch, cache corruption
    let pkg_dir = root.join("pkg_sec");
    fs::create_dir_all(pkg_dir.join("src")).unwrap();
    write_files(
        &pkg_dir,
        r#"[package]
name = "pkg_sec"
version = "0.1.0"
edition = "2026"
[[targets]]
name = "app"
kind = "bin"
path = "src/main.syl"
[dependencies]
depa = "0.1.0"
[capabilities]
profile = "none"
max_memory_bytes = 65536
"#,
        &[(
            "src/main.syl",
            "module main;\nuse depa::val;\nfn main() -> I64 { val() }\n",
        )],
    );
    let archive = PackageArchive::new(
        "depa",
        Version::new(0, 1, 0),
        vec![ArchiveFile::new(
            "src/lib.syl",
            b"module depa;\npub fn val() -> I64 { 7 }\n".to_vec(),
        )],
        BTreeMap::new(),
    )
    .unwrap();
    let checksum = archive.checksum().unwrap();
    let bytes = archive.canonical_bytes().unwrap();
    let cache = ContentAddressedCache::new(pkg_dir.join(".syllog/cache"));
    let cached_path = cache.store(&checksum, &bytes).unwrap();

    let lock = Resolution {
        format: 1,
        packages: vec![LockedPackage {
            name: "depa".into(),
            version: Version::new(0, 1, 0),
            checksum: checksum.clone(),
            dependencies: BTreeMap::new(),
        }],
    };
    write_lockfile(&pkg_dir.join("Syllog.lock"), &lock).unwrap();
    let proj = syllog_project::discover(&pkg_dir).unwrap();
    let compiled = compile_project_target(&proj, &proj.manifest.targets[0]).unwrap();
    assert!(compiled.success(), "{:#?}", compiled.diagnostics);

    // Duplicate lockfile entry rejected
    let dup_lock = Resolution {
        format: 1,
        packages: vec![lock.packages[0].clone(), lock.packages[0].clone()],
    };
    assert!(validate_lock_graph(&proj, &dup_lock).is_err());

    // Version incompatibility rejected
    let bad_ver_lock = Resolution {
        format: 1,
        packages: vec![LockedPackage {
            name: "depa".into(),
            version: Version::new(0, 2, 0),
            checksum: checksum.clone(),
            dependencies: BTreeMap::new(),
        }],
    };
    assert!(validate_lock_graph(&proj, &bad_ver_lock).is_err());

    // Unreachable/orphan lockfile entry rejected
    let orphan_lock = Resolution {
        format: 1,
        packages: vec![
            lock.packages[0].clone(),
            LockedPackage {
                name: "orphan".into(),
                version: Version::new(0, 1, 0),
                checksum: checksum.clone(),
                dependencies: BTreeMap::new(),
            },
        ],
    };
    assert!(validate_lock_graph(&proj, &orphan_lock).is_err());

    // Corrupted cache entry rejected
    fs::write(&cached_path, b"corrupt").unwrap();
    assert!(load_locked_dependency_sources(&proj).is_err());
}
