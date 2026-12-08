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
use std::sync::OnceLock;

/// Map of JSON fields this crate does not model on an object.
pub type Map = HashMap<String, serde_json::Value>;

pub(crate) fn map_is_empty(map: &Map) -> bool {
    map.is_empty()
}

pub(crate) fn matches_field(key: &str, snake: &str, rename: Option<&str>) -> bool {
    match rename {
        Some(name) => key == name,
        None => key == camel_case(snake),
    }
}

fn camel_case(snake: &str) -> String {
    let mut out = String::new();
    let mut capitalise = false;
    for ch in snake.chars() {
        if ch == '_' {
            capitalise = true;
            continue;
        }
        if capitalise {
            out.extend(ch.to_uppercase());
            capitalise = false;
        } else {
            out.push(ch);
        }
    }
    out
}

pub(crate) fn empty_raw() -> &'static serde_json::value::RawValue {
    static EMPTY: OnceLock<Box<serde_json::value::RawValue>> = OnceLock::new();
    EMPTY
        .get_or_init(|| {
            serde_json::value::RawValue::from_string("null".to_string()).expect("null is JSON")
        })
        .as_ref()
}

pub(crate) trait AttachRaw: Sized {
    fn attach_raw(&mut self, raw: Box<serde_json::value::RawValue>);
}
