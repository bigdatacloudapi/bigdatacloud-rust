use crate::error::{scrub, Error, Result};
use crate::models::AttachRaw;
use crate::query::Query;
use reqwest::header::{HeaderValue, ACCEPT, USER_AGENT};
use serde::de::DeserializeOwned;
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
    key_header: HeaderValue,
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
        let mut key_header = HeaderValue::from_str(&api_key).map_err(|_| {
            Error::configuration("API key must contain only printable ASCII characters")
        })?;
        key_header.set_sensitive(true);
        let http = match http {
            Some(http) => http,
            None => reqwest::Client::builder()
                .redirect(reqwest::redirect::Policy::none())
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
            key_header,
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
            return Err(Error::from_response(
                path,
                status,
                scrub(&body, &self.api_key).into_owned(),
            ));
        }
        decode_body(path, status, &body, &self.api_key)
    }

    async fn execute(&self, path: &str, pairs: &[(String, String)]) -> Result<(u16, String)> {
        let mut attempt = 0u32;
        loop {
            match self.send_once(path, pairs).await {
                Ok(response) => {
                    let status = response.status().as_u16();
                    match response.text().await {
                        Ok(body) => {
                            if (300..400).contains(&status) {
                                return Err(Error::redirect(
                                    path,
                                    status,
                                    scrub(&body, &self.api_key).into_owned(),
                                ));
                            }
                            if retryable_status(status) && attempt < self.max_retries {
                                sleep_backoff(attempt).await;
                                attempt += 1;
                                continue;
                            }
                            return Ok((status, body));
                        }
                        Err(_err) if attempt < self.max_retries => {
                            sleep_backoff(attempt).await;
                            attempt += 1;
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
            .header("x-bdc-key", &self.key_header)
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
        let timeout = err.is_timeout();
        let raw = err.to_string();
        let message = scrub(&raw, &self.api_key);
        let source = if error_contains_key(&err, &self.api_key) {
            None
        } else {
            Some(Box::new(err) as Box<dyn std::error::Error + Send + Sync>)
        };
        Error::network(path, message, source, timeout)
    }
}

fn error_contains_key(err: &dyn std::error::Error, key: &str) -> bool {
    if key.is_empty() {
        return false;
    }
    let mut current = Some(err);
    while let Some(item) = current {
        if item.to_string().contains(key) {
            return true;
        }
        current = item.source();
    }
    false
}

fn decode_body<T>(path: &str, status: u16, body: &str, api_key: &str) -> Result<T>
where
    T: DeserializeOwned + AttachRaw,
{
    let raw = match serde_json::value::RawValue::from_string(body.to_string()) {
        Ok(raw) => raw,
        Err(err) => return Err(decode_error(path, status, body, api_key, &err)),
    };
    let mut typed: T = match serde_json::from_str(raw.get()) {
        Ok(typed) => typed,
        Err(err) => return Err(decode_error(path, status, body, api_key, &err)),
    };
    typed.attach_raw(raw);
    Ok(typed)
}

fn decode_error(
    path: &str,
    status: u16,
    body: &str,
    api_key: &str,
    err: &serde_json::Error,
) -> Error {
    Error::decode(
        path,
        status,
        scrub(body, api_key).into_owned(),
        scrub(&err.to_string(), api_key),
        None,
    )
}

fn retryable_status(status: u16) -> bool {
    (500..600).contains(&status)
}

async fn sleep_backoff(attempt: u32) {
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

/// Trim the key and reject anything that is not printable ASCII.
pub(crate) fn normalise_key(raw: impl Into<String>) -> Result<String> {
    let key = raw.into();
    let key = key.trim();
    if key.is_empty() {
        return Err(Error::configuration("API key must not be empty"));
    }
    if !key.bytes().all(|byte| (0x21..=0x7e).contains(&byte)) {
        return Err(Error::configuration(
            "API key must contain only printable ASCII characters",
        ));
    }
    Ok(key.to_string())
}

/// `https` is required. `http` is allowed only for loopback hosts.
pub(crate) fn check_base_url(base_url: &str) -> Result<()> {
    let url = base_url.trim().trim_end_matches('/');
    if let Some(rest) = strip_prefix_ignore_ascii_case(url, "https://") {
        if host_of(rest).is_empty() {
            return Err(Error::configuration("base URL must include a host"));
        }
        return Ok(());
    }
    if let Some(rest) = strip_prefix_ignore_ascii_case(url, "http://") {
        let host = host_of(rest);
        if matches!(host, "localhost" | "127.0.0.1" | "[::1]") {
            return Ok(());
        }
    }
    Err(Error::configuration(
        "base URL must use https, or http on localhost, 127.0.0.1 or [::1]",
    ))
}

fn strip_prefix_ignore_ascii_case<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    if text.len() >= prefix.len() && text[..prefix.len()].eq_ignore_ascii_case(prefix) {
        Some(&text[prefix.len()..])
    } else {
        None
    }
}

fn host_of(rest: &str) -> &str {
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let hostport = authority.rsplit('@').next().unwrap_or(authority);
    if let Some(end) = hostport.find(']') {
        if hostport.starts_with('[') {
            return &hostport[..=end];
        }
    }
    hostport.split(':').next().unwrap_or(hostport)
}
