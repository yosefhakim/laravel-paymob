# laravel-paymob

[![Crates.io](https://img.shields.io/crates/v/laravel-paymob.svg)](https://crates.io/crates/laravel-paymob)
[![Docs.rs](https://docs.rs/laravel-paymob/badge.svg)](https://docs.rs/laravel-paymob)
[![CI](https://github.com/yosefhakim/laravel-paymob/actions/workflows/ci.yml/badge.svg)](https://github.com/yosefhakim/laravel-paymob/actions/workflows/ci.yml)
[![MIT License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Paymob payment gateway integration (Intention API, Unified Checkout, Refund & Void, constant-time HMAC-SHA512 verification, idempotent webhook processing, typed `WebhookEvent`, zero-network `PaymobClient::fake()`, and MCP-ready `PaymobDoctor` diagnostics) for **Laravel Rust 0.4+** and standalone Rust applications.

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

## Quick Start (Laravel Rust 0.4+)

Register `PaymobServiceProvider` in `src/app.rs`:

```rust
use laravel::Application;
use laravel_paymob::PaymobServiceProvider;

Application::configure()
    .with_providers(|providers| {
        providers.add(PaymobServiceProvider);
    });
```

Create an intention using type-safe `Amount`:

```rust
use laravel::container::Inject;
use laravel::prelude::*;
use laravel_paymob::{Amount, BillingData, CreateIntentionRequest, PaymobClient};
use serde_json::json;

pub async fn checkout(paymob: Inject<PaymobClient>) -> laravel::Result<Redirect> {
    let amount = Amount::from_major(100, 0).expect("valid amount");

    let intention = paymob
        .create_intention(&CreateIntentionRequest {
            amount: amount.as_minor(),
            currency: "EGP".into(),
            payment_methods: vec![json!(123456)],
            billing_data: BillingData::minimal("Youssef", "Hakim", "user@example.com", "+201010101010"),
            items: vec![],
            special_reference: Some("order-1001".into()),
            notification_url: Some("https://example.com/webhooks/paymob".into()),
            redirection_url: Some("https://example.com/payment/callback".into()),
            expiration: None,
        })
        .await
        .map_err(|e| laravel::abort_with(502, e.to_string()))?;

    Ok(Redirect::to(paymob.unified_checkout_url(&intention.client_secret)))
}
```

## Refunds & Voids

```rust
let refund = paymob.refund_transaction(transaction_id, Amount::from_major(50, 0).unwrap().as_minor()).await?;
let voided = paymob.void_transaction(transaction_id).await?;
```

## Verifying Webhook HMAC, Idempotency & Typed Events

```rust
use laravel_paymob::{
    InMemoryIdempotencyStore, WebhookEvent, WebhookStatus, process_transaction_webhook,
};

let store = InMemoryIdempotencyStore::new();

match process_transaction_webhook(&hmac_secret, &callback_obj, &received_hmac, &store) {
    WebhookStatus::Accepted => match callback_obj.event() {
        WebhookEvent::Succeeded { transaction_id, order_id, .. } => {
            // Mark order paid once
        }
        WebhookEvent::Refunded { .. } | WebhookEvent::Voided { .. } => {
            // Update order status
        }
        _ => {}
    },
    WebhookStatus::Duplicate { transaction_id } => {
        // Already processed — acknowledge with 200 OK
    }
    WebhookStatus::InvalidSignature => {
        // Reject with 401/403 (transaction ID is NOT stored)
    }
}
```

## Testing Without Network (`PaymobClient::fake()`)

```rust
use laravel_paymob::{PaymobClient, Region};

let client = PaymobClient::fake(Region::Egypt);
assert_eq!(client.fake_intentions_count(), 0);
```

## Configuration Diagnostics (`PaymobDoctor` / MCP-Ready JSON)

```rust
use laravel_paymob::{PaymobDoctor, Region};

let report = PaymobDoctor::diagnose(
    &secret_key,
    &public_key,
    &hmac_secret,
    &Region::Egypt,
    Some("https://example.com/webhooks/paymob"),
);
println!("{}", report.to_json_pretty().unwrap());
```

Catches test/live key mixups, region prefix mismatches, missing/short HMAC secrets, and non-HTTPS webhook URLs.

## AI Coding Agents

A bundled [`SKILL.md`](SKILL.md) provides concise integration guardrails for Claude Code, Cursor, Codex, and MCP workflows.

## License

MIT
