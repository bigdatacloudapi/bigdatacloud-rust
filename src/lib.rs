#![cfg_attr(docsrs, feature(doc_cfg))]
#![forbid(unsafe_code)]
//! Official async Rust SDK for the BigDataCloud APIs.
//!
//! TLS uses rustls, so a Linux build does not need OpenSSL headers. Enable the
//! `blocking` feature for a synchronous client with the same methods.
//!
//! ```no_run
//! # #[tokio::main(flavor = "current_thread")]
//! # async fn main() -> bigdatacloud::Result<()> {
//! let client = bigdatacloud::Client::from_environment()?;
//! let geo = client.ip_geolocation.get(Some(bigdatacloud::EXAMPLE_IP), "en").await?;
//! println!("{:?}", geo.country);
//! # Ok(())
//! # }
//! ```

pub mod api;
pub mod confidence_area;
pub mod error;
pub mod models;

#[cfg(feature = "blocking")]
#[cfg_attr(docsrs, doc(cfg(feature = "blocking")))]
pub mod blocking;

mod client;
mod http_client;
mod query;
mod validate;

pub use api::{AsnRankQuery, BgpPrefixQuery, NetworkByCidrQuery, TorExitQuery};
pub use client::{Client, ClientBuilder};
pub use error::{Error, ErrorKind, Result};

/// The HTTP stack this crate is built on (reqwest 0.13).
///
/// Re-exported so a client passed to [`ClientBuilder::http_client`] uses the same major version.
/// The `rustls-tls` feature from reqwest 0.12 is named `rustls` in 0.13.
#[doc(no_inline)]
pub use reqwest;

/// Crate version, read from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Example IP address. Change this constant to retarget samples and tests.
pub const EXAMPLE_IP: &str = "54.91.86.70";

/// Example ASN, the origin of [`EXAMPLE_IP`].
pub const EXAMPLE_ASN: &str = "AS14618";

/// Example latitude (Adelaide CBD).
pub const EXAMPLE_LATITUDE: f64 = -34.93129;

/// Example longitude (Adelaide CBD).
pub const EXAMPLE_LONGITUDE: f64 = 138.59669;

/// Example CIDR.
pub const EXAMPLE_CIDR: &str = "8.0.0.0/8";

/// Example IANA time zone id.
pub const EXAMPLE_TIME_ZONE: &str = "Australia/Sydney";

/// Example email address.
pub const EXAMPLE_EMAIL: &str = "support@bigdatacloud.com";

/// Example phone number in international form, paired with [`EXAMPLE_PHONE_COUNTRY`].
///
/// ACMA reserves this fictional mobile (`0491 570 006`) for creative works, so it
/// never reaches a real person. Always use the international form.
pub const EXAMPLE_PHONE: &str = "+61491570006";

/// ISO 3166-1 alpha-2 country code for [`EXAMPLE_PHONE`].
pub const EXAMPLE_PHONE_COUNTRY: &str = "au";
