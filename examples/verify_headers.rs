//! Shows confidence-area splitting and a typed error for a rejected key.
//! Run: `BIGDATACLOUD_API_KEY=... cargo run --example verify_headers`

use bigdatacloud::confidence_area::split_into_polygons;
use bigdatacloud::{Client, EXAMPLE_IP};

#[tokio::main(flavor = "current_thread")]
async fn main() -> bigdatacloud::Result<()> {
    let client = Client::from_environment()?;
    let geo = client
        .ip_geolocation
        .get_full(Some(EXAMPLE_IP), "en")
        .await?;
    let rings = split_into_polygons(geo.confidence_area.as_deref().unwrap_or(&[]));
    println!(
        "ip {} rings {} anycast {:?}",
        geo.ip.as_deref().unwrap_or(""),
        rings.len(),
        geo.hazard_report
            .as_ref()
            .and_then(|report| report.is_anycast)
    );

    let rejected = Client::new("rejected-example")?;
    match rejected.ip_geolocation.get(Some(EXAMPLE_IP), "en").await {
        Ok(_) => println!("unexpected success"),
        Err(err) => println!("kind {} status {:?}", err.kind(), err.status()),
    }
    Ok(())
}
