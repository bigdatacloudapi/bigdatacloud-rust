use crate::error::{scrub, Error, Result};
use crate::models::AttachRaw;
use crate::query::Query;
use reqwest::header::{ACCEPT, USER_AGENT};
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::fmt;
use std::time::Duration;

pub(crate) const DEFAULT_BASE_URL: &str = "https://api-bdc.net";
pub(crate) const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);
pub(crate) const DEFAULT_MAX_RETRIES: u32 = 2;

fn user_agent() -> String {
    format!(
        "bigdatacloud-rust/{} (rustc {})",
        env!("CARGO_PKG_VERSION"),
        env!("BIGDATACLOUD_RUSTC_VERSION")
    )
}

/// Low-level transport. The API key stays in memory and is attached as a header.
#[derive(Clone)]
pub(crate) struct HttpClient {
    base_url: String,
    api_key: String,
    max_retries: u32,
    user_agent: String,
    http: reqwest::Client,
}

impl fmt::Debug for HttpClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HttpClient")
            .field("base_url", &self.base_url)
            .field("max_retries", &self.max_retries)
            .field("user_agent", &self.user_agent)
            .finish_non_exhaustive()
    }
}

impl HttpClient {
    pub(crate) fn new(
        api_key: String,
        base_url: String,
        timeout: Duration,
        max_retries: u32,
        http: Option<reqwest::Client>,
    ) -> Result<Self> {
        let user_agent = user_agent();
        let http = match http {
            Some(http) => http,
            None => reqwest::Client::builder()
                .timeout(timeout)
                .user_agent(user_agent.clone())
                .build()
                .map_err(|err| {
                    Error::configuration(format!(
                        "could not build the HTTP client: {}",
                        scrub(&err.to_string(), &api_key)
                    ))
                })?,
        };
        Ok(Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            api_key,
            max_retries,
            user_agent,
            http,
        })
    }

    pub(crate) fn base_url(&self) -> &str {
        &self.base_url
    }

    pub(crate) async fn get_json<T>(&self, path: &str, query: &Query) -> Result<T>
    where
        T: DeserializeOwned + AttachRaw,
    {
        let (status, body) = self.execute(path, query.pairs()).await?;
        if !(200..300).contains(&status) {
            return Err(Error::from_response(path, status, body));
        }
        decode_body(path, status, &body)
    }

    pub(crate) async fn get_value(&self, path: &str, pairs: &[(String, String)]) -> Result<Value> {
        let (status, body) = self.execute(path, pairs).await?;
        if !(200..300).contains(&status) {
            return Err(Error::from_response(path, status, body));
        }
        serde_json::from_str(&body)
            .map_err(|err| Error::decode(path, status, body, err.to_string(), Some(Box::new(err))))
    }

    async fn execute(&self, path: &str, pairs: &[(String, String)]) -> Result<(u16, String)> {
        let mut attempt = 0u32;
        loop {
            match self.send_once(path, pairs).await {
                Ok(response) => {
                    let status = response.status().as_u16();
                    match response.text().await {
                        Ok(body) => {
                            let body = scrub(&body, &self.api_key);
                            if retryable_status(status) && attempt < self.max_retries {
                                sleep_backoff(attempt).await;
                                attempt += 1;
                                continue;
                            }
                            return Ok((status, body));
                        }
                        Err(err) if attempt < self.max_retries => {
                            sleep_backoff(attempt).await;
                            attempt += 1;
                            let _ = err;
                        }
                        Err(err) => return Err(self.network_error(path, err)),
                    }
                }
                Err(err) if !err.is_builder() && attempt < self.max_retries => {
                    sleep_backoff(attempt).await;
                    attempt += 1;
                }
                Err(err) if err.is_builder() => {
                    return Err(Error::configuration(scrub(&err.to_string(), &self.api_key)));
                }
                Err(err) => return Err(self.network_error(path, err)),
            }
        }
    }

    async fn send_once(
        &self,
        path: &str,
        pairs: &[(String, String)],
    ) -> std::result::Result<reqwest::Response, reqwest::Error> {
        self.http
            .get(self.url(path))
            .header("x-bdc-key", &self.api_key)
            .header(ACCEPT, "application/json")
            .header(USER_AGENT, &self.user_agent)
            .query(pairs)
            .send()
            .await
    }

    fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base_url)
    }

    fn network_error(&self, path: &str, err: reqwest::Error) -> Error {
        let raw = err.to_string();
        let message = scrub(&raw, &self.api_key);
        let source = if raw.contains(&self.api_key) {
            None
        } else {
            Some(Box::new(err) as Box<dyn std::error::Error + Send + Sync>)
        };
        Error::network(path, message, source)
    }
}

fn decode_body<T>(path: &str, status: u16, body: &str) -> Result<T>
where
    T: DeserializeOwned + AttachRaw,
{
    let value: Value = serde_json::from_str(body).map_err(|err| {
        Error::decode(
            path,
            status,
            body.to_string(),
            err.to_string(),
            Some(Box::new(err)),
        )
    })?;
    let mut typed: T = serde::Deserialize::deserialize(&value).map_err(|err| {
        Error::decode(
            path,
            status,
            body.to_string(),
            err.to_string(),
            Some(Box::new(err)),
        )
    })?;
    typed.attach_raw(value);
    Ok(typed)
}

fn retryable_status(status: u16) -> bool {
    matches!(status, 500 | 502 | 503 | 504)
}

async fn sleep_backoff(attempt: u32) -> () {
    tokio::time::sleep(backoff(attempt)).await;
}

fn backoff(attempt: u32) -> Duration {
    let shift = attempt.min(5);
    let base_ms = 200u64.saturating_mul(1u64 << shift);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.subsec_nanos())
        .unwrap_or(0);
    let jitter_ms = u64::from(nanos % 150);
    Duration::from_millis(base_ms + jitter_ms)
}

/// Restrict an escape-hatch path to `/data/`.
pub(crate) fn data_path(path: &str) -> Result<String> {
    let path = path.trim();
    if path.contains('?') || path.contains('#') {
        return Err(Error::configuration(
            "request path must not include a query string; pass parameters separately",
        ));
    }
    let with_slash = if path.starts_with("/data/") {
        path.to_string()
    } else if path.starts_with("data/") {
        format!("/{path}")
    } else {
        return Err(Error::configuration(
            "request() only accepts paths under /data/",
        ));
    };
    if with_slash
        .split('/')
        .any(|segment| segment == "." || segment == "..")
    {
        return Err(Error::configuration(
            "request path must not contain . or .. segments",
        ));
    }
    Ok(with_slash)
}
