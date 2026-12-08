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
    assert_eq!(
        geo.raw()
            .get("zzUnknownFutureField")
            .and_then(|value| value.as_str()),
        Some("kept-by-passthrough")
    );
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime")
        .block_on(server.verify());
}
