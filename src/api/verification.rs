use crate::error::Result;
use crate::http_client::HttpClient;
use crate::models::{EmailVerificationResponse, PhoneValidationResponse};
use crate::query::Query;
use crate::validate::required;

/// Phone and email verification package.
#[derive(Clone, Debug)]
pub struct VerificationApi {
    http: HttpClient,
}

impl VerificationApi {
    pub(crate) fn new(http: HttpClient) -> Self {
        Self { http }
    }

    /// Validate a phone number in a country.
    ///
    /// `country_code` is an ISO 3166-1 alpha-2 code such as `us`. An empty
    /// `locality_language` is omitted (pass `None` to omit it).
    pub async fn validate_phone(
        &self,
        number: &str,
        country_code: &str,
        locality_language: Option<&str>,
    ) -> Result<PhoneValidationResponse> {
        required(number, "number")?;
        required(country_code, "countryCode")?;
        let mut query = Query::new();
        query.push("number", number);
        query.push("countryCode", country_code);
        query.text("localityLanguage", locality_language);
        self.http
            .get_json("/data/phone-number-validate", &query)
            .await
    }

    /// Validate a phone number, using an IP address for the country.
    ///
    /// Pass `None` for `ip` to use the caller's address. An empty
    /// `locality_language` is omitted.
    pub async fn validate_phone_by_ip(
        &self,
        number: &str,
        ip: Option<&str>,
        locality_language: Option<&str>,
    ) -> Result<PhoneValidationResponse> {
        required(number, "number")?;
        let mut query = Query::new();
        query.push("number", number);
        query.text("ip", ip);
        query.text("localityLanguage", locality_language);
        self.http
            .get_json("/data/phone-number-validate-by-ip", &query)
            .await
    }

    /// Check an email address.
    pub async fn verify_email(&self, email_address: &str) -> Result<EmailVerificationResponse> {
        required(email_address, "emailAddress")?;
        let mut query = Query::new();
        query.push("emailAddress", email_address);
        self.http.get_json("/data/email-verify", &query).await
    }
}
