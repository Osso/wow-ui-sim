//! Products of the housing market, as the shop service supplies them.
use std::collections::HashSet;

fn enabled() -> bool {
    true
}

/// A product that is one piece of decor. Bundles are a separate table.
#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MarketProduct {
    #[serde(rename = "productID")]
    pub product_id: i32,
    #[serde(rename = "decorID")]
    pub decor_id: i32,
    #[serde(rename = "variantIdentifier", default)]
    pub variant_identifier: i32,
    pub price: f64,
    #[serde(rename = "originalPrice", default)]
    pub original_price: Option<f64>,
    #[serde(rename = "canPreview", default = "enabled")]
    pub can_preview: bool,
}

/// The service supplies no product at the start.
#[derive(Clone, Debug, Default)]
pub struct MarketProducts {
    records: Vec<MarketProduct>,
    featured: Vec<i32>,
}

impl MarketProducts {
    pub fn new(records: Vec<MarketProduct>, featured: Vec<i32>) -> Result<Self, String> {
        let mut ids = HashSet::new();
        for record in &records {
            if !ids.insert(record.product_id) {
                return Err(format!("product {} occurs twice", record.product_id));
            }
        }
        if let Some(unknown) = featured.iter().find(|id| !ids.contains(id)) {
            return Err(format!("featured product {unknown} is not in the products"));
        }
        Ok(Self { records, featured })
    }

    /// The featured products in the supplied order.
    pub fn featured(&self) -> impl Iterator<Item = &MarketProduct> {
        self.featured
            .iter()
            .filter_map(|id| self.records.iter().find(|record| record.product_id == *id))
    }

    /// INFERRED: the first supplied product sells a decor that has several variants.
    pub fn for_decor(&self, decor_id: i32) -> Option<&MarketProduct> {
        self.records
            .iter()
            .find(|record| record.decor_id == decor_id)
    }
}

#[cfg(test)]
mod tests {
    use super::{MarketProduct, MarketProducts};

    fn products() -> Vec<MarketProduct> {
        serde_json::from_str(
            r#"[{ "productID": 11, "decorID": 1, "price": 5 },
                { "productID": 12, "decorID": 2, "price": 7, "canPreview": false }]"#,
        )
        .unwrap()
    }

    #[test]
    fn products_answer_by_decor_and_in_the_featured_order() {
        let market = MarketProducts::new(products(), vec![12, 11]).unwrap();
        let featured: Vec<_> = market
            .featured()
            .map(|product| product.product_id)
            .collect();
        assert_eq!(featured, [12, 11]);
        assert_eq!(market.for_decor(2).unwrap().price, 7.0);
        assert!(market.for_decor(3).is_none());
        assert!(market.for_decor(1).unwrap().can_preview);
    }

    #[test]
    fn a_wrong_product_table_is_rejected() {
        assert!(MarketProducts::new(products(), vec![13]).is_err());
        let twice = [products(), products()].concat();
        assert!(MarketProducts::new(twice, vec![]).is_err());
    }
}
