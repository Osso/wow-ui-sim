//! INFERRED: local catalog read projections over explicit host snapshots.
use super::*;
use serde::Deserialize;

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct CatalogObservations {
    pub balances: HashMap<String, String>,
    pub currency_offers: Vec<CurrencyOffer>,
    pub failure: Option<Failure>,
    pub availability_seconds: HashMap<i32, f64>,
    pub spell_visuals: HashMap<i32, SpellVisual>,
    pub refundable_decors: Vec<RefundableDecor>,
    pub show_housing_warning: bool,
}

impl CatalogObservations {
    pub(super) fn with_shipped_balance() -> Self {
        // Preserve the prior empty Hearthsteel balance in the shipped scenario;
        // the currency code is the pinned CatalogShopConstantsDocumentation value.
        Self {
            balances: HashMap::from([("XVV".into(), "0".into())]),
            ..Default::default()
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CurrencyOffer {
    pub product_id: i32,
    pub currency_code: String,
    pub amount: f64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Failure {
    pub error_result_enum: Option<i32>,
    pub error_result_raw: Option<i32>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SpellVisual {
    pub anim_id: Option<f64>,
    pub spell_visual_kit_id: Option<f64>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RefundableDecor {
    pub product_id: i32,
    pub decor_guid: String,
    pub time_remaining_seconds: f64,
    pub name: String,
    pub price: String,
}
