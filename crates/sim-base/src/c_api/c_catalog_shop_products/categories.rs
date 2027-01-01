//! INFERRED: host category/navigation snapshots for the selected Catalog Shop.
//! Retail and Forever CatalogShopDocumentation.lua:67-78,100-112,673-685.
use super::*;

#[derive(Clone, Debug, Default)]
pub struct CatalogShopCategoryInfo {
    pub id: i32,
    pub display_name: String,
    pub icon_texture: String,
    pub link_tag: String,
    pub is_disabled: bool,
    pub show_persistent_refund_button: bool,
    pub available: bool,
}

impl CatalogShopProducts {
    pub(crate) fn with_navigation_defaults() -> Self {
        // Migrate the existing example navigation from housing_catalog_state.lua.
        let categories = [
            (18, "All", "all", true),
            (101, "Featured", "featured", true),
            (102, "Decor", "housing", false),
        ]
        .into_iter()
        .map(|(id, name, tag, available)| CatalogShopCategoryInfo {
            id,
            display_name: name.into(),
            link_tag: tag.into(),
            icon_texture: "Interface\\Icons\\INV_Misc_QuestionMark".into(),
            available,
            ..Default::default()
        })
        .collect();
        Self {
            categories,
            #[cfg(not(feature = "client-wrath"))]
            observations: observations::CatalogObservations::with_shipped_balance(),
            ..Default::default()
        }
    }
}
