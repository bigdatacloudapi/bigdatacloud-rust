//! Live calls. Skipped unless `BIGDATACLOUD_API_KEY` is set.
//! These prove header authentication against the production API.

use bigdatacloud::{Client, EXAMPLE_ASN, EXAMPLE_IP, EXAMPLE_LATITUDE, EXAMPLE_LONGITUDE};

fn live_client() -> Option<Client> {
    let key = std::env::var("BIGDATACLOUD_API_KEY").ok()?;
    if key.trim().is_empty() {
        return None;
    }
    match Client::new(key) {
        Ok(client) => Some(client),
        Err(err) => {
            eprintln!("skipped: could not build a live client: {err}");
            None
        }
    }
}

#[tokio::test(flavor = "current_thread")]
async fn live_ip_geolocation_hazard_reverse_asn_and_country() {
    let Some(client) = live_client() else {
        eprintln!("skipped: set BIGDATACLOUD_API_KEY to run live tests");
        return;
    };

    let geo = client
        .ip_geolocation
        .get(Some(EXAMPLE_IP), "en")
        .await
        .expect("ip-geolocation");
    assert_eq!(geo.ip.as_deref(), Some(EXAMPLE_IP));
    assert!(geo
        .country
        .as_ref()
        .and_then(|country| country.name.as_ref())
        .is_some());

    let full = client
        .ip_geolocation
        .get_full(Some(EXAMPLE_IP), "en")
        .await
        .expect("ip-geolocation-full");
    let anycast = full
        .hazard_report
        .as_ref()
        .and_then(|report| report.is_anycast);
    eprintln!("live hazardReport.isAnycast for {EXAMPLE_IP}: {anycast:?}");

    let hazard = client
        .ip_geolocation
        .get_hazard_report(Some(EXAMPLE_IP))
        .await
        .expect("hazard-report");
    let raw: serde_json::Value = serde_json::from_str(hazard.raw().get()).expect("raw json");
    assert!(raw.is_object());
    eprintln!(
        "live hazard-report isAnycast for {EXAMPLE_IP}: {:?}",
        hazard.is_anycast
    );

    let place = client
        .reverse_geocoding
        .reverse_geocode(EXAMPLE_LATITUDE, EXAMPLE_LONGITUDE, "en")
        .await
        .expect("reverse-geocode");
    assert!(place.country_code.is_some() || place.country_name.is_some());

    let asn = client
        .ip_geolocation
        .get_asn_info(EXAMPLE_ASN, "en")
        .await
        .expect("asn-info");
    assert!(asn.asn.is_some());

    let country = client
        .ip_geolocation
        .get_country_info("AU", "en")
        .await
        .expect("country-info");
    assert_eq!(country.iso_alpha2.as_deref(), Some("AU"));
}
