use crate::models::GeoPoint;

/// Splits a flat confidence-area point list into closed polygon rings.
///
/// The `confidence_area` array may encode several polygons one after another.
/// Do not treat the whole list as a single ring.
///
/// # Example
/// ```no_run
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() -> bigdatacloud::Result<()> {
/// use bigdatacloud::confidence_area::split_into_polygons;
///
/// let client = bigdatacloud::Client::from_environment()?;
/// let geo = client
///     .ip_geolocation
///     .get_full(Some(bigdatacloud::EXAMPLE_IP), "en")
///     .await?;
/// let points = geo.confidence_area.as_deref().unwrap_or(&[]);
/// let polygons = split_into_polygons(points);
/// # let _ = polygons;
/// # Ok(())
/// # }
/// ```
pub fn split_into_polygons(points: &[GeoPoint]) -> Vec<Vec<GeoPoint>> {
    if points.is_empty() {
        return Vec::new();
    }

    let mut polygons: Vec<Vec<GeoPoint>> = Vec::new();
    let mut current: Vec<GeoPoint> = Vec::new();

    for point in points {
        if let Some(first) = current.first() {
            if same_point(first, point) {
                current.push(point.clone());
                if current.len() >= 4 {
                    polygons.push(current.clone());
                }
                current.clear();
                continue;
            }
        }
        current.push(point.clone());
    }

    if current.len() >= 3 {
        current.push(current[0].clone());
        polygons.push(current);
    }

    polygons
}

/// Returns `true` when the confidence area encodes more than one polygon.
pub fn is_multi_polygon(points: &[GeoPoint]) -> bool {
    split_into_polygons(points).len() > 1
}

fn same_point(left: &GeoPoint, right: &GeoPoint) -> bool {
    match (
        left.latitude,
        left.longitude,
        right.latitude,
        right.longitude,
    ) {
        (Some(left_lat), Some(left_lon), Some(right_lat), Some(right_lon)) => {
            (left_lat - right_lat).abs() < 1e-5 && (left_lon - right_lon).abs() < 1e-5
        }
        _ => false,
    }
}
