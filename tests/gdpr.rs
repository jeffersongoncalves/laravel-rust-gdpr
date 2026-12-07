use laravel::config::Env;
use laravel::db::{self, values};
use laravel::testing::prelude::*;
use laravel_rust_gdpr::{
    DataCategory, Field, GdprField, GdprServiceProvider, LegalBasis, ModelSpec, Strategy, privacy,
};

fn app(hash_key: &'static str) -> Application {
    Application::configure()
        .replace_env(Env::from_iter([
            ("APP_ENV", "testing"),
            (
                "APP_KEY",
                "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
            ),
            ("SESSION_DRIVER", "memory"),
            ("DB_CONNECTION", "primary"),
            ("DATABASE_URL", "sqlite::memory:"),
            ("GDPR_HASH_KEY", hash_key),
        ]))
        .with_providers(|providers| {
            providers.add(
                GdprServiceProvider::new().model(
                    ModelSpec::new("Customer", "customers")
                        .field(
                            Field::new("email")
                                .anonymize(Strategy::Hash)
                                .category(DataCategory::Personal)
                                .legal_basis(LegalBasis::Contract)
                                .purpose("billing"),
                        )
                        .field(
                            Field::new("health_notes")
                                .category(DataCategory::Special)
                                .legal_basis(LegalBasis::Consent),
                        ),
                ),
            );
        })
        .refresh_database()
        .create()
}

#[test]
fn legal_bases_round_trip() {
    for basis in LegalBasis::ALL {
        assert_eq!(LegalBasis::parse(basis.as_str()), Some(basis));
    }
    assert_eq!(LegalBasis::Contract.article(), "Art. 6(1)(b)");
    assert_eq!(LegalBasis::LegitimateInterests.article(), "Art. 6(1)(f)");
    assert_eq!(LegalBasis::parse("whatever"), None);
    assert_eq!(DataCategory::Criminal.as_str(), "criminal");
}

#[tokio::test]
async fn declares_gdpr_details_and_hashes_with_the_gdpr_key() {
    app("gdpr-secret")
        .scope(async || {
            let rows = privacy::inventory();
            assert_eq!(rows.len(), 2);
            assert_eq!(rows[0]["category"], "personal");
            assert_eq!(rows[0]["legal_basis"], "contract");
            assert_eq!(rows[0]["purpose"], "billing");
            assert_eq!(rows[1]["category"], "special");
            assert_eq!(
                laravel::config::config()
                    .section::<privacy::PrivacyConfig>()
                    .hash_key,
                "gdpr-secret"
            );

            db::default_connection()?
                .schema()
                .create("customers", |table| {
                    table.id();
                    table.string("email").nullable();
                    table.text("health_notes").nullable();
                    table.timestamps();
                })
                .await?;
            db::table("customers")
                .insert(values! { email: "ann@example.com", health_notes: Some("asthma") })
                .await?;
            let erased = privacy::anonymize("Customer", 1_i64).await?;
            assert_eq!(erased, ["email", "health_notes"]);
            let row = privacy::export("Customer", 1_i64).await?.unwrap();
            let expected =
                privacy::Strategy::Hash.apply(&serde_json::json!("ann@example.com"), "gdpr-secret");
            assert_eq!(row["email"], expected);
            assert!(row["health_notes"].is_null());
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}
