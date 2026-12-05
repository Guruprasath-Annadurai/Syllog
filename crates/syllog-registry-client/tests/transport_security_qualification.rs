//! Explicit NET-01 through NET-06 qualification for registry HTTP/TLS transport,
//! URL validation (`url 2.5.9`), Rustls configuration (`rustls 0.23.46`,
//! `rustls-webpki 0.103.16`, `webpki-roots 1.0.10`), redirect rejection,
//! credential header hygiene, and bounded Tokio (`tokio 1.53.3`) deadlines.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use axum::Router;
use axum::http::{StatusCode, header};
use axum::routing::{get, post};
use semver::Version;
use syllog_registry_client::{
    ArchiveFile, HttpRegistryClient, PackageArchive, ProvenanceStatement, PublisherIdentity,
    RegistryCredential, RegistryTransportError,
};

fn sample_archive() -> PackageArchive {
    PackageArchive::new(
        "acme-tools",
        Version::new(1, 0, 0),
        vec![ArchiveFile::new(
            "src/lib.syl",
            b"module acme_tools;\npub fn value() -> U64 { 1 }\n".to_vec(),
        )],
        BTreeMap::new(),
    )
    .unwrap()
}

#[test]
fn net_01_https_client_initializes_rustls_and_webpki_roots() {
    let client = HttpRegistryClient::new(
        "https://registry.syllog.example",
        RegistryCredential::new("top-secret-registry-token"),
        Duration::from_secs(5),
    )
    .expect("HTTPS client with rustls and webpki-roots must initialize");

    let debug_repr = format!("{client:?}");
    assert!(debug_repr.contains("https://registry.syllog.example"));
    assert!(debug_repr.contains("[REDACTED]"));
    assert!(!debug_repr.contains("top-secret-registry-token"));
}

#[test]
fn net_02_url_policy_rejects_non_loopback_plaintext_and_accepts_loopback() {
    for disallowed in [
        "http://registry.syllog.example",
        "http://192.0.2.10:8080",
        "http://[2001:db8::1]:8080",
        "ftp://127.0.0.1:8080",
    ] {
        let error = HttpRegistryClient::new(
            disallowed,
            RegistryCredential::new("secret-token"),
            Duration::from_secs(2),
        )
        .expect_err("non-HTTPS non-loopback or non-HTTP scheme must fail closed");
        assert!(
            matches!(error, RegistryTransportError::Configuration(_)),
            "unexpected error for {disallowed}: {error:?}"
        );
        assert!(!error.to_string().contains("secret-token"));
    }

    for allowed in [
        "http://127.0.0.1:8080",
        "http://localhost:8080",
        "http://[::1]:8080",
        "https://[2001:db8::1]:8443",
    ] {
        HttpRegistryClient::new(
            allowed,
            RegistryCredential::new("secret-token"),
            Duration::from_secs(2),
        )
        .unwrap_or_else(|error| panic!("expected {allowed} to be accepted: {error}"));
    }
}

#[test]
fn net_03_url_policy_rejects_embedded_credentials_queries_and_fragments() {
    for unsafe_url in [
        "https://publisher:embedded-secret@registry.syllog.example",
        "https://publisher@registry.syllog.example",
        "https://registry.syllog.example?override=true",
        "https://registry.syllog.example#fragment",
        "not a valid url",
    ] {
        let error = HttpRegistryClient::new(
            unsafe_url,
            RegistryCredential::new("bearer-secret"),
            Duration::from_secs(2),
        )
        .expect_err("unsafe or malformed URL must be rejected");
        assert!(matches!(error, RegistryTransportError::Configuration(_)));
        assert!(!error.to_string().contains("bearer-secret"));
    }
}

#[test]
fn net_04_invalid_header_credentials_and_zero_deadlines_fail_closed() {
    let zero_deadline = HttpRegistryClient::new(
        "https://registry.syllog.example",
        RegistryCredential::new("valid-token"),
        Duration::ZERO,
    )
    .expect_err("zero deadline must be rejected");
    assert!(matches!(
        zero_deadline,
        RegistryTransportError::Configuration(_)
    ));

    let empty_credential = HttpRegistryClient::new(
        "https://registry.syllog.example",
        RegistryCredential::new("   "),
        Duration::from_secs(2),
    )
    .expect_err("empty bearer credential must fail closed at construction");
    assert!(matches!(
        empty_credential,
        RegistryTransportError::Configuration(_)
    ));

    let newline_secret = "injected-secret\r\nx-evil: 1";
    let invalid_credential = HttpRegistryClient::new(
        "https://registry.syllog.example",
        RegistryCredential::new(newline_secret),
        Duration::from_secs(2),
    )
    .expect_err("CRLF in bearer credential must fail closed at construction");
    assert!(matches!(
        invalid_credential,
        RegistryTransportError::Configuration(_)
    ));
    assert!(!invalid_credential.to_string().contains("injected-secret"));
}

async fn spawn_server(app: Router) -> (String, tokio::task::JoinHandle<()>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let handle = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (format!("http://{addr}"), handle)
}

fn redirecting_registry(redirect_location: String) -> Router {
    let get_location = redirect_location.clone();
    Router::new()
        .route(
            "/v1/packages/{name}/{version}/archive",
            get(move || {
                let location = get_location.clone();
                async move {
                    (
                        StatusCode::TEMPORARY_REDIRECT,
                        [(header::LOCATION, location)],
                    )
                }
            }),
        )
        .route(
            "/v1/publications",
            post(move || {
                let location = redirect_location.clone();
                async move {
                    (
                        StatusCode::TEMPORARY_REDIRECT,
                        [(header::LOCATION, location)],
                    )
                }
            }),
        )
}

#[tokio::test]
async fn net_05_registry_redirects_are_rejected_without_forwarding_credentials() {
    let redirected_hits = Arc::new(AtomicUsize::new(0));
    let get_hits = Arc::clone(&redirected_hits);
    let post_hits = Arc::clone(&redirected_hits);
    let target_app = Router::new().route(
        "/target",
        get(move || {
            let get_hits = Arc::clone(&get_hits);
            async move {
                get_hits.fetch_add(1, Ordering::SeqCst);
                StatusCode::OK
            }
        })
        .post(move || {
            let post_hits = Arc::clone(&post_hits);
            async move {
                post_hits.fetch_add(1, Ordering::SeqCst);
                StatusCode::OK
            }
        }),
    );
    let (target_url, target_server) = spawn_server(target_app).await;
    let (source_url, source_server) =
        spawn_server(redirecting_registry(format!("{target_url}/target"))).await;

    let client = HttpRegistryClient::new(
        source_url,
        RegistryCredential::new("redirect-sensitive-token"),
        Duration::from_secs(2),
    )
    .unwrap();

    let archive = sample_archive();
    let checksum = archive.checksum().unwrap();
    let temp = tempfile::tempdir().unwrap();
    let destination = temp.path().join("archive.sylpkg");

    let download_err = client
        .download_resumable(
            "acme-tools",
            &Version::new(1, 0, 0),
            &checksum,
            &destination,
        )
        .await
        .expect_err("redirected archive download must be rejected");
    assert!(matches!(
        download_err,
        RegistryTransportError::Status { status: 307, .. }
    ));
    assert!(!destination.exists());

    let publisher = PublisherIdentity::from_seed("acme-tools", [7; 32]);
    let request = publisher.sign(archive, "net-05-nonce").unwrap();
    let provenance = ProvenanceStatement {
        schema_version: 1,
        archive_checksum: checksum,
        compiler: "syllog 0.1.0".into(),
        source_revision: "git:7607170".into(),
    };
    let publish_err = client
        .publish(&request, &provenance)
        .await
        .expect_err("redirected publication must be rejected");
    assert!(matches!(
        publish_err,
        RegistryTransportError::Status { status: 307, .. }
    ));
    assert_eq!(redirected_hits.load(Ordering::SeqCst), 0);

    source_server.abort();
    target_server.abort();
}

#[tokio::test]
async fn net_06_tokio_deadline_cancels_stalled_registry_transfer_without_publishing_destination() {
    let stalled_app = Router::new().route(
        "/v1/packages/{name}/{version}/archive",
        get(|| async {
            tokio::time::sleep(Duration::from_secs(5)).await;
            StatusCode::OK
        }),
    );
    let (stalled_url, server) = spawn_server(stalled_app).await;

    let client = HttpRegistryClient::new(
        stalled_url,
        RegistryCredential::new("timeout-token"),
        Duration::from_millis(75),
    )
    .unwrap();
    let checksum = sample_archive().checksum().unwrap();
    let temp = tempfile::tempdir().unwrap();
    let destination = temp.path().join("stalled.sylpkg");

    let error = client
        .download_resumable(
            "acme-tools",
            &Version::new(1, 0, 0),
            &checksum,
            &destination,
        )
        .await
        .expect_err("stalled transfer must fail when Tokio/reqwest deadline expires");
    assert!(matches!(error, RegistryTransportError::Http(_)));
    assert!(!destination.exists());

    server.abort();
}
