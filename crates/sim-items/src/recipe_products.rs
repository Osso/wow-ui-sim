//! What a recipe item makes. See `docs/specs/tooltip-item-use-line.md`; `tools/gen_recipe_products.py` writes the files.

use crate::item_effect_texts::row;

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
const PRODUCTS: &str = include_str!("../../../data/blizzard/recipe_products/retail.tsv");
#[cfg(feature = "client-wowforever")]
const PRODUCTS: &str = include_str!("../../../data/blizzard/recipe_products/wowforever.tsv");
#[cfg(not(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
)))]
const PRODUCTS: &str = "";

pub struct RecipeProduct {
    pub item: u32,
    pub reagents: Vec<Reagent>,
}

pub struct Reagent {
    /// An item ID, or the name of a currency or of a required slot.
    source: &'static str,
    pub count: u32,
}

impl Reagent {
    pub fn name(&self) -> Option<&'static str> {
        match self.source.parse() {
            Ok(item) => crate::items::get_item(item).map(|item| item.name),
            Err(_) => Some(self.source),
        }
    }
}

pub fn product_of(recipe_item: u32) -> Option<RecipeProduct> {
    let (item, reagents) = row(PRODUCTS, recipe_item)?;
    Some(RecipeProduct {
        item: item.parse().ok()?,
        reagents: reagents.split('|').filter_map(reagent).collect(),
    })
}

fn reagent(entry: &'static str) -> Option<Reagent> {
    let (source, count) = entry.rsplit_once(':')?;
    let count = count.parse().ok()?;
    Some(Reagent { source, count })
}
