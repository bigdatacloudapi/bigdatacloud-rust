use crate::error::Result;
use crate::http_client::HttpClient;
use crate::models::{
    AsnInfoResponse, Country, CountryByIpResponse, HazardReport, IpGeolocationFullResponse,
    IpGeolocationResponse, IpGeolocationWithConfidenceAreaResponse, NetworkByIpResponse,
    TimezoneResponse, UserAgentResponse, UserRisk,
};
use crate::query::Query;
use crate::validate::required;

/// IP Geolocation package.
#[derive(Clone, Debug)]
pub struct IpGeolocationApi {
    http: HttpClient,
}

impl IpGeolocationApi {
    pub(crate) fn new(http: HttpClient) -> Self {
        Self { http }
    }

    /// Geolocation for an IP address.
    ///
    /// Pass `None` for `ip` to use the caller's address. An empty
    /// `locality_language` is omitted (the server defaults to `en`).
    pub async fn get(
        &self,
        ip: Option<&str>,
        locality_language: &str,
    ) -> Result<IpGeolocationResponse> {
        self.http
            .get_json("/data/ip-geolocation", &ip_language(ip, locality_language))
            .await
    }

    /// Geolocation including the confidence-area polygon.
    pub async fn get_with_confidence_area(
        &self,
        ip: Option<&str>,
        locality_language: &str,
    ) -> Result<IpGeolocationWithConfidenceAreaResponse> {
        self.http
            .get_json(
                "/data/ip-geolocation-with-confidence",
                &ip_language(ip, locality_language),
            )
            .await
    }

    /// Geolocation, confidence area and hazard report.
    pub async fn get_full(
        &self,
        ip: Option<&str>,
        locality_language: &str,
    ) -> Result<IpGeolocationFullResponse> {
        self.http
            .get_json(
                "/data/ip-geolocation-full",
                &ip_language(ip, locality_language),
            )
            .await
    }

    /// Country for an IP address.
    pub async fn get_country_by_ip(
        &self,
        ip: Option<&str>,
        locality_language: &str,
    ) -> Result<CountryByIpResponse> {
        self.http
            .get_json("/data/country-by-ip", &ip_language(ip, locality_language))
            .await
    }

    /// Country reference data for an ISO code.
    ///
    /// An empty `locality_language` is omitted.
    pub async fn get_country_info(&self, code: &str, locality_language: &str) -> Result<Country> {
        required(code, "code")?;
        let mut query = Query::new();
        query.push("code", code);
        query.text_or_omit("localityLanguage", locality_language);
        self.http.get_json("/data/country-info", &query).await
    }

    /// Hazard report for an IP address. Pass `None` to use the caller's address.
    pub async fn get_hazard_report(&self, ip: Option<&str>) -> Result<HazardReport> {
        self.http
            .get_json("/data/hazard-report", &ip_only(ip))
            .await
    }

    /// Risk band for an IP address. Pass `None` to use the caller's address.
    pub async fn get_user_risk(&self, ip: Option<&str>) -> Result<UserRisk> {
        self.http.get_json("/data/user-risk", &ip_only(ip)).await
    }

    /// Short ASN record. `asn` may be numeric (`14618`) or prefixed (`AS14618`).
    pub async fn get_asn_info(
        &self,
        asn: &str,
        locality_language: &str,
    ) -> Result<AsnInfoResponse> {
        required(asn, "asn")?;
        let mut query = Query::new();
        query.push("asn", asn);
        query.text_or_omit("localityLanguage", locality_language);
        self.http.get_json("/data/asn-info", &query).await
    }

    /// Network registration for an IP address.
    ///
    /// Pass `None` for `ip` to use the caller's address. An empty
    /// `locality_language` is omitted.
    pub async fn get_network_by_ip(
        &self,
        ip: Option<&str>,
        locality_language: &str,
    ) -> Result<NetworkByIpResponse> {
        self.http
            .get_json("/data/network-by-ip", &ip_language(ip, locality_language))
            .await
    }

    /// Time zone for an IANA id such as `Australia/Sydney`.
    ///
    /// `utc_reference` is a Unix timestamp. `None` omits it (the server uses `0`,
    /// meaning the current time).
    pub async fn get_timezone_by_iana_id(
        &self,
        time_zone_id: &str,
        utc_reference: Option<i64>,
    ) -> Result<TimezoneResponse> {
        required(time_zone_id, "timeZoneId")?;
        let mut query = Query::new();
        query.push("timeZoneId", time_zone_id);
        if let Some(reference) = utc_reference {
            query.number("utcReference", reference);
        }
        self.http.get_json("/data/timezone-info", &query).await
    }

    /// Time zone for an IP address.
    ///
    /// Pass `None` for `ip` to use the caller's address. `utc_reference` is a
    /// Unix timestamp; `None` omits it.
    pub async fn get_timezone_by_ip(
        &self,
        ip: Option<&str>,
        utc_reference: Option<i64>,
    ) -> Result<TimezoneResponse> {
        let mut query = ip_only(ip);
        if let Some(reference) = utc_reference {
            query.number("utcReference", reference);
        }
        self.http.get_json("/data/timezone-by-ip", &query).await
    }

    /// Parse a user-agent string.
    pub async fn parse_user_agent(&self, user_agent_raw: &str) -> Result<UserAgentResponse> {
        required(user_agent_raw, "userAgentRaw")?;
        let mut query = Query::new();
        query.push("userAgentRaw", user_agent_raw);
        self.http.get_json("/data/user-agent-info", &query).await
    }
}

fn ip_only(ip: Option<&str>) -> Query {
    let mut query = Query::new();
    query.text("ip", ip);
    query
}

fn ip_language(ip: Option<&str>, locality_language: &str) -> Query {
    let mut query = ip_only(ip);
    query.text_or_omit("localityLanguage", locality_language);
    query
}
