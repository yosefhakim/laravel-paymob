---
name: laravel-paymob
description: Integrate Paymob payments (Intention API, Unified Checkout, Refund/Void, constant-time HMAC-SHA512 verification, idempotent webhook processing, PaymobClient::fake(), and PaymobDoctor diagnostics) in Laravel Rust 0.4+ and standalone Rust apps.
---

# laravel-paymob Agent Skill

## Rules
1. Never hardcode Paymob keys (`PAYMOB_SECRET_KEY`, `PAYMOB_PUBLIC_KEY`, `PAYMOB_HMAC_SECRET`). Always read them from `.env` via `PaymobServiceProvider`.
2. Use `Amount::from_major(whole, minor)` or `Amount::from_minor(piastres)` so major/minor units are never mixed up.
3. Always verify incoming transaction callbacks using `process_transaction_webhook(secret, &obj, received_hmac, &store)` (constant-time HMAC check **before** recording `transaction_id` in the `IdempotencyStore`).
4. In multi-instance production apps, implement `IdempotencyStore` backed by Redis or your database (not `InMemoryIdempotencyStore`).
5. Classify webhook payloads with `obj.event()` (`WebhookEvent::Succeeded`, `Pending`, `Refunded`, `Voided`, `Failed`) instead of ad-hoc boolean checks.
6. Use `PaymobClient::fake(Region::Egypt)` inside `#[laravel::test]` to test checkout, refunds, and voids with zero network calls.
7. Before deploying, run `PaymobDoctor::diagnose(...)` (or expose its JSON report as an MCP tool) to catch test/live mismatches, region mismatches, missing HMAC secrets, and non-HTTPS webhook URLs.
