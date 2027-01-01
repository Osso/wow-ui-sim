#[derive(Clone, Debug, Default)]
pub struct CatalogShopBundleChildInfo {
    pub child_product_id: f64,
    pub display_order: f64,
    pub quantity_in_bundle: f64,
}

#[derive(Clone, Debug, Default)]
pub struct CatalogShopSectionInfo {
    pub id: f64,
    pub display_name: String,
    /// Product IDs in supplied section display order.
    pub product_ids: Vec<i32>,
    pub parent_catalog_shop_category_info_id: Option<f64>,
    pub card_type: Option<String>,
    pub scroll_grid_size: Option<f64>,
    pub should_show_recommendation_opt_out_disclaimer: bool,
}
