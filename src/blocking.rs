//! Synchronous client.
//!
//! Enable with the `blocking` Cargo feature. Calls use a private Tokio runtime
//! and must not be made from inside another Tokio runtime.
//!
//! ```no_run
//! # fn main() -> bigdatacloud::Result<()> {
//! let client = bigdatacloud::blocking::Client::from_environment()?;
//! let geo = client.ip_geolocation.get(Some(bigdatacloud::EXAMPLE_IP), "en")?;
//! println!("{:?}", geo.country);
//! # Ok(())
//! # }
//! ```

use crate::api::{AsnRankQuery, BgpPrefixQuery, NetworkByCidrQuery, TorExitQuery};
use crate::error::{Error, Result};
use crate::models::{
    AddressSpaceStatsIpv4, AsnInfoFullResponse, AsnInfoResponse, AsnRankListResponse,
    AsnReceivingFromResponse, AsnTransitToResponse, Country, CountryByIpResponse,
    EmailVerificationResponse, HazardReport, IpGeolocationFullResponse, IpGeolocationResponse,
    IpGeolocationWithConfidenceAreaResponse, NetworkByCidrResponse, NetworkByIpResponse,
    PhoneValidationResponse, PrefixesListResponse, ReverseGeocodeResponse,
    ReverseGeocodeWithTimezoneResponse, TimezoneResponse, TorExitNodesResponse, UserAgentResponse,
    UserRisk,
};
use crate::ClientBuilder;
use serde_json::Value;
use std::sync::Arc;
use std::time::Duration;

/// Synchronous client. Clone shares the runtime and the connection pool.
#[derive(Clone)]
pub struct Client {
    runtime: Arc<tokio::runtime::Runtime>,
    inner: crate::Client,
    /// IP Geolocation endpoints.
    pub ip_geolocation: IpGeolocationApi,
    /// Network Engineering endpoints.
    pub network_engineering: NetworkEngineeringApi,
    /// Phone and email verification endpoints.
    pub verification: VerificationApi,
    /// Reverse geocoding endpoints.
    pub reverse_geocoding: ReverseGeocodingApi,
}

impl std::fmt::Debug for Client {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("blocking::Client")
            .field("inner", &self.inner)
            .finish_non_exhaustive()
    }
}

impl Client {
    /// See [`crate::Client::new`].
    pub fn new(api_key: impl Into<String>) -> Result<Self> {
        Self::from_async(crate::Client::new(api_key)?)
    }

    /// See [`crate::Client::from_environment`].
    pub fn from_environment() -> Result<Self> {
        Self::from_async(crate::Client::from_environment()?)
    }

    /// See [`crate::Client::builder`].
    pub fn builder(api_key: impl Into<String>) -> Result<Builder> {
        Ok(Builder {
            inner: crate::Client::builder(api_key)?,
        })
    }

    /// See [`crate::Client::request`].
    pub fn request(&self, path: &str, params: &[(&str, &str)]) -> Result<Value> {
        self.runtime
            .handle()
            .block_on(self.inner.request(path, params))
    }

    fn from_async(inner: crate::Client) -> Result<Self> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .map_err(|err| {
                Error::configuration(format!("could not start the blocking runtime: {err}"))
            })?;
        let runtime = Arc::new(runtime);
        Ok(Self {
            ip_geolocation: IpGeolocationApi {
                inner: inner.ip_geolocation.clone(),
                runtime: Arc::clone(&runtime),
            },
            network_engineering: NetworkEngineeringApi {
                inner: inner.network_engineering.clone(),
                runtime: Arc::clone(&runtime),
            },
            verification: VerificationApi {
                inner: inner.verification.clone(),
                runtime: Arc::clone(&runtime),
            },
            reverse_geocoding: ReverseGeocodingApi {
                inner: inner.reverse_geocoding.clone(),
                runtime: Arc::clone(&runtime),
            },
            runtime,
            inner,
        })
    }
}

/// Builder for the synchronous [`Client`].
pub struct Builder {
    inner: ClientBuilder,
}

impl Builder {
    /// See [`crate::ClientBuilder::base_url`].
    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.inner = self.inner.base_url(base_url);
        self
    }

    /// See [`crate::ClientBuilder::timeout`].
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.inner = self.inner.timeout(timeout);
        self
    }

    /// See [`crate::ClientBuilder::max_retries`].
    pub fn max_retries(mut self, max_retries: u32) -> Self {
        self.inner = self.inner.max_retries(max_retries);
        self
    }

    /// See [`crate::ClientBuilder::http_client`].
    pub fn http_client(mut self, http: reqwest::Client) -> Self {
        self.inner = self.inner.http_client(http);
        self
    }

    /// Build the synchronous client.
    pub fn build(self) -> Result<Client> {
        Client::from_async(self.inner.build()?)
    }
}

/// Synchronous IP Geolocation methods. Signatures match the async client, without `.await`.
#[derive(Clone)]
pub struct IpGeolocationApi {
    inner: crate::api::IpGeolocationApi,
    runtime: Arc<tokio::runtime::Runtime>,
}

impl IpGeolocationApi {
    /// See [`crate::api::IpGeolocationApi::get`].
    pub fn get(&self, ip: Option<&str>, locality_language: &str) -> Result<IpGeolocationResponse> {
        self.runtime
            .handle()
            .block_on(self.inner.get(ip, locality_language))
    }

    /// See [`crate::api::IpGeolocationApi::get_with_confidence_area`].
    pub fn get_with_confidence_area(
        &self,
        ip: Option<&str>,
        locality_language: &str,
    ) -> Result<IpGeolocationWithConfidenceAreaResponse> {
        self.runtime
            .handle()
            .block_on(self.inner.get_with_confidence_area(ip, locality_language))
    }

    /// See [`crate::api::IpGeolocationApi::get_full`].
    pub fn get_full(
        &self,
        ip: Option<&str>,
        locality_language: &str,
    ) -> Result<IpGeolocationFullResponse> {
        self.runtime
            .handle()
            .block_on(self.inner.get_full(ip, locality_language))
    }

    /// See [`crate::api::IpGeolocationApi::get_country_by_ip`].
    pub fn get_country_by_ip(
        &self,
        ip: Option<&str>,
        locality_language: &str,
    ) -> Result<CountryByIpResponse> {
        self.runtime
            .handle()
            .block_on(self.inner.get_country_by_ip(ip, locality_language))
    }

    /// See [`crate::api::IpGeolocationApi::get_country_info`].
    pub fn get_country_info(&self, code: &str, locality_language: &str) -> Result<Country> {
        self.runtime
            .handle()
            .block_on(self.inner.get_country_info(code, locality_language))
    }

    /// See [`crate::api::IpGeolocationApi::get_hazard_report`].
    pub fn get_hazard_report(&self, ip: Option<&str>) -> Result<HazardReport> {
        self.runtime
            .handle()
            .block_on(self.inner.get_hazard_report(ip))
    }

    /// See [`crate::api::IpGeolocationApi::get_user_risk`].
    pub fn get_user_risk(&self, ip: Option<&str>) -> Result<UserRisk> {
        self.runtime.handle().block_on(self.inner.get_user_risk(ip))
    }

    /// See [`crate::api::IpGeolocationApi::get_asn_info`].
    pub fn get_asn_info(&self, asn: &str, locality_language: &str) -> Result<AsnInfoResponse> {
        self.runtime
            .handle()
            .block_on(self.inner.get_asn_info(asn, locality_language))
    }

    /// See [`crate::api::IpGeolocationApi::get_network_by_ip`].
    pub fn get_network_by_ip(
        &self,
        ip: Option<&str>,
        locality_language: &str,
    ) -> Result<NetworkByIpResponse> {
        self.runtime
            .handle()
            .block_on(self.inner.get_network_by_ip(ip, locality_language))
    }

    /// See [`crate::api::IpGeolocationApi::get_timezone_by_iana_id`].
    pub fn get_timezone_by_iana_id(
        &self,
        time_zone_id: &str,
        utc_reference: Option<i64>,
    ) -> Result<TimezoneResponse> {
        self.runtime.handle().block_on(
            self.inner
                .get_timezone_by_iana_id(time_zone_id, utc_reference),
        )
    }

    /// See [`crate::api::IpGeolocationApi::get_timezone_by_ip`].
    pub fn get_timezone_by_ip(
        &self,
        ip: Option<&str>,
        utc_reference: Option<i64>,
    ) -> Result<TimezoneResponse> {
        self.runtime
            .handle()
            .block_on(self.inner.get_timezone_by_ip(ip, utc_reference))
    }

    /// See [`crate::api::IpGeolocationApi::parse_user_agent`].
    pub fn parse_user_agent(&self, user_agent_raw: &str) -> Result<UserAgentResponse> {
        self.runtime
            .handle()
            .block_on(self.inner.parse_user_agent(user_agent_raw))
    }
}

/// Synchronous Network Engineering methods.
#[derive(Clone)]
pub struct NetworkEngineeringApi {
    inner: crate::api::NetworkEngineeringApi,
    runtime: Arc<tokio::runtime::Runtime>,
}

impl NetworkEngineeringApi {
    /// See [`crate::api::NetworkEngineeringApi::get_asn_info_full`].
    pub fn get_asn_info_full(
        &self,
        asn: &str,
        locality_language: &str,
        peers_cap: Option<u32>,
    ) -> Result<AsnInfoFullResponse> {
        self.runtime.handle().block_on(self.inner.get_asn_info_full(
            asn,
            locality_language,
            peers_cap,
        ))
    }

    /// See [`crate::api::NetworkEngineeringApi::get_receiving_from`].
    pub fn get_receiving_from(
        &self,
        asn: &str,
        batch_size: Option<u32>,
        offset: Option<u32>,
        locality_language: &str,
    ) -> Result<AsnReceivingFromResponse> {
        self.runtime
            .handle()
            .block_on(
                self.inner
                    .get_receiving_from(asn, batch_size, offset, locality_language),
            )
    }

    /// See [`crate::api::NetworkEngineeringApi::get_transit_to`].
    pub fn get_transit_to(
        &self,
        asn: &str,
        batch_size: Option<u32>,
        offset: Option<u32>,
        locality_language: &str,
    ) -> Result<AsnTransitToResponse> {
        self.runtime.handle().block_on(self.inner.get_transit_to(
            asn,
            batch_size,
            offset,
            locality_language,
        ))
    }

    /// See [`crate::api::NetworkEngineeringApi::get_asn_rank_list`].
    pub fn get_asn_rank_list(
        &self,
        query: Option<&AsnRankQuery<'_>>,
    ) -> Result<AsnRankListResponse> {
        self.runtime
            .handle()
            .block_on(self.inner.get_asn_rank_list(query))
    }

    /// See [`crate::api::NetworkEngineeringApi::get_bgp_prefixes`].
    pub fn get_bgp_prefixes(
        &self,
        query: Option<&BgpPrefixQuery<'_>>,
    ) -> Result<PrefixesListResponse> {
        self.runtime
            .handle()
            .block_on(self.inner.get_bgp_prefixes(query))
    }

    /// See [`crate::api::NetworkEngineeringApi::get_address_space_stats_ipv4`].
    pub fn get_address_space_stats_ipv4(&self) -> Result<AddressSpaceStatsIpv4> {
        self.runtime
            .handle()
            .block_on(self.inner.get_address_space_stats_ipv4())
    }

    /// See [`crate::api::NetworkEngineeringApi::get_networks_by_cidr`].
    pub fn get_networks_by_cidr(
        &self,
        cidr: &str,
        query: Option<&NetworkByCidrQuery<'_>>,
    ) -> Result<NetworkByCidrResponse> {
        self.runtime
            .handle()
            .block_on(self.inner.get_networks_by_cidr(cidr, query))
    }

    /// See [`crate::api::NetworkEngineeringApi::get_tor_exit_nodes`].
    pub fn get_tor_exit_nodes(
        &self,
        query: Option<&TorExitQuery<'_>>,
    ) -> Result<TorExitNodesResponse> {
        self.runtime
            .handle()
            .block_on(self.inner.get_tor_exit_nodes(query))
    }
}

/// Synchronous verification methods.
#[derive(Clone)]
pub struct VerificationApi {
    inner: crate::api::VerificationApi,
    runtime: Arc<tokio::runtime::Runtime>,
}

impl VerificationApi {
    /// See [`crate::api::VerificationApi::validate_phone`].
    pub fn validate_phone(
        &self,
        number: &str,
        country_code: &str,
        locality_language: Option<&str>,
    ) -> Result<PhoneValidationResponse> {
        self.runtime.handle().block_on(self.inner.validate_phone(
            number,
            country_code,
            locality_language,
        ))
    }

    /// See [`crate::api::VerificationApi::validate_phone_by_ip`].
    pub fn validate_phone_by_ip(
        &self,
        number: &str,
        ip: Option<&str>,
        locality_language: Option<&str>,
    ) -> Result<PhoneValidationResponse> {
        self.runtime
            .handle()
            .block_on(
                self.inner
                    .validate_phone_by_ip(number, ip, locality_language),
            )
    }

    /// See [`crate::api::VerificationApi::verify_email`].
    pub fn verify_email(&self, email_address: &str) -> Result<EmailVerificationResponse> {
        self.runtime
            .handle()
            .block_on(self.inner.verify_email(email_address))
    }
}

/// Synchronous reverse-geocoding methods.
#[derive(Clone)]
pub struct ReverseGeocodingApi {
    inner: crate::api::ReverseGeocodingApi,
    runtime: Arc<tokio::runtime::Runtime>,
}

impl ReverseGeocodingApi {
    /// See [`crate::api::ReverseGeocodingApi::reverse_geocode`].
    pub fn reverse_geocode(
        &self,
        latitude: f64,
        longitude: f64,
        locality_language: &str,
    ) -> Result<ReverseGeocodeResponse> {
        self.runtime.handle().block_on(self.inner.reverse_geocode(
            latitude,
            longitude,
            locality_language,
        ))
    }

    /// See [`crate::api::ReverseGeocodingApi::reverse_geocode_with_timezone`].
    pub fn reverse_geocode_with_timezone(
        &self,
        latitude: f64,
        longitude: f64,
        locality_language: &str,
    ) -> Result<ReverseGeocodeWithTimezoneResponse> {
        self.runtime
            .handle()
            .block_on(self.inner.reverse_geocode_with_timezone(
                latitude,
                longitude,
                locality_language,
            ))
    }

    /// See [`crate::api::ReverseGeocodingApi::get_timezone_by_location`].
    pub fn get_timezone_by_location(
        &self,
        latitude: f64,
        longitude: f64,
        utc_reference: Option<i64>,
    ) -> Result<TimezoneResponse> {
        self.runtime
            .handle()
            .block_on(
                self.inner
                    .get_timezone_by_location(latitude, longitude, utc_reference),
            )
    }
}
