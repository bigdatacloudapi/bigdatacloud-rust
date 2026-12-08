//! Synchronous client against a mocked server.

use bigdatacloud::EXAMPLE_IP;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[test]
fn blocking_client_decodes_and_sends_the_header() {
    let body = std::fs::read_to_string(format!(
        "{}/tests/fixtures/ip-geolocation.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("fixture");
    let (uri, server) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime")
        .block_on(async {
            let server = MockServer::start().await;
            Mock::given(method("GET"))
                .and(path("/data/ip-geolocation"))
                .and(header("x-bdc-key", "test-key"))
                .respond_with(
                    ResponseTemplate::new(200)
                        .set_body_string(body)
                        .insert_header("content-type", "application/json"),
                )
                .expect(1)
                .mount(&server)
                .await;
            (server.uri(), server)
        });

    let client = bigdatacloud::blocking::Client::builder("test-key")
        .expect("builder")
        .base_url(uri)
        .max_retries(0)
        .build()
        .expect("client");
    let geo = client
        .ip_geolocation
        .get(Some(EXAMPLE_IP), "en")
        .expect("blocking get");
    assert_eq!(geo.ip.as_deref(), Some("example"));
    assert!(geo.raw().get().contains("kept-by-passthrough"));
    assert!(!format!("{client:?}").contains("test-key"));
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime")
        .block_on(server.verify());
}

#[test]
fn dropping_the_blocking_client_inside_a_runtime_does_not_panic() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime");
    runtime.block_on(async {
        let client = bigdatacloud::blocking::Client::new("test-key").expect("client");
        assert!(!format!("{client:?}").contains("test-key"));
        drop(client);
    });
}

#[test]
fn blocking_timeout_includes_the_response_body() {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;
    use std::time::Duration;

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().expect("addr");
    listener.set_nonblocking(true).expect("nonblocking");
    thread::spawn(move || {
        let started = std::time::Instant::now();
        while started.elapsed() < Duration::from_secs(2) {
            match listener.accept() {
                Ok((mut sock, _)) => {
                    let _ = sock.set_nonblocking(false);
                    let mut buf = [0u8; 2048];
                    let _ = sock.read(&mut buf);
                    let _ = sock.write_all(
                        b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 32\r\n\r\n",
                    );
                    let _ = sock.set_read_timeout(Some(Duration::from_millis(500)));
                    let _ = sock.read(&mut buf);
                    break;
                }
                Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(15));
                }
                Err(_) => break,
            }
        }
    });
    let client = bigdatacloud::blocking::Client::builder("test-key")
        .expect("builder")
        .base_url(format!("http://{addr}"))
        .timeout(Duration::from_millis(400))
        .max_retries(0)
        .build()
        .expect("client");
    let err = client.ip_geolocation.get(None, "en").expect_err("stall");
    assert_eq!(err.kind(), bigdatacloud::ErrorKind::Network);
    assert!(err.is_timeout(), "{err}");
}
