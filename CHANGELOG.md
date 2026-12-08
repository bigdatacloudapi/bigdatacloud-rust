# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [2.0.0] - 2026-12-08

### Added

- Async client on reqwest with rustls as the TLS backend, and a synchronous client behind the `blocking` feature.
- `get_address_space_stats_ipv4` for `/data/address-space-stats-ipv4`.
- Typed fields for every documented response property, including `hazard_report.is_anycast`.
- `extra` on each object and `raw()` on each top-level response, so unknown JSON fields are kept.
- Nullable booleans and numbers. A missing value stays `None`.
- `total_addresses`, and CIDR `total_announced` and `size`, are `u128` so an IPv6 address count above 64 bits stays exact.
- Optional parameters that the 1.x client omitted: `utcReference`, `peersCap`, rank and prefix paging, `depthLimit`, `subnetsBatchSize` and `subnetsOffset`.
- Typed errors: `Configuration`, `InvalidKey`, `QuotaExceeded`, `AccessDenied`, `NotFound`, `InvalidRequest`, `Server` and `Network`. A body that is not the expected JSON is `Server`.
- Retries for idempotent GET requests on network errors and HTTP 500, 502, 503 and 504, with exponential backoff and jitter.
- Redaction of the API key in `Debug`, `Display` and stored response bodies.
- Mocked tests for all 26 public endpoints, plus live tests that run when `BIGDATACLOUD_API_KEY` is set.
- GitHub Actions for format, clippy, tests and the endpoint coverage check.

### Changed

- The API key is read from `BIGDATACLOUD_API_KEY` and sent in the `x-bdc-key` header.
- Methods are async. The call shape is `client.ip_geolocation.get(Some(ip), "en").await?`.
- `ip` is optional on every endpoint that accepts it, including `get_network_by_ip` and `validate_phone_by_ip`.
- `get_receiving_from` and `get_transit_to` take optional `batch_size` and `offset` and always send both, defaulting to 10 and 0.
- List methods take query structs (`AsnRankQuery`, `BgpPrefixQuery`, `TorExitQuery`, `NetworkByCidrQuery`).
- The minimum supported Rust version is 1.88, which the current rustls and IDNA stack requires.
- User-Agent is `bigdatacloud-rust/<version> (rustc <version>)`.

### Deprecated

- Nothing. Existing method names already matched the standard names, so this release adds no aliases.

### Removed

- `get_all_countries`. That route is not part of the public keyed API.
- Response fields `is_known_as_datacenter`, `is_known_as_bot` and `is_blacklisted_aa_tools`, which the API does not return.

### Fixed

- Unknown JSON fields are no longer dropped.
- A missing boolean is no longer decoded as `false`.

### Security

- The API key is sent only in the `x-bdc-key` header. It is no longer added to the query string.
- Error output and `Debug` keep at most the first four characters of the key.

## [1.0.1] - 2026-07-30

### Changed

- User-Agent identifies the crate version.
- Error display includes the response description.

## [1.0.0] - 2026-04-11

### Added

- First crates.io release, covering IP geolocation, reverse geocoding, phone and email verification, and network engineering.

[2.0.0]: https://github.com/bigdatacloudapi/bigdatacloud-rust/compare/v1.0.1...v2.0.0
[1.0.1]: https://github.com/bigdatacloudapi/bigdatacloud-rust/compare/v1.0.0...v1.0.1
[1.0.0]: https://github.com/bigdatacloudapi/bigdatacloud-rust/releases/tag/v1.0.0
