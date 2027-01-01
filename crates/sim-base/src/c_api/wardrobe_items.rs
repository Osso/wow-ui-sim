//! Item facts of wardrobe sources: name, quality and the class that shows them.

#[cfg(any(modern_retail_api, feature = "client-mists"))]
use crate::c_api::c_transmog_collection::AppearanceSourceInfo;
#[cfg(any(modern_retail_api, feature = "client-mists"))]
use sim_data_profile::wardrobe::WardrobeSource;

#[cfg(any(modern_retail_api, feature = "client-mists"))]
pub fn source_info(source: &WardrobeSource, collected: bool) -> AppearanceSourceInfo {
    AppearanceSourceInfo {
        category: source.category,
        item_appearance_id: i64::from(source.visual),
        can_have_illusion: matches!(source.inventory_type, 13 | 17 | 21 | 22),
        icon: source.icon,
        is_collected: collected,
        item_link: format!("item:{}", source.item),
        transmoglink: String::new(),
        source_type: (source.source_type != 0).then_some(source.source_type),
        item_subclass: source.subclass,
        ignore_model_attachment_checks_for_illusion: false,
    }
}
