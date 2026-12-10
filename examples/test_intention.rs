use laravel_paymob::{BillingData, CreateIntentionRequest, PaymobClient, Region};
use serde_json::json;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let secret_key = std::env::var("PAYMOB_SECRET_KEY")?;
    let public_key = std::env::var("PAYMOB_PUBLIC_KEY")?;
    let integration_id: u64 = std::env::var("PAYMOB_INTEGRATION_ID")?.parse()?;

    let client = PaymobClient::new(secret_key, public_key, Region::Egypt);

    let intention = client
        .create_intention(&CreateIntentionRequest {
            amount: 10000, // 100.00 EGP in piastres
            currency: "EGP".into(),
            payment_methods: vec![json!(integration_id)],
            billing_data: BillingData::minimal(
                "Youssef",
                "Hakim",
                "test@example.com",
                "+201010101010",
            ),
            items: vec![],
            special_reference: Some("test-order-001".into()),
            notification_url: None,
            redirection_url: None,
            expiration: None,
        })
        .await?;

    println!("Intention ID: {}", intention.id);
    println!(
        "Checkout URL:\n{}",
        client.unified_checkout_url(&intention.client_secret)
    );
    Ok(())
}
