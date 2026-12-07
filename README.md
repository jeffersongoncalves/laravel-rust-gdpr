![Laravel Rust GDPR](banners/laravel-rust-gdpr.png)

# Laravel Rust GDPR

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-gdpr?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-gdpr/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-gdpr/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-gdpr/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-gdpr?style=flat-square)](LICENSE.md)

GDPR (EU General Data Protection Regulation) core for [Laravel for Rust](https://laravel.com/rust): the GDPR data categories (Art. 4, 9 and 10) and lawful bases (Art. 6), typed on each personal data column, on top of the [laravel-rust-privacy](https://github.com/jeffersongoncalves/laravel-rust-privacy) engine (inventory, export, anonymization, retention, audit log, consent ledger, k-anonymity).

Rust port of [jeffersongoncalves/laravel-gdpr](https://github.com/jeffersongoncalves/laravel-gdpr).

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
laravel-rust-gdpr = { git = "https://github.com/jeffersongoncalves/laravel-rust-gdpr" }
```

Register `GdprServiceProvider` instead of `PrivacyServiceProvider`: it is the same provider (models, purposes, the `privacy_*` migrations and `privacy:*` commands), keyed with `GDPR_HASH_KEY`.

```rust
use laravel_rust_gdpr::{DataCategory, Field, GdprField, GdprServiceProvider, LegalBasis, ModelSpec, Strategy};

Application::configure()
    .with_providers(|providers| {
        providers.add(
            GdprServiceProvider::new().model(
                ModelSpec::new("Customer", "customers")
                    .field(
                        Field::new("email")
                            .anonymize(Strategy::Hash)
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
```

| Env | Default | |
|---|---|---|
| `GDPR_HASH_KEY` | `PRIVACY_HASH_KEY`, then `APP_KEY` | Key of the `Hash` strategy's HMAC-SHA256 |

## Usage

The category, lawful basis and purpose land in the inventory (`privacy:inventory`, your Art. 30 starting point); everything else is the engine's:

```rust
use laravel_rust_gdpr::privacy;

privacy::inventory();                              // one row per column, with category/legal_basis/purpose
privacy::export("Customer", 1_i64).await?;         // access / portability (Art. 15, 20)
privacy::anonymize("Customer", 1_i64).await?;      // erasure (Art. 17), tombstoned and audited

LegalBasis::Contract.article();                    // "Art. 6(1)(b)"
LegalBasis::parse("legitimate_interests");         // Some(LegalBasis::LegitimateInterests)
```

Categories: `Personal` (Art. 4(1)), `Special` (Art. 9(1)), `Criminal` (Art. 10). Lawful bases: `Consent`, `Contract`, `LegalObligation`, `VitalInterests`, `PublicTask`, `LegitimateInterests`.

Errors come back as `laravel::Result` (unknown model, missing record, no hash key, query errors).

Differences from the PHP package: columns are declared on a `ModelSpec` (no `#[PersonalData]` attribute or model trait), the anonymize strategies are the engine's `Strategy`, and the `Generalize` helpers and k-anonymity are `privacy::Quasi` / `privacy::k_anonymity`.

## Testing

```bash
cargo test
```

On Windows, run the database tests in Docker (`rust:1`); SQLite paths on `D:\` trip the test database.

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
