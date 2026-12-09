# bigdatacloud

[![crates.io](https://img.shields.io/crates/v/bigdatacloud.svg)](https://crates.io/crates/bigdatacloud)
[![docs.rs](https://docs.rs/bigdatacloud/badge.svg)](https://docs.rs/bigdatacloud)
[![CI](https://github.com/bigdatacloudapi/bigdatacloud-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/bigdatacloudapi/bigdatacloud-rust/actions/workflows/ci.yml)
[![Licence: MIT](https://img.shields.io/badge/licence-MIT-blue.svg)](LICENSE)

Official Rust client for the [BigDataCloud](https://www.bigdatacloud.com) APIs: IP geolocation, reverse geocoding, phone and email verification, and network engineering.

## Get an API key

Create a key from the [BigDataCloud account page](https://www.bigdatacloud.com/login). The free tier is enough to try every method in this crate.

## Install

```toml
[dependencies]
bigdatacloud = "2.0"
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
```

The crate requires Rust 1.88. HTTP uses [reqwest](https://docs.rs/reqwest) 0.13 with rustls, so a Linux build does not need OpenSSL headers. reqwest 0.13 renamed the `rustls-tls` feature to `rustls`. The crypto provider is aws-lc-rs, and certificate roots come from the platform verifier. A minimal or scratch container needs the `ca-certificates` package installed, because those roots come from the host trust store.

A synchronous client is available behind the `blocking` feature. It uses the same rustls stack:

```toml
bigdatacloud = { version = "2.0", features = ["blocking"] }
```

## Quick start

```rust
#[tokio::main]
async fn main() -> bigdatacloud::Result<()> {
    let client = bigdatacloud::Client::from_environment()?;
    let geo = client.ip_geolocation.get(Some("54.91.86.70"), "en").await?;
    println!("{:?}", geo.country);
    Ok(())
}
```

`from_environment` reads `BIGDATACLOUD_API_KEY`. An empty or missing key fails before any request is sent.

## Authentication

The client sends the key in the `x-bdc-key` header on every request. The key is never placed in the query string, and error text replaces the key with `[redacted]`.

Use this crate from your server. A browser or mobile app should call a keyless client-side package instead, such as [bigdatacloud-reverse-geocode-client](https://www.bigdatacloud.com/free-api) or [@bigdatacloudapi/react-reverse-geocode-client](https://www.bigdatacloud.com/free-api). See the [free client-side APIs](https://www.bigdatacloud.com/free-api).

`Client::builder()` sets the base URL (default `https://api-bdc.net`), a 30 second timeout that covers reading the body, and up to two retries (three attempts in total) on network failures, timeouts and any HTTP 5xx. 429 and every other 4xx are not retried. Retries use exponential backoff with jitter and apply only to idempotent GET requests. You can pass your own `reqwest::Client` from the re-exported 0.13. Build that client with `reqwest::redirect::Policy::none()` so the key is not sent to another host. The default client already uses that policy. Enable reqwest's `rustls` feature (the 0.12 name was `rustls-tls`) when the custom client should use the same backend.

The synchronous client has the same methods and the same header:

```rust
let client = bigdatacloud::blocking::Client::from_environment()?;
let geo = client.ip_geolocation.get(Some("54.91.86.70"), "en")?;
```

Do not call the synchronous client from inside a Tokio runtime. That panics, on both the current-thread and multi-thread runtimes. Use `spawn_blocking` instead. Dropping the last clone inside a runtime does not panic.

## Endpoints

Groups are fields on `Client`: `ip_geolocation`, `network_engineering`, `verification` and `reverse_geocoding`. Pass `None` for an optional IP to let the API use the caller address. Optional parameters are omitted when you leave them unset, except `batchSize` and `offset` on the two ASN paging methods, which default to 10 and 0.

| Group | Method | Endpoint | Docs |
|---|---|---|---|
| ipGeolocation | `get_asn_info` | `/data/asn-info` | [docs](https://www.bigdatacloud.com/docs/ip-geolocation/asn-short-info-api) |
| ipGeolocation | `get_country_by_ip` | `/data/country-by-ip` | [docs](https://www.bigdatacloud.com/docs/ip-geolocation/country-by-ip-address-api) |
| ipGeolocation | `get_country_info` | `/data/country-info` | [docs](https://www.bigdatacloud.com/docs/ip-geolocation/country-info-api) |
| ipGeolocation | `get_hazard_report` | `/data/hazard-report` | [docs](https://www.bigdatacloud.com/docs/ip-geolocation/hazard-report-api) |
| ipGeolocation | `get` | `/data/ip-geolocation` | [docs](https://www.bigdatacloud.com/docs/ip-geolocation/ip-address-geolocation-api) |
| ipGeolocation | `get_full` | `/data/ip-geolocation-full` | [docs](https://www.bigdatacloud.com/docs/ip-geolocation/ip-address-geolocation-with-confidence-area-and-hazard-report-api) |
| ipGeolocation | `get_with_confidence_area` | `/data/ip-geolocation-with-confidence` | [docs](https://www.bigdatacloud.com/docs/ip-geolocation/ip-address-geolocation-with-confidence-area-api) |
| ipGeolocation | `get_network_by_ip` | `/data/network-by-ip` | [docs](https://www.bigdatacloud.com/docs/ip-geolocation/network-by-ip-address-api) |
| ipGeolocation | `get_timezone_by_ip` | `/data/timezone-by-ip` | [docs](https://www.bigdatacloud.com/docs/ip-geolocation/timezone-by-ip-address-api) |
| ipGeolocation | `get_timezone_by_iana_id` | `/data/timezone-info` | [docs](https://www.bigdatacloud.com/docs/ip-geolocation/timezone-info-api) |
| ipGeolocation | `parse_user_agent` | `/data/user-agent-info` | [docs](https://www.bigdatacloud.com/docs/ip-geolocation/user-agent-parser-api) |
| ipGeolocation | `get_user_risk` | `/data/user-risk` | [docs](https://www.bigdatacloud.com/docs/ip-geolocation/user-risk-api) |
| networkEngineering | `get_asn_info_full` | `/data/asn-info-full` | [docs](https://www.bigdatacloud.com/docs/network-engineering/asn-info-extended-api) |
| networkEngineering | `get_receiving_from` | `/data/asn-info-receiving-from` | [docs](https://www.bigdatacloud.com/docs/network-engineering/asn-info-receiving-from) |
| networkEngineering | `get_transit_to` | `/data/asn-info-transit-to` | [docs](https://www.bigdatacloud.com/docs/network-engineering/asn-info-transit-to) |
| networkEngineering | `get_asn_rank_list` | `/data/asn-rank-list` | [docs](https://www.bigdatacloud.com/docs/network-engineering/asn-rank-list) |
| networkEngineering | `get_bgp_prefixes` | `/data/prefixes-list` | [docs](https://www.bigdatacloud.com/docs/network-engineering/bgp-active-prefixes-api) |
| networkEngineering | `get_address_space_stats_ipv4` | `/data/address-space-stats-ipv4` | [docs](https://www.bigdatacloud.com/docs/network-engineering/ipv4-address-space-monitoring-api) |
| networkEngineering | `get_networks_by_cidr` | `/data/network-by-cidr` | [docs](https://www.bigdatacloud.com/docs/network-engineering/networks-by-cidr-api) |
| networkEngineering | `get_tor_exit_nodes` | `/data/tor-exit-nodes-list` | [docs](https://www.bigdatacloud.com/docs/network-engineering/tor-exit-nodes-geolocated-api) |
| verification | `verify_email` | `/data/email-verify` | [docs](https://www.bigdatacloud.com/docs/phone-email-verification/email-verify-api) |
| verification | `validate_phone` | `/data/phone-number-validate` | [docs](https://www.bigdatacloud.com/docs/phone-email-verification/phone-number-validation-api) |
| verification | `validate_phone_by_ip` | `/data/phone-number-validate-by-ip` | [docs](https://www.bigdatacloud.com/docs/phone-email-verification/phone-number-validation-by-ip-address-api) |
| reverseGeocoding | `reverse_geocode` | `/data/reverse-geocode` | [docs](https://www.bigdatacloud.com/docs/reverse-geocoding/reverse-geocode-to-city-api) |
| reverseGeocoding | `reverse_geocode_with_timezone` | `/data/reverse-geocode-with-timezone` | [docs](https://www.bigdatacloud.com/docs/reverse-geocoding/reverse-geocode-with-timezone) |
| reverseGeocoding | `get_timezone_by_location` | `/data/timezone-by-location` | [docs](https://www.bigdatacloud.com/docs/reverse-geocoding/timezone-by-location-api) |

## Recipes

Confidence area. A ring closes when its first point repeats. `split_into_polygons` returns each ring:

```rust
let geo = client.ip_geolocation.get_with_confidence_area(Some("54.91.86.70"), "en").await?;
let rings = bigdatacloud::confidence_area::split_into_polygons(
    geo.confidence_area.as_deref().unwrap_or(&[]),
);
```

Paging. `get_receiving_from` and `get_transit_to` always send `batchSize` and `offset`. Pass `None` to use 10 and 0. Walk `offset` forward by the page size until the page is shorter than `batchSize`:

```rust
let page = client
    .network_engineering
    .get_receiving_from("AS14618", Some(10), Some(0), "en")
    .await?;
```

Hazard report. Every documented flag is a nullable boolean, including `is_anycast`. A missing flag stays `None`:

```rust
let report = client.ip_geolocation.get_hazard_report(Some("54.91.86.70")).await?;
if report.is_known_as_tor_server == Some(true) {
    println!("Tor exit");
}
```

Reverse geocode. Latitude is −90 to 90 and longitude is −180 to 180. The client checks that range before sending the request:

```rust
let place = client
    .reverse_geocoding
    .reverse_geocode(-34.93129, 138.59669, "en")
    .await?;
```

## Errors

| Kind | When |
|---|---|
| `Configuration` | The key is missing or empty, or a caller-supplied value fails a local check |
| `InvalidKey` | HTTP 403 and the description is "access denied or your quota limit has been exceeded" |
| `QuotaExceeded` | HTTP 403 and the description contains both "monthly" and "reached" |
| `AccessDenied` | Any other HTTP 403. The word "quota" on its own is not a quota error |
| `NotFound` | HTTP 404 |
| `InvalidRequest` | Any HTTP 4xx other than 403 and 404, including 400, 401, 405, 406, 408 and 429. 429 is not retried |
| `Server` | Any HTTP 5xx after retries, an unexpected redirect, or a 2xx body that is empty, null, or not the JSON this method expects |
| `Network` | The connection failed or timed out, after retries. `err.is_timeout()` is true for a timeout |

```rust
match client.ip_geolocation.get(Some("54.91.86.70"), "en").await {
    Ok(geo) => println!("{:?}", geo.ip),
    Err(err) => eprintln!("{} {:?}", err.kind(), err.status()),
}
```

`err.description()` is safe to log. `err.body()` is the response with the key redacted, for debugging.

## Unknown response fields

Every response struct keeps fields this version does not name. `extra` holds unknown keys on that object, and `raw()` is the original JSON. A future field arrives in both places without a crate update. Nested objects have their own `extra` map. Booleans and numbers are `Option`, so a missing value stays `None`.

## Versioning

This crate follows [Semantic Versioning](https://semver.org). 2.0.0 makes the client async, sends the key as a header, and completes the public endpoint set. See [CHANGELOG.md](CHANGELOG.md).

## Support

Questions and bug reports: [support@bigdatacloud.com](mailto:support@bigdatacloud.com).

## Licence

[MIT](LICENSE) © BigDataCloud Pty Ltd.

## Contributing

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --features blocking
python3 scripts/sdk_coverage_check.py --manifest endpoints.json --src src --docs README.md --docs examples --docs tests
cargo publish --dry-run
```

Live tests call the production API and run only when `BIGDATACLOUD_API_KEY` is set. `cargo test` skips them otherwise.
