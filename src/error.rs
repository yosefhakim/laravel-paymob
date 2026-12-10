use thiserror::Error;

#[derive(Debug, Error)]
pub enum PaymobError {
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),

    #[error("Paymob API error (status {status}): {body}")]
    Api { status: u16, body: String },

    #[error("Invalid Paymob configuration: {0}")]
    Config(String),
}
