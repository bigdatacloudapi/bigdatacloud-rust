//! Reverse geocoding sample.
//! Run: `BIGDATACLOUD_API_KEY=... cargo run --example reverse_geocoding`

use bigdatacloud::{Client, EXAMPLE_LATITUDE, EXAMPLE_LONGITUDE};

#[tokio::main(flavor = "current_thread")]
async fn main() -> bigdatacloud::Result<()> {
    let client = Client::from_environment()?;
    let reverse = &client.reverse_geocoding;

    let place = reverse
        .reverse_geocode(EXAMPLE_LATITUDE, EXAMPLE_LONGITUDE, "en")
        .await?;
    println!(
        "{}, {}",
        place.city.as_deref().unwrap_or(""),
        place.country_name.as_deref().unwrap_or("")
    );

    let place = reverse
        .reverse_geocode_with_timezone(EXAMPLE_LATITUDE, EXAMPLE_LONGITUDE, "en")
        .await?;
    println!(
        "zone {}",
        place
            .time_zone
            .as_ref()
            .and_then(|zone| zone.iana_time_id.as_deref())
            .unwrap_or("")
    );

    let zone = reverse
        .get_timezone_by_location(EXAMPLE_LATITUDE, EXAMPLE_LONGITUDE, None)
        .await?;
    println!("offset {}", zone.utc_offset.as_deref().unwrap_or(""));
    Ok(())
}
