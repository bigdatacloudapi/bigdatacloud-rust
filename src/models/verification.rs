use super::Country;
use serde::{Deserialize, Serialize};

response! {
    /// Email address checks.
    pub struct EmailVerificationResponse {
        input_data: String,
        is_valid: bool,
        is_syntax_valid: bool,
        is_mail_server_defined: bool,
        is_known_spammer_domain: bool,
        is_disposable: bool,
    }
}

response! {
    /// Phone number validation.
    pub struct PhoneValidationResponse {
        is_valid: bool,
        e164_format: String,
        international_format: String,
        national_format: String,
        location: String,
        line_type: String,
        country: Country,
    }
}
