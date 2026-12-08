use crate::error::{Error, Result};

pub(crate) fn required(value: &str, name: &str) -> Result<()> {
    if value.trim().is_empty() {
        Err(Error::configuration(format!("{name} must not be empty")))
    } else {
        Ok(())
    }
}

pub(crate) fn latitude(value: f64) -> Result<()> {
    if (-90.0..=90.0).contains(&value) {
        Ok(())
    } else {
        Err(Error::configuration(format!(
            "latitude {value} is outside the range -90 to 90"
        )))
    }
}

pub(crate) fn longitude(value: f64) -> Result<()> {
    if (-180.0..=180.0).contains(&value) {
        Ok(())
    } else {
        Err(Error::configuration(format!(
            "longitude {value} is outside the range -180 to 180"
        )))
    }
}

pub(crate) fn coordinates(latitude_value: f64, longitude_value: f64) -> Result<()> {
    latitude(latitude_value)?;
    longitude(longitude_value)
}

pub(crate) fn limit(value: u32, max: u32, name: &str) -> Result<()> {
    if value > max {
        Err(Error::configuration(format!(
            "{name} {value} exceeds the maximum of {max}"
        )))
    } else {
        Ok(())
    }
}
