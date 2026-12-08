use super::{Country, HazardReport, Location, Network};
use serde::{Deserialize, Serialize};

response! {
    /// IP geolocation for one address.
    pub struct IpGeolocationResponse {
        ip: String,
        locality_language_requested: String,
        is_reachable_globally: bool,
        country: Country,
        location: Location,
        last_updated: String,
        network: Network,
    }
}

response! {
    /// IP geolocation plus the confidence area.
    pub struct IpGeolocationWithConfidenceAreaResponse {
        ip: String,
        locality_language_requested: String,
        is_reachable_globally: bool,
        country: Country,
        location: Location,
        last_updated: String,
        network: Network,
        confidence: String,
        confidence_area: Vec<super::GeoPoint>,
        deployment_extent_km: i64,
    }
}

response! {
    /// IP geolocation, confidence area and hazard report.
    pub struct IpGeolocationFullResponse {
        ip: String,
        locality_language_requested: String,
        is_reachable_globally: bool,
        country: Country,
        location: Location,
        last_updated: String,
        network: Network,
        confidence: String,
        confidence_area: Vec<super::GeoPoint>,
        security_threat: String,
        deployment_extent_km: i64,
        hazard_report: HazardReport,
    }
}

response! {
    /// Country resolved from an IP address.
    pub struct CountryByIpResponse {
        ip: String,
        locality_language_requested: String,
        is_reachable_globally: bool,
        country: Country,
        last_updated: String,
    }
}

response! {
    /// Parsed user-agent string.
    pub struct UserAgentResponse {
        device: String,
        os: String,
        user_agent: String,
        family: String,
        version_major: String,
        version_minor: String,
        version_patch: String,
        is_spider: bool,
        is_mobile: bool,
        user_agent_display: String,
    }
}

response! {
    /// Coarse risk band for an IP address.
    pub struct UserRisk {
        risk: String,
        description: String,
    }
}
