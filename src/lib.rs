//! GDPR (EU General Data Protection Regulation) core for Laravel for Rust, on the
//! [`laravel_rust_privacy`] engine: the GDPR data categories and lawful bases, typed on each
//! personal data column, and a provider that keys hashing with `GDPR_HASH_KEY`.
//!
//! Inventory, export, anonymization, retention, the audit log, the consent ledger and
//! k-anonymity are the engine's: use them through [`privacy`].

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

pub use laravel_rust_privacy as privacy;
pub use laravel_rust_privacy::{Field, ModelSpec, Strategy};

/// Personal data category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DataCategory {
    /// Art. 4(1).
    Personal,
    /// Art. 9(1): racial or ethnic origin, political opinions, religion, trade union membership,
    /// genetic, biometric, health, sex life or sexual orientation.
    Special,
    /// Art. 10: criminal convictions and offences.
    Criminal,
}

impl DataCategory {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Personal => "personal",
            Self::Special => "special",
            Self::Criminal => "criminal",
        }
    }
}

/// Lawful basis for processing (Art. 6(1)); special categories also need an Art. 9(2) condition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LegalBasis {
    Consent,
    Contract,
    LegalObligation,
    VitalInterests,
    PublicTask,
    LegitimateInterests,
}

impl LegalBasis {
    pub const ALL: [Self; 6] = [
        Self::Consent,
        Self::Contract,
        Self::LegalObligation,
        Self::VitalInterests,
        Self::PublicTask,
        Self::LegitimateInterests,
    ];

    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Consent => "consent",
            Self::Contract => "contract",
            Self::LegalObligation => "legal_obligation",
            Self::VitalInterests => "vital_interests",
            Self::PublicTask => "public_task",
            Self::LegitimateInterests => "legitimate_interests",
        }
    }

    /// The article and point of the regulation, such as `Art. 6(1)(b)`.
    #[must_use]
    pub fn article(self) -> &'static str {
        match self {
            Self::Consent => "Art. 6(1)(a)",
            Self::Contract => "Art. 6(1)(b)",
            Self::LegalObligation => "Art. 6(1)(c)",
            Self::VitalInterests => "Art. 6(1)(d)",
            Self::PublicTask => "Art. 6(1)(e)",
            Self::LegitimateInterests => "Art. 6(1)(f)",
        }
    }

    /// The basis named `value` (as [`as_str`](Self::as_str) writes it).
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|basis| basis.as_str() == value)
    }
}

/// GDPR details on a privacy [`Field`]: they show in the inventory (`privacy:inventory`).
pub trait GdprField {
    /// `category`: personal (default when unset), special or criminal.
    #[must_use]
    fn category(self, category: DataCategory) -> Self;
    /// `legal_basis`.
    #[must_use]
    fn legal_basis(self, basis: LegalBasis) -> Self;
    /// `purpose`: why the column is processed (Art. 5(1)(b), purpose limitation).
    #[must_use]
    fn purpose(self, purpose: &str) -> Self;
}

impl GdprField for Field {
    fn category(self, category: DataCategory) -> Self {
        self.detail("category", category.as_str())
    }

    fn legal_basis(self, basis: LegalBasis) -> Self {
        self.detail("legal_basis", basis.as_str())
    }

    fn purpose(self, purpose: &str) -> Self {
        self.detail("purpose", purpose)
    }
}

/// The privacy engine's provider, with the hash key from `GDPR_HASH_KEY` (then
/// `PRIVACY_HASH_KEY`, then `APP_KEY`). Register it instead of `PrivacyServiceProvider`.
#[derive(Debug, Clone, Default)]
pub struct GdprServiceProvider {
    privacy: privacy::PrivacyServiceProvider,
}

impl GdprServiceProvider {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn model(mut self, model: ModelSpec) -> Self {
        self.privacy = self.privacy.model(model);
        self
    }

    /// A consent purpose, as on `PrivacyServiceProvider`.
    #[must_use]
    pub fn purpose(mut self, name: impl Into<String>, purpose: privacy::Purpose) -> Self {
        self.privacy = self.privacy.purpose(name, purpose);
        self
    }
}

impl ServiceProvider for GdprServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        self.privacy.config(config, env);
        if let Some(key) = env
            .get::<String>("GDPR_HASH_KEY")
            .filter(|key| !key.is_empty())
        {
            let mut privacy = config.section::<privacy::PrivacyConfig>().clone();
            privacy.hash_key = key;
            config.set(privacy);
        }
    }

    fn register(&self, app: &mut Registrar) {
        self.privacy.register(app);
    }
}
