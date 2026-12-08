//! Typed response models.
//!
//! Every field is [`Option`] so a missing or null JSON value stays absent.
//! Unknown fields are kept on the `extra` map of the object they appeared in.
//! Top-level responses also expose `raw()`.

#[macro_use]
mod macros;

mod common;
mod ip_geolocation;
mod network;
mod reverse_geocoding;
mod verification;

pub use common::*;
pub use ip_geolocation::*;
pub use network::*;
pub use reverse_geocoding::*;
pub use verification::*;

use std::collections::HashMap;

/// Map of JSON fields this crate does not model on an object.
pub type Map = HashMap<String, serde_json::Value>;

pub(crate) fn map_is_empty(map: &Map) -> bool {
    map.is_empty()
}

pub(crate) trait AttachRaw: Sized {
    fn attach_raw(&mut self, raw: serde_json::Value);
}
