use crate::api::{IpGeolocationApi, NetworkEngineeringApi, ReverseGeocodingApi, VerificationApi};
use crate::error::{Error, Result};
use crate::http_client::{
    check_base_url, normalise_key, HttpClient, DEFAULT_BASE_URL, DEFAULT_MAX_RETRIES,
    DEFAULT_TIMEOUT,
};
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

    /// Start a builder.
    ///
    /// The key is trimmed. An empty key, or a key with a character outside
    /// printable ASCII (`0x21`–`0x7E`), fails before a request is sent. The
    /// error does not repeat the key.
    pub fn builder(api_key: impl Into<String>) -> Result<ClientBuilder> {
        Ok(ClientBuilder {
            api_key: normalise_key(api_key)?,
            base_url: DEFAULT_BASE_URL.to_string(),
            timeout: DEFAULT_TIMEOUT,
            max_retries: DEFAULT_MAX_RETRIES,
            http: None,
        })
    }
}

/// Configuration for [`Client`].
///
/// [`Debug`](fmt::Debug) prints the base URL, timeout and retry count. It does not print the API key.
pub struct ClientBuilder {
    api_key: String,
    base_url: String,
    timeout: Duration,
    max_retries: u32,
    http: Option<reqwest::Client>,
}

impl fmt::Debug for ClientBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ClientBuilder")
            .field("base_url", &self.base_url)
            .field("timeout", &self.timeout)
            .field("max_retries", &self.max_retries)
            .finish_non_exhaustive()
    }
}

impl ClientBuilder {
    /// Override the API origin. The default is `https://api-bdc.net`.
    ///
    /// `https` is required. `http` is accepted only for `localhost`, `127.0.0.1` and `[::1]`.
    /// [`Self::build`] checks this before any request is sent.
    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into();
        self
    }

    /// Timeout for one attempt, including reading the response body. The default is 30 seconds.
    ///
    /// Ignored when [`Self::http_client`] supplies the transport. That client's own timeout
    /// must cover the body as well.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Extra attempts after the first, used for network failures, timeouts and any HTTP 5xx.
    ///
    /// The default is 2, so a call makes 3 attempts in total. Backoff is exponential with jitter.
    /// 429 and every other 4xx are never retried.
    pub fn max_retries(mut self, max_retries: u32) -> Self {
        self.max_retries = max_retries;
        self
    }

    /// Use this transport instead of the default rustls client.
    ///
    /// Build it with [`reqwest::redirect::Policy::none`]. reqwest does not expose the
    /// redirect policy after the client is built, so this crate cannot check it. A client
    /// that follows redirects can send `x-bdc-key` to another host.
    ///
    /// The SDK still sets `x-bdc-key`, `Accept` and `User-Agent` on every request.
    /// Timeout and TLS follow the supplied client. The timeout must cover reading the body.
    /// This crate re-exports reqwest 0.13 and enables its `rustls` feature. That feature
    /// was named `rustls-tls` in reqwest 0.12. The crypto provider is aws-lc-rs.
    pub fn http_client(mut self, http: reqwest::Client) -> Self {
        self.http = Some(http);
        self
    }

    /// Build the client.
    ///
    /// Fails with [`crate::ErrorKind::Configuration`] when the base URL is not `https`,
    /// unless it is `http` on `localhost`, `127.0.0.1` or `[::1]`.
    pub fn build(self) -> Result<Client> {
        check_base_url(&self.base_url)?;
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
