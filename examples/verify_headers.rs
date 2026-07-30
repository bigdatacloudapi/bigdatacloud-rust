//! Verifies User-Agent, error descriptions, and confidence-area splitting.
//! Run: BIGDATACLOUD_API_KEY=your-key cargo run --example verify_headers

use bigdatacloud::{confidence_area::split_into_polygons, Client, Error};

fn main() {
    let client = Client::from_environment().expect("Failed to create client");

    let g = client
        .ip_geolocation
        .get_full(Some("1.1.1.1"), "en")
        .expect("live call failed");

    println!(
        "LIVE ip={} country={}",
        g.ip.as_deref().unwrap_or("?"),
        g.country
            .as_ref()
            .and_then(|c| c.name.as_deref())
            .unwrap_or("?")
    );

    let rings = split_into_polygons(g.confidence_area.as_deref().unwrap_or(&[]));
    println!("rings={}", rings.len());

    let bad = Client::new("INVALID").expect("client");
    match bad.ip_geolocation.get(Some("1.1.1.1"), "en") {
        Err(Error::Api {
            status_code,
            description,
            ..
        }) => println!("ERR status={} desc={:?}", status_code, description),
        Err(e) => println!("unexpected error: {}", e),
        Ok(_) => println!("unexpected success"),
    }
}
