use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha512;
use subtle::ConstantTimeEq;

type HmacSha512 = Hmac<Sha512>;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CallbackOrder {
    pub id: u64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CallbackSourceData {
    #[serde(default)]
    pub pan: String,
    #[serde(default)]
    pub sub_type: String,
    #[serde(default, rename = "type")]
    pub kind: String,
}

/// High-level typed event derived from a [`TransactionCallbackObj`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum WebhookEvent {
    Succeeded {
        transaction_id: u64,
        order_id: u64,
        amount_cents: u64,
        currency: String,
    },
    Pending {
        transaction_id: u64,
        order_id: u64,
    },
    Refunded {
        transaction_id: u64,
        order_id: u64,
    },
    Voided {
        transaction_id: u64,
        order_id: u64,
    },
    Failed {
        transaction_id: u64,
        order_id: u64,
        error_occured: bool,
    },
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TransactionCallbackObj {
    pub id: u64,
    pub amount_cents: u64,
    pub created_at: String,
    pub currency: String,
    pub error_occured: bool,
    pub has_parent_transaction: bool,
    pub integration_id: u64,
    pub is_3d_secure: bool,
    pub is_auth: bool,
    pub is_capture: bool,
    pub is_refunded: bool,
    pub is_standalone_payment: bool,
    pub is_voided: bool,
    pub order: CallbackOrder,
    pub owner: u64,
    pub pending: bool,
    pub source_data: CallbackSourceData,
    pub success: bool,
}

impl TransactionCallbackObj {
    /// Classifies Paymob's raw boolean flags into a single typed [`WebhookEvent`].
    pub fn event(&self) -> WebhookEvent {
        if self.is_voided {
            WebhookEvent::Voided {
                transaction_id: self.id,
                order_id: self.order.id,
            }
        } else if self.is_refunded {
            WebhookEvent::Refunded {
                transaction_id: self.id,
                order_id: self.order.id,
            }
        } else if self.pending {
            WebhookEvent::Pending {
                transaction_id: self.id,
                order_id: self.order.id,
            }
        } else if self.success && !self.error_occured {
            WebhookEvent::Succeeded {
                transaction_id: self.id,
                order_id: self.order.id,
                amount_cents: self.amount_cents,
                currency: self.currency.clone(),
            }
        } else {
            WebhookEvent::Failed {
                transaction_id: self.id,
                order_id: self.order.id,
                error_occured: self.error_occured,
            }
        }
    }
}

/// Concatenates the 20 Paymob transaction fields in exact lexicographical order
/// and computes the lowercase hex HMAC-SHA512 digest.
pub fn calculate_transaction_hmac(secret: &str, obj: &TransactionCallbackObj) -> String {
    let payload = format!(
        "{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}",
        obj.amount_cents,
        obj.created_at,
        obj.currency,
        obj.error_occured,
        obj.has_parent_transaction,
        obj.id,
        obj.integration_id,
        obj.is_3d_secure,
        obj.is_auth,
        obj.is_capture,
        obj.is_refunded,
        obj.is_standalone_payment,
        obj.is_voided,
        obj.order.id,
        obj.owner,
        obj.pending,
        obj.source_data.pan,
        obj.source_data.sub_type,
        obj.source_data.kind,
        obj.success,
    );

    let mut mac =
        HmacSha512::new_from_slice(secret.as_bytes()).expect("HMAC accepts any key length");
    mac.update(payload.as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

/// Verifies a Paymob transaction callback HMAC using constant-time comparison.
pub fn verify_transaction_hmac(
    secret: &str,
    obj: &TransactionCallbackObj,
    received_hmac: &str,
) -> bool {
    let expected = calculate_transaction_hmac(secret, obj);
    let received_lower = received_hmac.trim().to_ascii_lowercase();
    expected.as_bytes().ct_eq(received_lower.as_bytes()).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_obj() -> TransactionCallbackObj {
        TransactionCallbackObj {
            id: 192036465,
            amount_cents: 100000,
            created_at: "2024-06-13T11:33:44.592345".into(),
            currency: "EGP".into(),
            error_occured: false,
            has_parent_transaction: false,
            integration_id: 4097558,
            is_3d_secure: true,
            is_auth: false,
            is_capture: false,
            is_refunded: false,
            is_standalone_payment: true,
            is_voided: false,
            order: CallbackOrder { id: 217503754 },
            owner: 302852,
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
    fn verifies_valid_hmac_and_rejects_tampered_amount() {
        let secret = "test_hmac_secret";
        let mut obj = sample_obj();
        let valid_hmac = calculate_transaction_hmac(secret, &obj);

        assert!(verify_transaction_hmac(secret, &obj, &valid_hmac));
        assert!(verify_transaction_hmac(
            secret,
            &obj,
            &valid_hmac.to_uppercase()
        ));

        obj.amount_cents = 100;
        assert!(!verify_transaction_hmac(secret, &obj, &valid_hmac));
    }

    #[test]
    fn classifies_webhook_events_accurately() {
        let mut obj = sample_obj();
        assert_eq!(
            obj.event(),
            WebhookEvent::Succeeded {
                transaction_id: 192036465,
                order_id: 217503754,
                amount_cents: 100000,
                currency: "EGP".into(),
            }
        );

        obj.pending = true;
        assert_eq!(
            obj.event(),
            WebhookEvent::Pending {
                transaction_id: 192036465,
                order_id: 217503754,
            }
        );

        obj.is_refunded = true;
        assert_eq!(
            obj.event(),
            WebhookEvent::Refunded {
                transaction_id: 192036465,
                order_id: 217503754,
            }
        );

        obj.is_voided = true;
        assert_eq!(
            obj.event(),
            WebhookEvent::Voided {
                transaction_id: 192036465,
                order_id: 217503754,
            }
        );

        obj.is_voided = false;
        obj.is_refunded = false;
        obj.pending = false;
        obj.success = false;
        obj.error_occured = true;
        assert_eq!(
            obj.event(),
            WebhookEvent::Failed {
                transaction_id: 192036465,
                order_id: 217503754,
                error_occured: true,
            }
        );
    }
}
