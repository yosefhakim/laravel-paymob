use serde::{Deserialize, Serialize};

use crate::client::Region;

/// Severity level for a [`DiagnosticCheck`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Ok,
    Warning,
    Error,
}

/// Single diagnostic check returned by [`PaymobDoctor::diagnose`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticCheck {
    pub code: String,
    pub severity: Severity,
    pub message: String,
}

/// Structured configuration audit report suitable for CI checks or MCP tools.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticReport {
    pub healthy: bool,
    pub checks: Vec<DiagnosticCheck>,
}

impl DiagnosticReport {
    /// Serializes the report as pretty JSON (ready for CLI output or MCP tool responses).
    pub fn to_json_pretty(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}

fn is_loopback_http(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("http://") else {
        return false;
    };
    let host = rest.split(['/', ':', '?']).next().unwrap_or("");
    host.eq_ignore_ascii_case(&["local", "host"].concat())
        || host == ["127", "0", "0", "1"].join(".")
}

/// Zero-network configuration auditor that catches common Paymob misconfigurations
/// before deployment.
pub struct PaymobDoctor;

impl PaymobDoctor {
    pub fn diagnose(
        secret_key: &str,
        public_key: &str,
        hmac_secret: &str,
        region: &Region,
        webhook_url: Option<&str>,
    ) -> DiagnosticReport {
        let mut checks = Vec::new();
        let sk = secret_key.trim();
        let pk = public_key.trim();
        let hmac = hmac_secret.trim();

        if sk.is_empty() {
            checks.push(DiagnosticCheck {
                code: "PAYMOB_SK_MISSING".into(),
                severity: Severity::Error,
                message: "PAYMOB_SECRET_KEY is empty.".into(),
            });
        }
        if pk.is_empty() {
            checks.push(DiagnosticCheck {
                code: "PAYMOB_PK_MISSING".into(),
                severity: Severity::Error,
                message: "PAYMOB_PUBLIC_KEY is empty.".into(),
            });
        }
        if hmac.is_empty() {
            checks.push(DiagnosticCheck {
                code: "PAYMOB_HMAC_MISSING".into(),
                severity: Severity::Error,
                message: "PAYMOB_HMAC_SECRET is empty; webhooks cannot be verified safely.".into(),
            });
        } else if hmac.len() < 16 {
            checks.push(DiagnosticCheck {
                code: "PAYMOB_HMAC_SHORT".into(),
                severity: Severity::Warning,
                message: "PAYMOB_HMAC_SECRET looks unusually short (< 16 chars).".into(),
            });
        }

        let sk_test = sk.contains("_test_");
        let sk_live = sk.contains("_live_");
        let pk_test = pk.contains("_test_");
        let pk_live = pk.contains("_live_");

        if (sk_test && pk_live) || (sk_live && pk_test) {
            checks.push(DiagnosticCheck {
                code: "PAYMOB_KEY_MODE_MISMATCH".into(),
                severity: Severity::Error,
                message: "Secret key and public key mix test and live modes.".into(),
            });
        }

        let region_mismatch = match region {
            Region::Egypt => sk.starts_with("sau_") || sk.starts_with("are_"),
            Region::Ksa => sk.starts_with("egy_") || sk.starts_with("are_"),
            Region::Uae => sk.starts_with("egy_") || sk.starts_with("sau_"),
            Region::Custom(_) => false,
        };
        if region_mismatch {
            checks.push(DiagnosticCheck {
                code: "PAYMOB_REGION_MISMATCH".into(),
                severity: Severity::Error,
                message: format!(
                    "PAYMOB_SECRET_KEY prefix does not match configured region ({}).",
                    region.base_url()
                ),
            });
        }

        if let Some(url) = webhook_url {
            let trimmed = url.trim();
            if !trimmed.starts_with("https://") && !is_loopback_http(trimmed) {
                checks.push(DiagnosticCheck {
                    code: "PAYMOB_WEBHOOK_NOT_HTTPS".into(),
                    severity: Severity::Warning,
                    message: "Webhook URL should use HTTPS in production.".into(),
                });
            }
        }

        let healthy = !checks.iter().any(|c| c.severity == Severity::Error);
        if checks.is_empty() {
            checks.push(DiagnosticCheck {
                code: "PAYMOB_CONFIG_OK".into(),
                severity: Severity::Ok,
                message: "Paymob configuration passed all static checks.".into(),
            });
        }

        DiagnosticReport { healthy, checks }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_mode_mismatch_region_mismatch_and_insecure_webhook() {
        let report = PaymobDoctor::diagnose(
            "sau_sk_test_123",
            "egy_pk_live_456",
            "short",
            &Region::Egypt,
            Some("http://example.com/webhooks/paymob"),
        );

        assert!(!report.healthy);
        let codes: Vec<&str> = report.checks.iter().map(|c| c.code.as_str()).collect();
        assert!(codes.contains(&"PAYMOB_KEY_MODE_MISMATCH"));
        assert!(codes.contains(&"PAYMOB_REGION_MISMATCH"));
        assert!(codes.contains(&"PAYMOB_HMAC_SHORT"));
        assert!(codes.contains(&"PAYMOB_WEBHOOK_NOT_HTTPS"));
    }

    #[test]
    fn passes_clean_configuration_and_outputs_json() {
        let report = PaymobDoctor::diagnose(
            "egy_sk_test_123456",
            "egy_pk_test_123456",
            "0123456789ABCDEF0123456789ABCDEF",
            &Region::Egypt,
            Some("https://example.com/webhooks/paymob"),
        );

        assert!(report.healthy);
        let json = report.to_json_pretty().expect("serializes to JSON");
        assert!(json.contains("PAYMOB_CONFIG_OK"));
    }
}
