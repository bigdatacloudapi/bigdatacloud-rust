//! Phone and email verification sample.
//! Run: `BIGDATACLOUD_API_KEY=... cargo run --example verification`

use bigdatacloud::{Client, EXAMPLE_EMAIL, EXAMPLE_IP, EXAMPLE_PHONE, EXAMPLE_PHONE_COUNTRY};

#[tokio::main(flavor = "current_thread")]
async fn main() -> bigdatacloud::Result<()> {
    let client = Client::from_environment()?;

    let phone = client
        .verification
        .validate_phone(EXAMPLE_PHONE, EXAMPLE_PHONE_COUNTRY, Some("en"))
        .await?;
    println!(
        "valid {:?} {}",
        phone.is_valid,
        phone.line_type.as_deref().unwrap_or("")
    );

    let phone = client
        .verification
        .validate_phone_by_ip(EXAMPLE_PHONE, Some(EXAMPLE_IP), None)
        .await?;
    println!("by ip {:?}", phone.is_valid);

    let email = client.verification.verify_email(EXAMPLE_EMAIL).await?;
    println!(
        "email valid {:?} disposable {:?}",
        email.is_valid, email.is_disposable
    );
    Ok(())
}
