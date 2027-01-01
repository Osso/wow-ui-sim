//! One typed bundle store for getters, featured selection, and view actions.
//! Starts empty.
//! Keeps two legacy output extensions.

use std::collections::HashMap;

#[derive(Clone, Debug, Default)]
pub struct HousingBundles {
    pub records: HashMap<i32, HousingBundleInfo>,
    /// Ordered references, not independent copies of bundle state.
    /// INFERRED: removed/missing records are omitted from featured results.
    pub featured_ids: Vec<i32>,
}

impl HousingBundles {
    /// The bundles that contain a decor, in ascending order.
    #[cfg(modern_retail_api)]
    pub fn ids_with_decor(&self, decor_id: i32) -> Vec<i32> {
        let has_decor = |bundle: &HousingBundleInfo| {
            let mut entries = bundle.decor_entries.iter();
            entries.any(|entry| entry.decor_id == f64::from(decor_id))
        };
        let mut ids: Vec<i32> = self
            .records
            .iter()
            .filter(|(_, bundle)| has_decor(bundle))
            .map(|(id, _)| *id)
            .collect();
        ids.sort_unstable();
        ids
    }
}

fn enabled() -> bool {
    true
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HousingBundleInfo {
    #[serde(rename = "productID")]
    pub product_id: f64,
    pub price: f64,
    #[serde(rename = "originalPrice", default)]
    pub original_price: Option<f64>,
    #[serde(rename = "nonDecorProducts", default)]
    pub non_decor_products: Vec<f64>,
    #[serde(rename = "decorEntries", default)]
    pub decor_entries: Vec<HousingBundleDecorEntryInfo>,
    #[serde(rename = "canPreview", default = "enabled")]
    pub can_preview: bool,
    /// Simulator compatibility extension; not a declared HousingBundleInfo field.
    #[serde(skip)]
    pub was_viewed: bool,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HousingBundleDecorEntryInfo {
    #[serde(rename = "decorID")]
    pub decor_id: f64,
    pub quantity: f64,
}
