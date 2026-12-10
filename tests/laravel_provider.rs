#![cfg(feature = "laravel")]

use laravel::container::Inject;
use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use laravel_paymob::{PaymobClient, PaymobServiceProvider};

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("PAYMOB_SECRET_KEY", "sk_test_123"),
            ("PAYMOB_PUBLIC_KEY", "pk_test_456"),
            ("PAYMOB_REGION", "egypt"),
        ])
        .with_providers(|providers| {
            providers.add(PaymobServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/checkout-url", async |paymob: Inject<PaymobClient>| {
                    paymob.unified_checkout_url("cs_test_789")
                });
            });
        })
}

fn create() -> Application {
    configure().create()
}

#[laravel::test(app = create)]
async fn paymob_service_provider_injects_client_from_env(app: Application) {
    let response = app.get("/checkout-url").await;
    response.assert_ok();
    response.assert_see(
        "https://accept.paymob.com/unifiedcheckout/?publicKey=pk_test_456&clientSecret=cs_test_789",
    );
}
