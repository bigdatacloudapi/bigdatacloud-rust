# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [2.0.0] - 2026-12-09

### Breaking

- `Error` is a struct with `kind()`. The 1.x `Error::{Api, Http, Json}` enum is gone.
- `AdministrativeArea`, `AsnRankEntry`, `CountryInfo` and `WBClassification` were removed or renamed.
- The `client`, `http_client` and `models::*` modules are private. Use the re-exports at the crate root.
- `get_asn_rank_list` and `get_tor_exit_nodes` take query structs.
- Removed `Client::request` and `blocking::Client::request`. The crate covers exactly the 26 public endpoints.
- The re-exported `reqwest` is 0.13. Its `rustls-tls` feature is now `rustls`. The rustls crypto provider is aws-lc-rs rather than ring, and certificate roots come from the platform verifier. Sending query parameters requires reqwest's `query` feature, which this crate enables.

### Added

- Async client on reqwest with rustls as the TLS backend, and a synchronous client behind the `blocking` feature.
- `get_address_space_stats_ipv4` for `/data/address-space-stats-ipv4`.
- Typed fields for every documented response property, including `hazard_report.is_anycast`.
- `extra` on each object and `raw()` on each top-level response, so unknown JSON fields are kept. `raw()` is the original JSON text.
- Nullable booleans and numbers. A missing value stays `None`.
- `total_addresses`, and CIDR `total_announced` and `size`, are `u128` so an IPv6 address count above 64 bits stays exact.
- Optional parameters that the 1.x client omitted: `utcReference`, `peersCap`, rank and prefix paging, `depthLimit`, `subnetsBatchSize` and `subnetsOffset`.
- Typed errors: `Configuration`, `InvalidKey`, `QuotaExceeded`, `AccessDenied`, `NotFound`, `InvalidRequest`, `Server` and `Network`. A 2xx body that is empty, `null`, or not the expected JSON is `Server`.
- `Error::is_timeout` for a timeout, including a stall while the body is read.
- Retries for idempotent GET requests on network errors, timeouts and any HTTP 5xx, with exponential backoff and jitter. The default is 3 attempts in total. 429 and other 4xx responses are not retried.
- Redaction of the API key in `Debug` and `Display`. The key is replaced with `[redacted]`.
- Mocked tests for all 26 public endpoints, plus live tests that run when `BIGDATACLOUD_API_KEY` is set.
- GitHub Actions for format, clippy, tests and the endpoint coverage check.

### Changed

- The API key is sent in the `x-bdc-key` header.
- Methods are async. The call shape is `client.ip_geolocation.get(Some(ip), "en").await?`.
- `ip` is optional on every endpoint that accepts it, including `get_network_by_ip` and `validate_phone_by_ip`.
- `get_receiving_from` and `get_transit_to` take optional `batch_size` and `offset` and always send both, defaulting to 10 and 0.
- List methods take query structs (`AsnRankQuery`, `BgpPrefixQuery`, `TorExitQuery`, `NetworkByCidrQuery`).
- The minimum supported Rust version is 1.88, which the current rustls and IDNA stack requires.
- User-Agent is `bigdatacloud-rust/<version> (rustc <version>)`.
- Error display includes the server description when the body provides one.
- `reqwest` 0.13 is re-exported so a custom transport uses the same major version.
- The example phone number is `+61491570006` and the example phone country code is `au`. ACMA reserves this fictional mobile for creative works.

### Deprecated

- Nothing. Existing method names already matched the standard names, so this release adds no aliases.

### Removed

- `get_all_countries`. That route is not part of the public keyed API.
- Response fields `is_known_as_datacenter`, `is_known_as_bot` and `is_blacklisted_aa_tools`, which the API does not return.

### Fixed

- Unknown JSON fields are no longer dropped.
- A missing boolean is no longer decoded as `false`.
- The default HTTP client does not follow redirects. A 3xx response is a Server error with the message "unexpected redirect" and is not retried.

### Security

- The API key is sent only in the `x-bdc-key` header. It is no longer added to the query string.
- Error output, `Debug` and `std::error::Error::source` replace the key with `[redacted]`. The header value is marked sensitive. Successful response bodies are not rewritten.
- The key is trimmed at construction. A character outside printable ASCII is rejected, and the error does not repeat the key.

## [1.0.0] - 2026-04-11

### Added

- First crates.io release, covering IP geolocation, reverse geocoding, phone and email verification, and network engineering.

[2.0.0]: https://github.com/bigdatacloudapi/bigdatacloud-rust/compare/v1.0.0...v2.0.0
[1.0.0]: https://github.com/bigdatacloudapi/bigdatacloud-rust/releases/tag/v1.0.0
