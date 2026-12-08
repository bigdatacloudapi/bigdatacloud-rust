//! IP Geolocation sample.
//! Run: `BIGDATACLOUD_API_KEY=... cargo run --example ip_geolocation`

use bigdatacloud::confidence_area::split_into_polygons;
use bigdatacloud::{Client, EXAMPLE_ASN, EXAMPLE_IP, EXAMPLE_TIME_ZONE};

#[tokio::main(flavor = "current_thread")]
async fn main() -> bigdatacloud::Result<()> {
    let client = Client::from_environment()?;

    let geo = client.ip_geolocation.get(Some(EXAMPLE_IP), "en").await?;
    println!(
        "{}, {}",
        geo.location
            .as_ref()
            .and_then(|location| location.city.as_deref())
            .unwrap_or(""),
        geo.country
            .as_ref()
            .and_then(|country| country.name.as_deref())
            .unwrap_or("")
    );

    let area = client
        .ip_geolocation
        .get_with_confidence_area(Some(EXAMPLE_IP), "en")
        .await?;
    let points = area.confidence_area.as_deref().unwrap_or(&[]);
    println!(
        "confidence {} across {} polygon(s)",
        area.confidence.as_deref().unwrap_or(""),
        split_into_polygons(points).len()
    );

    let full = client
        .ip_geolocation
        .get_full(Some(EXAMPLE_IP), "en")
        .await?;
    let hazard = full.hazard_report.as_ref();
    println!("anycast: {:?}", hazard.and_then(|report| report.is_anycast));

    let country = client
        .ip_geolocation
        .get_country_by_ip(Some(EXAMPLE_IP), "en")
        .await?;
    println!(
        "country {}",
        country
            .country
            .as_ref()
            .and_then(|item| item.iso_alpha2.as_deref())
            .unwrap_or("")
    );

    let info = client.ip_geolocation.get_country_info("AU", "en").await?;
    println!("AU {}", info.name.as_deref().unwrap_or(""));

    let report = client
        .ip_geolocation
        .get_hazard_report(Some(EXAMPLE_IP))
        .await?;
    println!("tor: {:?}", report.is_known_as_tor_server);

    let risk = client
        .ip_geolocation
        .get_user_risk(Some(EXAMPLE_IP))
        .await?;
    println!("risk {}", risk.risk.as_deref().unwrap_or(""));

    let asn = client
        .ip_geolocation
        .get_asn_info(EXAMPLE_ASN, "en")
        .await?;
    println!("asn {}", asn.organisation.as_deref().unwrap_or(""));

    let network = client
        .ip_geolocation
        .get_network_by_ip(Some(EXAMPLE_IP), "en")
        .await?;
    println!("prefix {}", network.bgp_prefix.as_deref().unwrap_or(""));

    let zone = client
        .ip_geolocation
        .get_timezone_by_iana_id(EXAMPLE_TIME_ZONE, None)
        .await?;
    println!("zone {}", zone.iana_time_id.as_deref().unwrap_or(""));

    let zone = client
        .ip_geolocation
        .get_timezone_by_ip(Some(EXAMPLE_IP), None)
        .await?;
    println!("local {}", zone.local_time.as_deref().unwrap_or(""));

    let agent = client
        .ip_geolocation
        .parse_user_agent("Mozilla/5.0 (Macintosh; Intel Mac OS X 14_0) AppleWebKit/605.1.15")
        .await?;
    println!("browser {}", agent.user_agent.as_deref().unwrap_or(""));
    Ok(())
}
