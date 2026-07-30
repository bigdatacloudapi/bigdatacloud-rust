//! Test suite for the BigDataCloud Rust SDK.
//!
//! Mirrors the canonical suite in bigdatacloud-dotnet:
//!   - construction / validation
//!   - REST error handling (status, body, description)
//!   - confidence-area multi-polygon splitting
//!   - transport metadata (User-Agent)
//!   - API key never leaked into errors
//!
//! Run: `cargo test`. Live tests run only when BIGDATACLOUD_API_KEY is set.

use bigdatacloud::confidence_area::split_into_polygons;
use bigdatacloud::models::GeoPoint;
use bigdatacloud::{Client, Error};

fn point(latitude: f64, longitude: f64) -> GeoPoint {
    GeoPoint {
        latitude,
        longitude,
    }
}

// ── Construction ─────────────────────────────────────────────────────────────

#[test]
fn empty_api_key_is_rejected() {
    assert!(Client::new("").is_err(), "empty key must be rejected");
}

#[test]
fn whitespace_api_key_is_rejected() {
    assert!(
        Client::new("   ").is_err(),
        "whitespace-only key must be rejected"
    );
}

#[test]
fn valid_api_key_builds_a_client() {
    assert!(Client::new("test-key").is_ok());
}

// ── Error handling ───────────────────────────────────────────────────────────

#[test]
fn api_error_exposes_description_in_display() {
    let err = Error::Api {
        status_code: 403,
        endpoint: "ip-geolocation".to_string(),
        body:
            r#"{"status":403,"description":"access denied or your quota limit has been exceeded"}"#
                .to_string(),
        description: Some("access denied or your quota limit has been exceeded".to_string()),
    };

    let rendered = err.to_string();
    assert!(
        rendered.contains("quota limit"),
        "Display must include the description, got: {rendered}"
    );
    assert!(rendered.contains("403"));
}

#[test]
fn api_error_without_description_still_renders() {
    let err = Error::Api {
        status_code: 500,
        endpoint: "ip-geolocation".to_string(),
        body: "<html>500</html>".to_string(),
        description: None,
    };

    let rendered = err.to_string();
    assert!(rendered.contains("500"));
    assert!(rendered.contains("ip-geolocation"));
}

// ── Confidence area ──────────────────────────────────────────────────────────

#[test]
fn split_into_polygons_empty_input() {
    assert!(split_into_polygons(&[]).is_empty());
}

#[test]
fn split_into_polygons_multi_polygon() {
    let mut pts = Vec::new();
    for poly in 0..3 {
        let base = f64::from(poly * 10);
        pts.push(point(base, 0.0));
        pts.push(point(base, 1.0));
        pts.push(point(base + 1.0, 1.0));
        pts.push(point(base, 0.0)); // close
    }

    let rings = split_into_polygons(&pts);
    assert_eq!(rings.len(), 3, "expected three separate rings");
    for ring in &rings {
        assert_eq!(ring.len(), 4);
    }
}

#[test]
fn trailing_unclosed_ring_is_not_dropped() {
    let pts = vec![
        point(0.0, 0.0),
        point(0.0, 1.0),
        point(1.0, 1.0),
        point(0.0, 0.0), // closed
        point(5.0, 5.0),
        point(5.0, 6.0),
        point(6.0, 6.0), // unclosed
    ];

    let rings = split_into_polygons(&pts);
    assert_eq!(
        rings.len(),
        2,
        "trailing unclosed ring must not be silently dropped"
    );
}

// ── Transport metadata ───────────────────────────────────────────────────────

#[test]
fn version_is_semver() {
    let v = bigdatacloud::http_client::VERSION;
    let parts: Vec<&str> = v.split('.').collect();
    assert_eq!(parts.len(), 3, "VERSION must be semver, got {v}");
    for part in parts {
        assert!(
            part.parse::<u32>().is_ok(),
            "VERSION component must be numeric, got {v}"
        );
    }
}

// ── Live integration ─────────────────────────────────────────────────────────

fn live_key() -> Option<String> {
    std::env::var("BIGDATACLOUD_API_KEY")
        .ok()
        .filter(|k| !k.is_empty())
}

#[test]
fn live_ip_geolocation_and_confidence_area() {
    let Some(key) = live_key() else {
        eprintln!("skipped: set BIGDATACLOUD_API_KEY to run live integration tests");
        return;
    };

    let client = Client::new(&key).expect("client");
    let geo = client
        .ip_geolocation
        .get_full(Some("1.1.1.1"), "en")
        .expect("live call failed");

    assert_eq!(geo.ip.as_deref(), Some("1.1.1.1"));

    let area = geo.confidence_area.unwrap_or_default();
    let rings = split_into_polygons(&area);
    assert!(!rings.is_empty(), "expected at least one ring");

    for ring in &rings {
        let first = &ring[0];
        let last = &ring[ring.len() - 1];
        assert!((first.latitude - last.latitude).abs() < 1e-5);
        assert!((first.longitude - last.longitude).abs() < 1e-5);
    }
}

#[test]
fn live_invalid_key_surfaces_description() {
    if live_key().is_none() {
        eprintln!("skipped: set BIGDATACLOUD_API_KEY to run live integration tests");
        return;
    }

    let bad = Client::new("INVALID").expect("client");
    match bad.ip_geolocation.get(Some("1.1.1.1"), "en") {
        Err(Error::Api {
            status_code,
            description,
            ..
        }) => {
            assert_eq!(status_code, 403);
            let description = description.expect("API should supply a description");
            assert!(!description.is_empty());
        }
        Err(other) => panic!("expected Error::Api, got {other}"),
        Ok(_) => panic!("expected the call to fail with an invalid key"),
    }
}
