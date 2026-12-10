use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;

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

#[derive(Debug, Clone, Deserialize)]
pub struct IntentionResponse {
    pub id: String,
    pub client_secret: String,
    #[serde(default)]
    pub special_reference: Option<String>,
    #[serde(default)]
    pub intention_order_id: Option<u64>,
}

#[derive(Debug, Clone)]
pub struct PaymobClient {
    http: Client,
    secret_key: String,
    public_key: String,
    region: Region,
}

impl PaymobClient {
    pub fn new(
        secret_key: impl Into<String>,
        public_key: impl Into<String>,
        region: Region,
    ) -> Self {
        Self {
            http: Client::new(),
            secret_key: secret_key.into(),
            public_key: public_key.into(),
            region,
        }
    }

    pub async fn create_intention(
        &self,
        request: &CreateIntentionRequest,
    ) -> Result<IntentionResponse, PaymobError> {
        let url = format!("{}/v1/intention/", self.region.base_url());
        let response = self
            .http
            .post(&url)
            .header("Authorization", format!("Token {}", self.secret_key))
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
}
