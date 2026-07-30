use crate::error::{Error, Result};
use reqwest::blocking::Client;
use serde::de::DeserializeOwned;
use std::collections::HashMap;
use std::time::Duration;

const BASE_URL: &str = "https://api-bdc.net/data/";
const TIMEOUT_SECS: u64 = 30;

/// SDK version. Bump alongside Cargo.toml when releasing.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Extracts the API's own `description` field from an error payload.
/// BigDataCloud REST errors are shaped `{"status":403,"description":"..."}`.
fn describe_error(body: &str) -> Option<String> {
    if body.is_empty() {
        return None;
    }
    // Non-JSON error body — caller falls back to the generic message.
    let parsed: serde_json::Value = serde_json::from_str(body).ok()?;
    parsed
        .get("description")?
        .as_str()
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
}

/// Lightweight reqwest wrapper. Clone-safe — shares the underlying connection pool.
#[derive(Clone)]
pub struct HttpClient {
    api_key: String,
    client: Client,
}

impl HttpClient {
    pub fn new(api_key: String) -> Self {
        // User-Agent identifying official SDK traffic to BigDataCloud,
        // e.g. "bigdatacloud-rust/1.0.1 (reqwest)".
        let user_agent = format!("bigdatacloud-rust/{} (reqwest)", VERSION);
        let client = Client::builder()
            .timeout(Duration::from_secs(TIMEOUT_SECS))
            .user_agent(user_agent)
            .build()
            .expect("Failed to build HTTP client");
        Self { api_key, client }
    }

    pub fn get<T: DeserializeOwned>(
        &self,
        endpoint: &str,
        mut params: HashMap<String, String>,
    ) -> Result<T> {
        params.insert("key".to_string(), self.api_key.clone());
        // Remove empty values
        params.retain(|_, v| !v.is_empty());

        let url = format!("{}{}", BASE_URL, endpoint);
        let response = self.client.get(&url).query(&params).send()?;

        let status = response.status();
        if !status.is_success() {
            let body = response.text().unwrap_or_default();
            let description = describe_error(&body);
            return Err(Error::Api {
                status_code: status.as_u16(),
                endpoint: endpoint.to_string(),
                body,
                description,
            });
        }

        Ok(response.json::<T>()?)
    }
}
