use crate::error::Result;
use crate::http_client::HttpClient;
use crate::models::{ReverseGeocodeResponse, ReverseGeocodeWithTimezoneResponse, TimezoneResponse};
use crate::query::Query;
use crate::validate::coordinates;

/// Reverse Geocoding package.
#[derive(Clone, Debug)]
pub struct ReverseGeocodingApi {
    http: HttpClient,
}

impl ReverseGeocodingApi {
    pub(crate) fn new(http: HttpClient) -> Self {
        Self { http }
    }

    /// City-level place for a WGS84 coordinate.
    ///
    /// Latitude must be in -90 to 90 and longitude in -180 to 180.
    /// An empty `locality_language` is omitted.
    pub async fn reverse_geocode(
        &self,
        latitude: f64,
        longitude: f64,
        locality_language: &str,
    ) -> Result<ReverseGeocodeResponse> {
        self.http
            .get_json(
                "/data/reverse-geocode",
                &lat_lon(latitude, longitude, Some(locality_language), None)?,
            )
            .await
    }

    /// Place and time zone for a WGS84 coordinate.
    pub async fn reverse_geocode_with_timezone(
        &self,
        latitude: f64,
        longitude: f64,
        locality_language: &str,
    ) -> Result<ReverseGeocodeWithTimezoneResponse> {
        self.http
            .get_json(
                "/data/reverse-geocode-with-timezone",
                &lat_lon(latitude, longitude, Some(locality_language), None)?,
            )
            .await
    }

    /// Time zone at a WGS84 coordinate.
    ///
    /// `utc_reference` is a Unix timestamp. `None` omits it (the server uses `0`).
    pub async fn get_timezone_by_location(
        &self,
        latitude: f64,
        longitude: f64,
        utc_reference: Option<i64>,
    ) -> Result<TimezoneResponse> {
        self.http
            .get_json(
                "/data/timezone-by-location",
                &lat_lon(latitude, longitude, None, utc_reference)?,
            )
            .await
    }
}

fn lat_lon(
    latitude: f64,
    longitude: f64,
    locality_language: Option<&str>,
    utc_reference: Option<i64>,
) -> Result<Query> {
    coordinates(latitude, longitude)?;
    let mut query = Query::new();
    query.number("latitude", latitude);
    query.number("longitude", longitude);
    if let Some(language) = locality_language {
        query.text_or_omit("localityLanguage", language);
    }
    if let Some(reference) = utc_reference {
        query.number("utcReference", reference);
    }
    Ok(query)
}
