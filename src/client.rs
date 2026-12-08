use crate::api::{IpGeolocationApi, NetworkEngineeringApi, ReverseGeocodingApi, VerificationApi};
use crate::error::{Error, Result};
use crate::http_client::{
    data_path, HttpClient, DEFAULT_BASE_URL, DEFAULT_MAX_RETRIES, DEFAULT_TIMEOUT,
};
use crate::query::Query;
use reqwest::header::HeaderValue;
use serde_json::Value;
use std::env;
use std::fmt;
use std::time::Duration;

/// Official async client for the BigDataCloud APIs.
///
/// The client is cheap to clone: clones share the connection pool. The API key
/// is sent on the `x-bdc-key` header and is never written into a URL.
///
/// # Example
/// ```no_run
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() -> bigdatacloud::Result<()> {
/// let client = bigdatacloud::Client::from_environment()?;
/// let geo = client.ip_geolocation.get(Some(bigdatacloud::EXAMPLE_IP), "en").await?;
/// println!("{:?}", geo.country);
/// # Ok(())
/// # }
/// ```
#[derive(Clone)]
pub struct Client {
    http: HttpClient,
    /// IP Geolocation endpoints.
    pub ip_geolocation: IpGeolocationApi,
    /// Network Engineering endpoints.
    pub network_engineering: NetworkEngineeringApi,
    /// Phone and email verification endpoints.
    pub verification: VerificationApi,
    /// Reverse geocoding endpoints.
    pub reverse_geocoding: ReverseGeocodingApi,
}

impl fmt::Debug for Client {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Client")
            .field("base_url", &self.http.base_url())
            .finish_non_exhaustive()
    }
}

impl Client {
    /// Client for `api_key`, using the default base URL, 30 second timeout and 2 retries.
    pub fn new(api_key: impl Into<String>) -> Result<Self> {
        Self::builder(api_key)?.build()
    }

    /// Client reading `BIGDATACLOUD_API_KEY` from the environment.
    pub fn from_environment() -> Result<Self> {
        let api_key = env::var("BIGDATACLOUD_API_KEY").map_err(|_| {
            Error::configuration(
                "BIGDATACLOUD_API_KEY is not set. Export it before constructing the client.",
            )
        })?;
        Self::new(api_key)
    }

    /// Start a builder. Fails immediately when the key is empty or cannot be a header value.
    pub fn builder(api_key: impl Into<String>) -> Result<ClientBuilder> {
        let api_key = api_key.into();
        if api_key.trim().is_empty() {
            return Err(Error::configuration("API key must not be empty"));
        }
        if HeaderValue::from_str(&api_key).is_err() {
            return Err(Error::configuration(
                "API key contains characters that cannot be sent in the x-bdc-key header",
            ));
        }
        Ok(ClientBuilder {
            api_key,
            base_url: DEFAULT_BASE_URL.to_string(),
            timeout: DEFAULT_TIMEOUT,
            max_retries: DEFAULT_MAX_RETRIES,
            http: None,
        })
    }

    /// Low-level GET for a path under `/data/` that this crate does not model yet.
    ///
    /// Returns the parsed JSON object. Parameters are omitted when blank.
    /// A parameter named `key` is rejected so the secret cannot be placed in the query string.
    pub async fn request(&self, path: &str, params: &[(&str, &str)]) -> Result<Value> {
        let path = data_path(path)?;
        let mut query = Query::new();
        for (name, value) in params {
            if name.eq_ignore_ascii_case("key") {
                return Err(Error::configuration(
                    "pass the API key to Client::new; request() does not accept it as a parameter",
                ));
            }
            query.text(name, Some(value));
        }
        self.http.get_value(&path, query.pairs()).await
    }
}

/// Configuration for [`Client`].
///
/// Debug is intentionally not implemented: the builder holds the API key.
pub struct ClientBuilder {
    api_key: String,
    base_url: String,
    timeout: Duration,
    max_retries: u32,
    http: Option<reqwest::Client>,
}

impl ClientBuilder {
    /// Override the API origin. The default is `https://api-bdc.net`.
    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into();
        self
    }

    /// Whole-request timeout. The default is 30 seconds.
    ///
    /// Ignored when [`Self::http_client`] supplies the transport.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Extra attempts after the first, used only for network failures and HTTP 500, 502, 503 and 504.
    ///
    /// The default is 2. Backoff is exponential with jitter. 400, 403, 404 and 405 are never retried.
    pub fn max_retries(mut self, max_retries: u32) -> Self {
        self.max_retries = max_retries;
        self
    }

    /// Use this transport instead of the default rustls client.
    ///
    /// The SDK still sets `x-bdc-key`, `Accept` and `User-Agent` on every request.
    /// Timeout and TLS follow the supplied client.
    pub fn http_client(mut self, http: reqwest::Client) -> Self {
        self.http = Some(http);
        self
    }

    /// Build the client.
    pub fn build(self) -> Result<Client> {
        let http = HttpClient::new(
            self.api_key,
            self.base_url,
            self.timeout,
            self.max_retries,
            self.http,
        )?;
        Ok(Client {
            http: http.clone(),
            ip_geolocation: IpGeolocationApi::new(http.clone()),
            network_engineering: NetworkEngineeringApi::new(http.clone()),
            verification: VerificationApi::new(http.clone()),
            reverse_geocoding: ReverseGeocodingApi::new(http),
        })
    }
}
