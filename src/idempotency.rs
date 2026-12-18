use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use crate::hmac::{TransactionCallbackObj, verify_transaction_hmac};

/// Outcome of verifying and deduplicating a Paymob transaction webhook.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WebhookStatus {
    /// Signature is valid and this transaction ID has not been seen before.
    Accepted,
    /// Signature is valid, but this transaction ID was already processed.
    Duplicate { transaction_id: u64 },
    /// HMAC-SHA512 signature check failed; the transaction ID was NOT recorded.
    InvalidSignature,
}

/// Storage backend used to prevent duplicate webhook processing.
///
/// Implement this trait against your database, Redis, or cache layer in
/// production so idempotency survives restarts and multiple instances.
pub trait IdempotencyStore: Send + Sync {
    /// Atomically checks whether `transaction_id` is new and marks it as seen.
    ///
    /// Returns `true` if this is the first time the ID was seen, or `false` if
    /// it was already present.
    fn check_and_mark(&self, transaction_id: u64) -> bool;

    /// Returns `true` if `transaction_id` has already been recorded.
    fn contains(&self, transaction_id: u64) -> bool;

    /// Removes `transaction_id` from the store (for example, if downstream
    /// order handling failed and you want Paymob retries to succeed).
    fn remove(&self, transaction_id: u64);
}

/// Thread-safe in-memory [`IdempotencyStore`] suitable for tests, demos, and
/// single-instance services.
#[derive(Debug, Clone, Default)]
pub struct InMemoryIdempotencyStore {
    seen: Arc<Mutex<HashSet<u64>>>,
}

impl InMemoryIdempotencyStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.seen.lock().unwrap_or_else(|e| e.into_inner()).len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn clear(&self) {
        self.seen.lock().unwrap_or_else(|e| e.into_inner()).clear();
    }
}

impl IdempotencyStore for InMemoryIdempotencyStore {
    fn check_and_mark(&self, transaction_id: u64) -> bool {
        let mut guard = self.seen.lock().unwrap_or_else(|e| e.into_inner());
        guard.insert(transaction_id)
    }

    fn contains(&self, transaction_id: u64) -> bool {
        let guard = self.seen.lock().unwrap_or_else(|e| e.into_inner());
        guard.contains(&transaction_id)
    }

    fn remove(&self, transaction_id: u64) {
        let mut guard = self.seen.lock().unwrap_or_else(|e| e.into_inner());
        guard.remove(&transaction_id);
    }
}

/// Verifies a Paymob transaction callback HMAC in constant time and checks
/// idempotency against `store`.
///
/// The transaction ID is only marked in `store` **after** the HMAC check
/// succeeds, so forged requests cannot poison the store and block legitimate
/// webhooks.
pub fn process_transaction_webhook<S: IdempotencyStore>(
    secret: &str,
    obj: &TransactionCallbackObj,
    received_hmac: &str,
    store: &S,
) -> WebhookStatus {
    if !verify_transaction_hmac(secret, obj, received_hmac) {
        return WebhookStatus::InvalidSignature;
    }

    if store.check_and_mark(obj.id) {
        WebhookStatus::Accepted
    } else {
        WebhookStatus::Duplicate {
            transaction_id: obj.id,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hmac::{CallbackOrder, CallbackSourceData, calculate_transaction_hmac};

    fn sample_obj(id: u64) -> TransactionCallbackObj {
        TransactionCallbackObj {
            id,
            amount_cents: 10000,
            created_at: "2026-12-18T12:00:00.000000".into(),
            currency: "EGP".into(),
            error_occured: false,
            has_parent_transaction: false,
            integration_id: 6101589,
            is_3d_secure: true,
            is_auth: false,
            is_capture: false,
            is_refunded: false,
            is_standalone_payment: true,
            is_voided: false,
            order: CallbackOrder { id: 987654 },
            owner: 1271621,
            pending: false,
            source_data: CallbackSourceData {
                pan: "2346".into(),
                sub_type: "MasterCard".into(),
                kind: "card".into(),
            },
            success: true,
        }
    }

    #[test]
    fn accepts_first_webhook_and_flags_duplicate() {
        let secret = "test_hmac_secret";
        let store = InMemoryIdempotencyStore::new();
        let obj = sample_obj(591951920);
        let sig = calculate_transaction_hmac(secret, &obj);

        assert_eq!(
            process_transaction_webhook(secret, &obj, &sig, &store),
            WebhookStatus::Accepted
        );
        assert!(store.contains(591951920));
        assert_eq!(
            process_transaction_webhook(secret, &obj, &sig, &store),
            WebhookStatus::Duplicate {
                transaction_id: 591951920
            }
        );
    }

    #[test]
    fn invalid_signature_does_not_poison_idempotency_store() {
        let secret = "test_hmac_secret";
        let store = InMemoryIdempotencyStore::new();
        let obj = sample_obj(111222333);
        let valid_sig = calculate_transaction_hmac(secret, &obj);

        assert_eq!(
            process_transaction_webhook(secret, &obj, "deadbeef", &store),
            WebhookStatus::InvalidSignature
        );
        assert!(!store.contains(111222333));
        assert!(store.is_empty());

        assert_eq!(
            process_transaction_webhook(secret, &obj, &valid_sig, &store),
            WebhookStatus::Accepted
        );
    }

    #[test]
    fn distinct_transactions_are_accepted_independently() {
        let secret = "test_hmac_secret";
        let store = InMemoryIdempotencyStore::new();

        let obj1 = sample_obj(1);
        let sig1 = calculate_transaction_hmac(secret, &obj1);
        let obj2 = sample_obj(2);
        let sig2 = calculate_transaction_hmac(secret, &obj2);

        assert_eq!(
            process_transaction_webhook(secret, &obj1, &sig1, &store),
            WebhookStatus::Accepted
        );
        assert_eq!(
            process_transaction_webhook(secret, &obj2, &sig2, &store),
            WebhookStatus::Accepted
        );
        assert_eq!(store.len(), 2);

        store.remove(1);
        assert!(!store.contains(1));
        assert_eq!(
            process_transaction_webhook(secret, &obj1, &sig1, &store),
            WebhookStatus::Accepted
        );
    }
}
