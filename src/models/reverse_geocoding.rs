use super::{Fips, LocalityInfo, TimezoneResponse};
use serde::{Deserialize, Serialize};

response! {
    /// City-level reverse geocode.
    pub struct ReverseGeocodeResponse {
        latitude: f64,
        longitude: f64,
        locality_language_requested: String,
        continent: String,
        continent_code: String,
        country_name: String,
        country_code: String,
        principal_subdivision: String,
        principal_subdivision_code: String,
        city: String,
        locality: String,
        postcode: String,
        plus_code: String,
        fips: Fips,
        csd_code: String,
        locality_info: LocalityInfo,
    }
}

response! {
    /// Reverse geocode plus the time zone at those coordinates.
    pub struct ReverseGeocodeWithTimezoneResponse {
        latitude: f64,
        longitude: f64,
        locality_language_requested: String,
        continent: String,
        continent_code: String,
        country_name: String,
        country_code: String,
        principal_subdivision: String,
        principal_subdivision_code: String,
        city: String,
        locality: String,
        postcode: String,
        plus_code: String,
        fips: Fips,
        csd_code: String,
        locality_info: LocalityInfo,
        time_zone: TimezoneResponse,
    }
}
