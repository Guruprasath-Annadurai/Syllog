//! Explicit SEC-01 through SEC-10 qualification for signed registry packages.

use std::collections::BTreeMap;

use semver::Version;
use serde::Deserialize;
use syllog_registry_client::{
    ArchiveFile, LocalRegistry, PackageArchive, PublishRequest, PublisherIdentity, RegistryError,
};

const NAMESPACE: &str = "acme";
const PACKAGE: &str = "acme-tools";
const VERSION: &str = "1.0.0";

fn archive() -> PackageArchive {
    PackageArchive::new(
        PACKAGE,
        Version::parse(VERSION).unwrap(),
        vec![
            ArchiveFile::new("Syllog.toml", b"[package]".to_vec()),
            ArchiveFile::new("src/lib.syl", b"pub fn value() -> U64 { 1 }".to_vec()),
        ],
        BTreeMap::new(),
    )
    .unwrap()
}

fn identity(seed: u8) -> PublisherIdentity {
    PublisherIdentity::from_seed(NAMESPACE, [seed; 32])
}

fn registry_for(identities: &[&PublisherIdentity]) -> LocalRegistry {
    let mut registry = LocalRegistry::new();
    for identity in identities {
        registry.authorize(NAMESPACE, identity.verifying_key());
    }
    registry
}

#[test]
fn sec_01_valid_signature_verification_succeeds() {
    let publisher = identity(7);
    let mut registry = registry_for(&[&publisher]);
    let package = archive();
    let request = publisher.sign(package.clone(), "sec-01").unwrap();

    let receipt = registry.publish(request).unwrap();

    assert_eq!(receipt.name, PACKAGE);
    assert_eq!(receipt.version, Version::new(1, 0, 0));
    assert_eq!(receipt.checksum, package.checksum().unwrap());
    assert_eq!(
        registry.download(PACKAGE, &Version::new(1, 0, 0)).unwrap(),
        package
    );
}

#[test]
fn sec_02_invalid_signature_is_rejected() {
    let publisher = identity(7);
    let mut registry = registry_for(&[&publisher]);
    let mut request = publisher.sign(archive(), "sec-02").unwrap();
    request.signature[0] ^= 0x01;

    assert!(matches!(
        registry.publish(request),
        Err(RegistryError::InvalidSignature { .. })
    ));
}

#[test]
fn sec_03_modified_payload_is_rejected() {
    let publisher = identity(7);
    let mut registry = registry_for(&[&publisher]);
    let mut request = publisher.sign(archive(), "sec-03").unwrap();
    request.archive.files[1].content.push(b' ');

    assert!(matches!(
        registry.publish(request),
        Err(RegistryError::ChecksumMismatch { .. })
    ));
}

#[test]
fn sec_04_wrong_public_key_is_rejected() {
    let signer = identity(7);
    let other = identity(9);
    let mut registry = registry_for(&[&signer, &other]);
    let mut request = signer.sign(archive(), "sec-04").unwrap();
    request.publisher_key = other.verifying_key();

    assert!(matches!(
        registry.publish(request),
        Err(RegistryError::InvalidSignature { .. })
    ));
}

#[test]
fn sec_05_malformed_signatures_fail_closed() {
    let publisher = identity(7);
    let mut registry = registry_for(&[&publisher]);

    for malformed in [Vec::new(), vec![0u8; 63], vec![0u8; 65]] {
        let mut request = publisher.sign(archive(), "sec-05").unwrap();
        request.signature = malformed;
        assert!(matches!(
            registry.publish(request),
            Err(RegistryError::InvalidSignature { .. })
        ));
    }
}

#[test]
fn sec_06_package_archive_integrity_is_content_addressed() {
    let package = archive();
    let canonical = package.canonical_bytes().unwrap();
    let decoded = PackageArchive::from_bytes(&canonical).unwrap();
    assert_eq!(decoded, package);
    assert_eq!(decoded.checksum().unwrap(), package.checksum().unwrap());

    let mut tampered = package.clone();
    tampered.files[1].content.push(b' ');
    assert_ne!(tampered.checksum().unwrap(), package.checksum().unwrap());
}

#[test]
fn sec_07_registry_namespace_authorization_is_enforced() {
    let publisher = identity(7);
    let intruder = identity(9);
    let mut registry = registry_for(&[&publisher]);

    assert!(matches!(
        registry.publish(intruder.sign(archive(), "sec-07-unauthorized").unwrap()),
        Err(RegistryError::Unauthorized { .. })
    ));

    let other_package = PackageArchive::new(
        "other-tools",
        Version::new(1, 0, 0),
        vec![ArchiveFile::new("Syllog.toml", b"[package]".to_vec())],
        BTreeMap::new(),
    )
    .unwrap();
    assert!(matches!(
        registry.publish(publisher.sign(other_package, "sec-07-namespace").unwrap()),
        Err(RegistryError::NamespaceMismatch { .. })
    ));
}

#[test]
fn sec_08_replay_protection_rejects_reused_nonce() {
    let publisher = identity(7);
    let mut registry = registry_for(&[&publisher]);
    registry
        .publish(publisher.sign(archive(), "sec-08").unwrap())
        .unwrap();

    let replay = publisher.sign(archive(), "sec-08").unwrap();
    assert!(matches!(
        registry.publish(replay),
        Err(RegistryError::Replay { .. })
    ));
}

#[test]
fn sec_09_immutable_package_versions_are_enforced() {
    let publisher = identity(7);
    let mut registry = registry_for(&[&publisher]);
    registry
        .publish(publisher.sign(archive(), "sec-09-first").unwrap())
        .unwrap();

    let duplicate = publisher.sign(archive(), "sec-09-second").unwrap();
    assert!(matches!(
        registry.publish(duplicate),
        Err(RegistryError::ImmutableVersion { .. })
    ));
}

#[derive(Deserialize)]
struct CompatibilityFixture {
    checksum: String,
    request: PublishRequest,
}

#[test]
fn sec_10_pre_upgrade_signature_and_format_remain_valid() {
    let fixture: CompatibilityFixture =
        serde_json::from_str(include_str!("fixtures/pre_upgrade_signed_publish.json"))
            .expect("pre-upgrade fixture must decode");
    let publisher = identity(7);
    assert_eq!(fixture.request.publisher_key, publisher.verifying_key());
    assert_eq!(fixture.request.namespace, NAMESPACE);
    assert_eq!(
        fixture.request.archive.checksum().unwrap(),
        fixture.checksum
    );
    assert_eq!(
        PackageArchive::from_bytes(&fixture.request.archive.canonical_bytes().unwrap()).unwrap(),
        fixture.request.archive
    );

    let mut registry = registry_for(&[&publisher]);
    let receipt = registry
        .publish(fixture.request.clone())
        .expect("signature produced before the upgrade must still verify");
    assert_eq!(receipt.checksum, fixture.checksum);
    assert_eq!(
        registry.download(PACKAGE, &Version::new(1, 0, 0)).unwrap(),
        fixture.request.archive
    );
}
