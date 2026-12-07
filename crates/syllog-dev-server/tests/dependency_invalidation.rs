//! Dependency artifact invalidation tests (`DEP-INV-01`..`DEP-INV-10`).

use std::path::Path;
use std::time::Duration;

use syllog_dev_server::{DevEvent, DevOptions, serve};

fn copy_dir_all(src: &Path, dst: &Path) {
    std::fs::create_dir_all(dst).unwrap();
    for entry in std::fs::read_dir(src).unwrap() {
        let entry = entry.unwrap();
        let ty = entry.file_type().unwrap();
        let target = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir_all(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

async fn next_event(handle: &mut syllog_dev_server::DevHandle) -> DevEvent {
    tokio::time::timeout(Duration::from_secs(3), handle.next_event())
        .await
        .expect("dev-server event should arrive in time")
        .expect("dev-server channel should stay open")
}

#[tokio::test]
async fn dep_inv_01_to_10_vendor_tamper_delete_replace_and_restore_invalidation() {
    let tmp = tempfile::tempdir().unwrap();
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let example = repo_root.join("examples/app03_packaged");
    copy_dir_all(&example, tmp.path());

    let archive_path = tmp.path().join("vendor/syllog-core-0.1.0/.syllog-package");
    let original_bytes = std::fs::read(&archive_path).unwrap();

    let project = syllog_project::discover(tmp.path()).unwrap();
    let mut handle = serve(
        project,
        DevOptions {
            poll_interval: Duration::from_millis(10),
            debounce: Duration::from_millis(25),
        },
    )
    .await
    .unwrap();

    // DEP-INV-01: Initial valid build succeeds and marks artifact current.
    assert!(matches!(
        next_event(&mut handle).await,
        DevEvent::Building(_)
    ));
    let diag = next_event(&mut handle).await;
    assert!(matches!(diag, DevEvent::Diagnostics(ref r) if r.success));
    let ready_0 = match next_event(&mut handle).await {
        DevEvent::Ready(artifact) => artifact,
        other => panic!("expected Ready, got {other:?}"),
    };
    assert_eq!(handle.stats().current_artifacts.get("app"), Some(&ready_0));

    // DEP-INV-02 / DEP-INV-08 / DEP-INV-09: Tamper archive without changing Syllog.lock.
    let mut tampered = original_bytes.clone();
    tampered.push(b'X');
    std::fs::write(&archive_path, &tampered).unwrap();

    assert!(matches!(
        next_event(&mut handle).await,
        DevEvent::Building(_)
    ));
    match next_event(&mut handle).await {
        DevEvent::Diagnostics(r) => assert!(!r.success, "tampered archive must fail build"),
        other => panic!("expected failure Diagnostics, got {other:?}"),
    }
    assert!(
        !handle.stats().current_artifacts.contains_key("app"),
        "stale artifact must not remain marked current after dependency failure"
    );

    // DEP-INV-03: Delete archive.
    std::fs::remove_file(&archive_path).unwrap();
    assert!(matches!(
        next_event(&mut handle).await,
        DevEvent::Building(_)
    ));
    match next_event(&mut handle).await {
        DevEvent::Diagnostics(r) => assert!(!r.success, "deleted archive must fail build"),
        other => panic!("expected failure Diagnostics, got {other:?}"),
    }
    assert!(!handle.stats().current_artifacts.contains_key("app"));

    // DEP-INV-04: Replace archive with invalid/different bytes.
    std::fs::write(&archive_path, b"{not-valid-archive}").unwrap();
    assert!(matches!(
        next_event(&mut handle).await,
        DevEvent::Building(_)
    ));
    match next_event(&mut handle).await {
        DevEvent::Diagnostics(r) => assert!(!r.success, "replaced invalid archive must fail"),
        other => panic!("expected failure Diagnostics, got {other:?}"),
    }
    assert!(!handle.stats().current_artifacts.contains_key("app"));

    // DEP-INV-05 / DEP-INV-10: Restore verified archive -> recovers Ready with deterministic digest.
    std::fs::write(&archive_path, &original_bytes).unwrap();
    assert!(matches!(
        next_event(&mut handle).await,
        DevEvent::Building(_)
    ));
    match next_event(&mut handle).await {
        DevEvent::Diagnostics(r) => assert!(r.success, "restored archive must recover"),
        other => panic!("expected success Diagnostics, got {other:?}"),
    }
    let ready_1 = match next_event(&mut handle).await {
        DevEvent::Ready(artifact) => artifact,
        other => panic!("expected Ready after restore, got {other:?}"),
    };
    assert_eq!(ready_1.digest, ready_0.digest);
    assert_eq!(handle.stats().current_artifacts.get("app"), Some(&ready_1));

    handle.shutdown().await.unwrap();
}

#[tokio::test]
async fn dep_inv_07_cache_corruption_triggers_rebuild_and_clears_artifact() {
    let tmp = tempfile::tempdir().unwrap();
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let example = repo_root.join("examples/app03_packaged");
    copy_dir_all(&example, tmp.path());

    // Switch from vendor/ to .syllog/cache/sha256/<checksum> for all locked packages
    let cache_dir = tmp.path().join(".syllog/cache/sha256");
    std::fs::create_dir_all(&cache_dir).unwrap();
    let lock_text = std::fs::read_to_string(tmp.path().join("Syllog.lock")).unwrap();
    let checksums: Vec<String> = lock_text
        .lines()
        .filter_map(|l| l.strip_prefix("checksum = \""))
        .filter_map(|s| s.strip_suffix('"'))
        .map(ToOwned::to_owned)
        .collect();
    assert_eq!(checksums.len(), 2);
    for (pkg_dir, checksum) in [
        ("helpermath-0.1.0", &checksums[0]),
        ("syllog-core-0.1.0", &checksums[1]),
    ] {
        let vendor_archive = tmp
            .path()
            .join("vendor")
            .join(pkg_dir)
            .join(".syllog-package");
        let archive_bytes = std::fs::read(&vendor_archive).unwrap();
        std::fs::write(cache_dir.join(checksum), &archive_bytes).unwrap();
    }
    let cache_file = cache_dir.join(&checksums[1]);
    std::fs::remove_dir_all(tmp.path().join("vendor")).unwrap();

    let project = syllog_project::discover(tmp.path()).unwrap();
    let mut handle = serve(
        project,
        DevOptions {
            poll_interval: Duration::from_millis(10),
            debounce: Duration::from_millis(25),
        },
    )
    .await
    .unwrap();

    assert!(matches!(
        next_event(&mut handle).await,
        DevEvent::Building(_)
    ));
    assert!(matches!(
        next_event(&mut handle).await,
        DevEvent::Diagnostics(ref r) if r.success
    ));
    assert!(matches!(next_event(&mut handle).await, DevEvent::Ready(_)));
    assert!(handle.stats().current_artifacts.contains_key("app"));

    // Corrupt cached archive in-place.
    std::fs::write(&cache_file, b"corrupted").unwrap();
    assert!(matches!(
        next_event(&mut handle).await,
        DevEvent::Building(_)
    ));
    match next_event(&mut handle).await {
        DevEvent::Diagnostics(r) => assert!(!r.success, "corrupted cache must fail build"),
        other => panic!("expected failure Diagnostics, got {other:?}"),
    }
    assert!(!handle.stats().current_artifacts.contains_key("app"));

    handle.shutdown().await.unwrap();
}
