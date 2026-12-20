use std::sync::{Arc, Mutex};

use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::error::PaymobError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Region {
    Egypt,
    Ksa,
    Uae,
    Custom(String),
}

impl Region {
    pub fn base_url(&self) -> &str {
        match self {
            Self::Egypt => "https://accept.paymob.com",
            Self::Ksa => "https://ksa.paymob.com",
            Self::Uae => "https://uae.paymob.com",
            Self::Custom(url) => url.trim_end_matches('/'),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BillingData {
    pub first_name: String,
    pub last_name: String,
    pub phone_number: String,
    pub email: String,
    #[serde(default = "default_dummy")]
    pub apartment: String,
    #[serde(default = "default_dummy")]
    pub floor: String,
    #[serde(default = "default_dummy")]
    pub street: String,
    #[serde(default = "default_dummy")]
    pub building: String,
    #[serde(default = "default_dummy")]
    pub city: String,
    #[serde(default = "default_dummy")]
    pub country: String,
    #[serde(default = "default_dummy")]
    pub state: String,
}

fn default_dummy() -> String {
    "NA".to_string()
}

impl BillingData {
    pub fn minimal(
        first_name: impl Into<String>,
        last_name: impl Into<String>,
        email: impl Into<String>,
        phone_number: impl Into<String>,
    ) -> Self {
        Self {
            first_name: first_name.into(),
            last_name: last_name.into(),
            phone_number: phone_number.into(),
            email: email.into(),
            apartment: default_dummy(),
            floor: default_dummy(),
            street: default_dummy(),
            building: default_dummy(),
            city: default_dummy(),
            country: default_dummy(),
            state: default_dummy(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntentionItem {
    pub name: String,
    pub amount: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CreateIntentionRequest {
    pub amount: u64,
    pub currency: String,
    pub payment_methods: Vec<Value>,
    pub billing_data: BillingData,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<IntentionItem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub special_reference: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notification_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirection_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiration: Option<u64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct IntentionResponse {
    pub id: String,
    pub client_secret: String,
    #[serde(default)]
    pub special_reference: Option<String>,
    #[serde(default)]
    pub intention_order_id: Option<u64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TransactionActionResponse {
    pub id: u64,
    #[serde(default)]
    pub success: bool,
    #[serde(default)]
    pub pending: bool,
    #[serde(default)]
    pub is_refunded: bool,
    #[serde(default)]
    pub is_voided: bool,
    #[serde(default)]
    pub amount_cents: u64,
    #[serde(default)]
    pub currency: String,
}

#[derive(Debug, Default)]
struct FakeState {
    intentions_created: usize,
    refunds: Vec<(u64, u64)>,
    voids: Vec<u64>,
}

#[derive(Debug, Clone)]
enum ClientBackend {
    Live { http: Client, secret_key: String },
    Fake { state: Arc<Mutex<FakeState>> },
}

#[derive(Debug, Clone)]
pub struct PaymobClient {
    backend: ClientBackend,
    public_key: String,
    region: Region,
}

impl PaymobClient {
    /// Creates a live Paymob API client targeting the selected [`Region`].
    pub fn new(
        secret_key: impl Into<String>,
        public_key: impl Into<String>,
        region: Region,
    ) -> Self {
        Self {
            backend: ClientBackend::Live {
                http: Client::new(),
                secret_key: secret_key.into(),
            },
            public_key: public_key.into(),
            region,
        }
    }

    /// Creates an in-memory fake client for unit and integration tests.
    ///
    /// Never makes network requests and never requires Paymob credentials.
    pub fn fake(region: Region) -> Self {
        Self {
            backend: ClientBackend::Fake {
                state: Arc::new(Mutex::new(FakeState::default())),
            },
            public_key: "pk_fake_test".to_string(),
            region,
        }
    }

    /// Returns how many fake intentions were recorded (always `0` in live mode).
    pub fn fake_intentions_count(&self) -> usize {
        match &self.backend {
            ClientBackend::Fake { state } => {
                state
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .intentions_created
            }
            ClientBackend::Live { .. } => 0,
        }
    }

    /// Returns how many fake refunds were recorded (always `0` in live mode).
    pub fn fake_refunds_count(&self) -> usize {
        match &self.backend {
            ClientBackend::Fake { state } => state
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .refunds
                .len(),
            ClientBackend::Live { .. } => 0,
        }
    }

    /// Returns how many fake voids were recorded (always `0` in live mode).
    pub fn fake_voids_count(&self) -> usize {
        match &self.backend {
            ClientBackend::Fake { state } => {
                state.lock().unwrap_or_else(|e| e.into_inner()).voids.len()
            }
            ClientBackend::Live { .. } => 0,
        }
    }

    pub async fn create_intention(
        &self,
        request: &CreateIntentionRequest,
    ) -> Result<IntentionResponse, PaymobError> {
        match &self.backend {
            ClientBackend::Fake { state } => {
                let mut guard = state.lock().unwrap_or_else(|e| e.into_inner());
                guard.intentions_created += 1;
                let seq = guard.intentions_created;
                Ok(IntentionResponse {
                    id: format!("pi_fake_{seq}"),
                    client_secret: format!("cs_fake_{seq}"),
                    special_reference: request.special_reference.clone(),
                    intention_order_id: Some(900_000 + seq as u64),
                })
            }
            ClientBackend::Live { http, secret_key } => {
                let url = format!("{}/v1/intention/", self.region.base_url());
                let response = http
                    .post(&url)
                    .header("Authorization", format!("Token {secret_key}"))
                    .json(request)
                    .send()
                    .await?;

                let status = response.status();
                if !status.is_success() {
                    let body = response.text().await.unwrap_or_default();
                    return Err(PaymobError::Api {
                        status: status.as_u16(),
                        body,
                    });
                }

                Ok(response.json::<IntentionResponse>().await?)
            }
        }
    }

    /// Issues a full or partial refund against a settled Paymob transaction.
    ///
    /// Endpoint: `POST /api/acceptance/void_refund/refund`
    pub async fn refund_transaction(
        &self,
        transaction_id: u64,
        amount_cents: u64,
    ) -> Result<TransactionActionResponse, PaymobError> {
        match &self.backend {
            ClientBackend::Fake { state } => {
                let mut guard = state.lock().unwrap_or_else(|e| e.into_inner());
                guard.refunds.push((transaction_id, amount_cents));
                Ok(TransactionActionResponse {
                    id: transaction_id,
                    success: true,
                    pending: false,
                    is_refunded: true,
                    is_voided: false,
                    amount_cents,
                    currency: "EGP".to_string(),
                })
            }
            ClientBackend::Live { http, secret_key } => {
                let url = format!(
                    "{}/api/acceptance/void_refund/refund",
                    self.region.base_url()
                );
                let payload = json!({
                    "transaction_id": transaction_id.to_string(),
                    "amount_cents": amount_cents.to_string(),
                });
                let response = http
                    .post(&url)
                    .header("Authorization", format!("Token {secret_key}"))
                    .json(&payload)
                    .send()
                    .await?;

                let status = response.status();
                if !status.is_success() {
                    let body = response.text().await.unwrap_or_default();
                    return Err(PaymobError::Api {
                        status: status.as_u16(),
                        body,
                    });
                }

                Ok(response.json::<TransactionActionResponse>().await?)
            }
        }
    }

    /// Voids an unsettled Paymob transaction.
    ///
    /// Endpoint: `POST /api/acceptance/void_refund/void`
    pub async fn void_transaction(
        &self,
        transaction_id: u64,
    ) -> Result<TransactionActionResponse, PaymobError> {
        match &self.backend {
            ClientBackend::Fake { state } => {
                let mut guard = state.lock().unwrap_or_else(|e| e.into_inner());
                guard.voids.push(transaction_id);
                Ok(TransactionActionResponse {
                    id: transaction_id,
                    success: true,
                    pending: false,
                    is_refunded: false,
                    is_voided: true,
                    amount_cents: 0,
                    currency: "EGP".to_string(),
                })
            }
            ClientBackend::Live { http, secret_key } => {
                let url = format!("{}/api/acceptance/void_refund/void", self.region.base_url());
                let payload = json!({
                    "transaction_id": transaction_id.to_string(),
                });
                let response = http
                    .post(&url)
                    .header("Authorization", format!("Token {secret_key}"))
                    .json(&payload)
                    .send()
                    .await?;

                let status = response.status();
                if !status.is_success() {
                    let body = response.text().await.unwrap_or_default();
                    return Err(PaymobError::Api {
                        status: status.as_u16(),
                        body,
                    });
                }

                Ok(response.json::<TransactionActionResponse>().await?)
            }
        }
    }

    pub fn unified_checkout_url(&self, client_secret: &str) -> String {
        format!(
            "{}/unifiedcheckout/?publicKey={}&clientSecret={}",
            self.region.base_url(),
            self.public_key,
            client_secret
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_unified_checkout_url() {
        let client = PaymobClient::new("sk_test_123", "pk_test_456", Region::Egypt);
        let url = client.unified_checkout_url("cs_test_789");
        assert_eq!(
            url,
            "https://accept.paymob.com/unifiedcheckout/?publicKey=pk_test_456&clientSecret=cs_test_789"
        );
    }

    #[tokio::test]
    async fn fake_client_records_intention_refund_and_void_without_network() {
        let client = PaymobClient::fake(Region::Egypt);
        let intention = client
            .create_intention(&CreateIntentionRequest {
                amount: 10000,
                currency: "EGP".into(),
                payment_methods: vec![json!(6101589)],
                billing_data: BillingData::minimal(
                    "Youssef",
                    "Hakim",
                    "user@example.com",
                    "+201010101010",
                ),
                items: vec![],
                special_reference: Some("ord-42".into()),
                notification_url: None,
                redirection_url: None,
                expiration: None,
            })
            .await
            .expect("fake intention succeeds");

        assert_eq!(intention.id, "pi_fake_1");
        assert_eq!(intention.special_reference.as_deref(), Some("ord-42"));
        assert_eq!(client.fake_intentions_count(), 1);

        let refunded = client
            .refund_transaction(591951920, 5000)
            .await
            .expect("fake refund succeeds");
        assert!(refunded.is_refunded);
        assert_eq!(refunded.amount_cents, 5000);
        assert_eq!(client.fake_refunds_count(), 1);

        let voided = client
            .void_transaction(591951920)
            .await
            .expect("fake void succeeds");
        assert!(voided.is_voided);
        assert_eq!(client.fake_voids_count(), 1);
    }
}
