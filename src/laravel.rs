use laravel::config::{Config, Env, Section};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use crate::client::{PaymobClient, Region};

#[derive(Debug, Clone, Section)]
pub struct PaymobConfig {
    #[env("PAYMOB_SECRET_KEY", default = "")]
    pub secret_key: String,
    #[env("PAYMOB_PUBLIC_KEY", default = "")]
    pub public_key: String,
    #[env("PAYMOB_HMAC_SECRET", default = "")]
    pub hmac_secret: String,
    #[env("PAYMOB_REGION", default = "egypt")]
    pub region: String,
}

pub struct PaymobServiceProvider;

impl ServiceProvider for PaymobServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.singleton(async |app| {
            let config = app.config().section::<PaymobConfig>();
            let region = match config.region.trim().to_ascii_lowercase().as_str() {
                "egypt" | "eg" | "" => Region::Egypt,
                "ksa" | "sa" => Region::Ksa,
                "uae" | "ae" => Region::Uae,
                other => Region::Custom(other.to_string()),
            };

            Ok(PaymobClient::new(
                config.secret_key.clone(),
                config.public_key.clone(),
                region,
            ))
        });
    }
}
