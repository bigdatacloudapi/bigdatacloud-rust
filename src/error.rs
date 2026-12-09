use std::fmt;

/// Stable class of a [`Error`].
///
/// Match on this instead of the display text. The display text is for people;
/// `kind` is the contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ErrorKind {
    /// No API key, or an argument rejected before a request was sent.
    Configuration,
    /// HTTP 403 with the generic access-denied sentence for a missing, invalid, blacklisted or not-entitled key.
    InvalidKey,
    /// HTTP 403 whose description contains both "monthly" and "reached".
    QuotaExceeded,
    /// Any other HTTP 403.
    AccessDenied,
    /// HTTP 404.
    NotFound,
    /// Any HTTP 4xx other than 403 and 404, including 400, 401, 405, 406, 408 and 429.
    ///
    /// 429 is not retried.
    InvalidRequest,
    /// HTTP 5xx after retries, an unexpected redirect, or a 2xx body that is empty, `null`, or not the JSON this method expects.
    Server,
    /// Connection failure or timeout.
    Network,
}

impl fmt::Display for ErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            ErrorKind::Configuration => "Configuration",
            ErrorKind::InvalidKey => "InvalidKey",
            ErrorKind::QuotaExceeded => "QuotaExceeded",
            ErrorKind::AccessDenied => "AccessDenied",
            ErrorKind::NotFound => "NotFound",
            ErrorKind::InvalidRequest => "InvalidRequest",
            ErrorKind::Server => "Server",
            ErrorKind::Network => "Network",
        })
    }
}

/// Error returned by the client.
///
/// The API key is never included in [`fmt::Display`], [`fmt::Debug`],
/// [`Error::body`], [`Error::description`] or [`std::error::Error::source`].
/// Where the key would have appeared, the text says `[redacted]`.
#[derive(Debug)]
pub struct Error {
    kind: ErrorKind,
    message: String,
    status: Option<u16>,
    description: Option<String>,
    endpoint: String,
    body: String,
    source: Option<Box<dyn std::error::Error + Send + Sync>>,
    timeout: bool,
}

impl Error {
    pub(crate) fn configuration(message: impl Into<String>) -> Self {
        Self {
            kind: ErrorKind::Configuration,
            message: message.into(),
            status: None,
            description: None,
            endpoint: String::new(),
            body: String::new(),
            source: None,
            timeout: false,
        }
    }

    pub(crate) fn network(
        endpoint: &str,
        message: impl Into<String>,
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
        timeout: bool,
    ) -> Self {
        Self {
            kind: ErrorKind::Network,
            message: message.into(),
            status: None,
            description: None,
            endpoint: endpoint.to_string(),
            body: String::new(),
            source,
            timeout,
        }
    }

    pub(crate) fn decode(
        endpoint: &str,
        status: u16,
        body: String,
        message: impl Into<String>,
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    ) -> Self {
        Self {
            kind: ErrorKind::Server,
            message: message.into(),
            status: Some(status),
            description: None,
            endpoint: endpoint.to_string(),
            body,
            source,
            timeout: false,
        }
    }

    pub(crate) fn redirect(endpoint: &str, status: u16, body: String) -> Self {
        Self {
            kind: ErrorKind::Server,
            message: "unexpected redirect".to_string(),
            status: Some(status),
            description: None,
            endpoint: endpoint.to_string(),
            body,
            source: None,
            timeout: false,
        }
    }

    pub(crate) fn from_response(endpoint: &str, status: u16, body: String) -> Self {
        let description = response_description(&body);
        let kind = kind_for_status(status, description.as_deref().unwrap_or(""));
        let message = description.clone().unwrap_or_else(|| match kind {
            ErrorKind::NotFound => "no valid entry for the request".to_string(),
            ErrorKind::InvalidRequest => "the request was rejected".to_string(),
            ErrorKind::Server => "the server returned an error".to_string(),
            _ => "the request was denied".to_string(),
        });
        Self {
            kind,
            message,
            status: Some(status),
            description,
            endpoint: endpoint.to_string(),
            body,
            source: None,
            timeout: false,
        }
    }

    /// Stable error class.
    pub fn kind(&self) -> ErrorKind {
        self.kind
    }

    /// True when the failure was a timeout, including a stall while reading the body.
    pub fn is_timeout(&self) -> bool {
        self.timeout
    }

    /// HTTP status, when the failure came from a response.
    pub fn status(&self) -> Option<u16> {
        self.status
    }

    /// Server `description` field, when the body was JSON and included one.
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// Request path, such as `/data/ip-geolocation`. Empty for configuration errors.
    pub fn endpoint(&self) -> &str {
        &self.endpoint
    }

    /// Response body with the API key removed. Empty when no response was received.
    pub fn body(&self) -> &str {
        &self.body
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            ErrorKind::Configuration => {
                write!(f, "BigDataCloud configuration error: {}", self.message)
            }
            ErrorKind::Network => {
                if self.endpoint.is_empty() {
                    write!(f, "BigDataCloud network error: {}", self.message)
                } else {
                    write!(
                        f,
                        "BigDataCloud network error calling {}: {}",
                        self.endpoint, self.message
                    )
                }
            }
            _ => match (&self.status, &self.description) {
                (Some(status), Some(description)) => write!(
                    f,
                    "BigDataCloud API error {status} ({}) on {}: {description}",
                    self.kind, self.endpoint
                ),
                (Some(status), None) => write!(
                    f,
                    "BigDataCloud API error {status} ({}) on {}: {}",
                    self.kind, self.endpoint, self.message
                ),
                (None, _) => write!(
                    f,
                    "BigDataCloud API error ({}): {}",
                    self.kind, self.message
                ),
            },
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.source
            .as_ref()
            .map(|err| err.as_ref() as &(dyn std::error::Error + 'static))
    }
}

pub type Result<T> = std::result::Result<T, Error>;

/// Classify an HTTP status using the response description.
///
/// 403 is special. A description that contains both "monthly" and "reached"
/// is the spent monthly allowance ([`ErrorKind::QuotaExceeded`]). The generic
/// sentence "access denied or your quota limit has been exceeded" is an
/// invalid, missing, blacklisted or not-entitled key ([`ErrorKind::InvalidKey`]).
/// The word "quota" on its own is not enough. Every other 403 is
/// [`ErrorKind::AccessDenied`].
pub(crate) fn kind_for_status(status: u16, description: &str) -> ErrorKind {
    match status {
        400 | 401 | 405 => ErrorKind::InvalidRequest,
        403 => classify_forbidden(description),
        404 => ErrorKind::NotFound,
        500 | 502 | 503 | 504 => ErrorKind::Server,
        status if (500..600).contains(&status) => ErrorKind::Server,
        status if (400..500).contains(&status) => ErrorKind::InvalidRequest,
        _ => ErrorKind::Server,
    }
}

fn classify_forbidden(description: &str) -> ErrorKind {
    let text = description.to_ascii_lowercase();
    if text.contains("monthly") && text.contains("reached") {
        return ErrorKind::QuotaExceeded;
    }
    if text.contains("access denied or your quota limit has been exceeded") {
        return ErrorKind::InvalidKey;
    }
    ErrorKind::AccessDenied
}

fn response_description(body: &str) -> Option<String> {
    let parsed: serde_json::Value = serde_json::from_str(body).ok()?;
    parsed
        .get("description")?
        .as_str()
        .filter(|text| !text.is_empty())
        .map(str::to_string)
}

pub(crate) fn scrub<'a>(text: &'a str, secret: &str) -> std::borrow::Cow<'a, str> {
    if secret.is_empty() || !text.contains(secret) {
        return std::borrow::Cow::Borrowed(text);
    }
    std::borrow::Cow::Owned(text.replace(secret, "[redacted]"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forbidden_classification_follows_the_description() {
        assert_eq!(
            kind_for_status(403, "access denied or your quota limit has been exceeded"),
            ErrorKind::InvalidKey
        );
        assert_eq!(
            kind_for_status(
                403,
                "the maximum allowed amount of monthly api requests has been reached. please try again after Thu, 01 Jan 2027 00:00:00 GMT"
            ),
            ErrorKind::QuotaExceeded
        );
        assert_eq!(
            kind_for_status(403, "quota exceeded"),
            ErrorKind::AccessDenied
        );
        assert_eq!(
            kind_for_status(403, "monthly limit exceeded"),
            ErrorKind::AccessDenied
        );
        assert_eq!(
            kind_for_status(403, "the monthly quota has been reached"),
            ErrorKind::QuotaExceeded
        );
        assert_eq!(
            kind_for_status(403, "invalid api key"),
            ErrorKind::AccessDenied
        );
        assert_eq!(
            kind_for_status(403, "Unauthorised"),
            ErrorKind::AccessDenied
        );
        assert_eq!(
            kind_for_status(403, "access denied"),
            ErrorKind::AccessDenied
        );
        assert_eq!(kind_for_status(403, "forbidden"), ErrorKind::AccessDenied);
        assert_eq!(kind_for_status(403, ""), ErrorKind::AccessDenied);
        assert_eq!(kind_for_status(404, "missing"), ErrorKind::NotFound);
        assert_eq!(kind_for_status(400, "bad"), ErrorKind::InvalidRequest);
        assert_eq!(
            kind_for_status(401, "invalid coordinates"),
            ErrorKind::InvalidRequest
        );
        assert_eq!(
            kind_for_status(405, "IP address is not valid"),
            ErrorKind::InvalidRequest
        );
        assert_eq!(kind_for_status(500, "retry"), ErrorKind::Server);
        assert_eq!(kind_for_status(502, ""), ErrorKind::Server);
        assert_eq!(kind_for_status(503, ""), ErrorKind::Server);
        assert_eq!(kind_for_status(504, ""), ErrorKind::Server);
    }

    #[test]
    fn scrub_replaces_the_whole_key() {
        assert_eq!(
            scrub("token secret-value leaked", "secret-value").as_ref(),
            "token [redacted] leaked"
        );
        assert_eq!(
            scrub("short abcd here", "abcd").as_ref(),
            "short [redacted] here"
        );
        assert!(!scrub("see secret-value", "secret-value").contains("secret-value"));
        assert!(matches!(
            scrub("nothing to hide", "secret"),
            std::borrow::Cow::Borrowed(_)
        ));
    }

    #[test]
    fn display_uses_description_and_hides_the_body() {
        let err = Error::from_response(
            "/data/ip-geolocation",
            403,
            r#"{"status":403,"description":"access denied or your quota limit has been exceeded"}"#
                .to_string(),
        );
        let rendered = err.to_string();
        assert_eq!(err.kind(), ErrorKind::InvalidKey);
        assert!(rendered.contains("403"));
        assert!(rendered.contains("access denied or your quota limit has been exceeded"));
        assert!(rendered.contains("/data/ip-geolocation"));
        assert!(!rendered.contains("status"));
    }
}
