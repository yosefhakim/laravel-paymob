# laravel-paymob

[[https://img.shields.io/crates/v/laravel-paymob.svg]](https://crates.io/crates/laravel-paymob)
[[https://docs.rs/laravel-paymob/badge.svg]](https://docs.rs/laravel-paymob)
[[https://github.com/yosefhakim/laravel-paymob/actions/workflows/ci.yml/badge.svg]](https://github.com/yosefhakim/laravel-paymob/actions/workflows/ci.yml)
[[https://img.shields.io/badge/license-MIT-blue.svg]](LICENSE)

Paymob payment gateway integration (Intention API, Unified Checkout, and constant-time HMAC-SHA512 verification) for **Laravel Rust** and standalone Rust applications.

> **Disclaimer:** This is an independent, community-maintained open-source crate and is not officially affiliated with Paymob. Always test thoroughly in Paymob Sandbox mode before going live.

## Installation

Add `laravel-paymob` to your `Cargo.toml`:

```bash
cargo add laravel-paymob
```

Or for standalone Rust (without Laravel Rust):

```bash
cargo add laravel-paymob --no-default-features
```

## Configuration (`.env`)

```env
PAYMOB_SECRET_KEY=egy_sk_test_...
PAYMOB_PUBLIC_KEY=egy_pk_test_...
PAYMOB_HMAC_SECRET=your_hmac_secret
PAYMOB_REGION=egypt
```

Supported regions: `egypt`, `ksa`, `uae`, or a custom base URL.

## Quick Start (Laravel Rust)

Register `PaymobServiceProvider` in `src/app.rs`:

```rust
use laravel::Application;
use laravel_paymob::PaymobServiceProvider;

Application::configure()
    .with_providers(|providers| {
        providers.add(PaymobServiceProvider);
    });
```

Inject `PaymobClient` in any route handler:

```rust
use laravel::container::Inject;
use laravel::prelude::*;
use laravel_paymob::{BillingData, CreateIntentionRequest, PaymobClient};
use serde_json::json;

pub async fn checkout(paymob: Inject<PaymobClient>) -> laravel::Result<Redirect> {
    let intention = paymob
        .create_intention(&CreateIntentionRequest {
            amount: 10000, // 100.00 EGP in piastres
            currency: "EGP".into(),
            payment_methods: vec![json!(123456)],
            billing_data: BillingData::minimal("Youssef", "Hakim", "user@example.com", "+201010101010"),
            items: vec![],
            special_reference: Some("order-1001".into()),
            notification_url: Some("[https://example.com/webhooks/paymob](https://example.com/webhooks/paymob)".into()),
            redirection_url: Some("[https://example.com/payment/callback](https://example.com/payment/callback)".into()),
            expiration: None,
        })
        .await
        .map_err(|e| laravel::abort_with(502, e.to_string()))?;

    Ok(Redirect::to(paymob.unified_checkout_url(&intention.client_secret)))
}
```

## Verifying Webhook HMAC

```rust
use laravel_paymob::{TransactionCallbackObj, verify_transaction_hmac};

let is_valid = verify_transaction_hmac(&hmac_secret, &callback_obj, &received_hmac);
```

## License

MIT
