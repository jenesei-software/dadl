use dadl_data::InMemoryStorage;
use dadl_parser::DocumentFormat;
use dadl_runtime::{Runtime, RuntimeError, RuntimeOptions, SecurityOptions, load_model_str};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const TEST_CERT: &str = include_str!("fixtures/tls_test_cert.pem");
const TEST_KEY: &str = include_str!("fixtures/tls_test_key.pem");

fn minimal_model() -> dadl_model::ApplicationModel {
    load_model_str(
        "version: 1\napplication:\n  id: tls-test\n  name: Tls Test\n",
        DocumentFormat::Yaml,
    )
    .unwrap()
}

#[tokio::test]
async fn tls_runtime_serves_https_and_rejects_bad_config() {
    let missing_key = Runtime::new(
        Box::new(InMemoryStorage::new()),
        minimal_model(),
        RuntimeOptions {
            security: SecurityOptions {
                tls_cert_pem: Some(PathBuf::from("cert.pem")),
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .await
    .err()
    .expect("missing key must fail startup");
    assert!(matches!(missing_key, RuntimeError::Config(_)));

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("dadl-tls-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let cert_path = dir.join("cert.pem");
    let key_path = dir.join("key.pem");
    std::fs::write(&cert_path, TEST_CERT).unwrap();
    std::fs::write(&key_path, TEST_KEY).unwrap();

    let invalid = Runtime::new(
        Box::new(InMemoryStorage::new()),
        minimal_model(),
        RuntimeOptions {
            security: SecurityOptions {
                tls_cert_pem: Some(cert_path.clone()),
                tls_key_pem: Some(PathBuf::from("missing.pem")),
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .await;
    assert!(matches!(invalid, Err(RuntimeError::Config(_))));

    let free = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = free.local_addr().unwrap().port();
    drop(free);

    let runtime = Runtime::new(
        Box::new(InMemoryStorage::new()),
        minimal_model(),
        RuntimeOptions {
            security: SecurityOptions {
                tls_cert_pem: Some(cert_path),
                tls_key_pem: Some(key_path),
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .await
    .expect("TLS runtime starts");
    let bind = format!("127.0.0.1:{port}");
    let server = tokio::spawn(async move { dadl_runtime::serve(runtime, &bind, None).await });

    let response = tokio::task::spawn_blocking(move || {
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        loop {
            match std::net::TcpStream::connect(("127.0.0.1", port)) {
                Ok(stream) => {
                    stream
                        .set_read_timeout(Some(Duration::from_secs(2)))
                        .unwrap();
                    stream
                        .set_write_timeout(Some(Duration::from_secs(2)))
                        .unwrap();
                    let connector = native_tls::TlsConnector::builder()
                        .danger_accept_invalid_certs(true)
                        .build()
                        .unwrap();
                    let mut tls = connector.connect("localhost", stream).unwrap();
                    tls.write_all(
                        b"GET /health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
                    )
                    .unwrap();
                    let mut response = String::new();
                    tls.read_to_string(&mut response).unwrap();
                    return response;
                }
                Err(_) if std::time::Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(50));
                }
                Err(error) => panic!("cannot connect to TLS runtime: {error}"),
            }
        }
    })
    .await
    .unwrap();
    assert!(response.contains("200 OK"), "{response}");
    assert!(response.contains("\"status\":\"ok\""), "{response}");
    server.abort();
    let _ = std::fs::remove_dir_all(dir);
}
