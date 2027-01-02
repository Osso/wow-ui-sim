//! What a recipe item makes. See `docs/specs/tooltip-item-use-line.md`; `tools/gen_recipe_products.py` writes the files.

use crate::item_effect_texts::row;

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
const PRODUCTS: &str = include_str!("../../../data/recipe_products/retail.tsv");
#[cfg(feature = "client-wowforever")]
const PRODUCTS: &str = include_str!("../../../data/recipe_products/wowforever.tsv");
#[cfg(not(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
)))]
const PRODUCTS: &str = "";

pub struct RecipeProduct {
    pub item: u32,
    /// Items with their counts.
    pub reagents: Vec<(u32, u32)>,
}

pub fn product_of(recipe_item: u32) -> Option<RecipeProduct> {
    let (item, reagents) = row(PRODUCTS, recipe_item)?;
    let reagent = |pair: &str| {
        let (item, count) = pair.split_once(':')?;
        Some((item.parse().ok()?, count.parse().ok()?))
    };
    Some(RecipeProduct {
        item: item.parse().ok()?,
        reagents: reagents.split_whitespace().filter_map(reagent).collect(),
    })
}
