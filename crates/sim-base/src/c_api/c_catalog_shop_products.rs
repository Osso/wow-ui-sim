//! Typed catalog product DTO inputs and fresh Lua snapshots.
//! Cached number fields remain f64; texture kits/atlases are strings.
//! Restrictions and purchase behavior are outside this DTO surface.

use std::collections::HashMap;

pub mod categories;
pub mod layout;
#[cfg(not(feature = "client-wrath"))]
pub mod observations;
#[cfg(feature = "client-ptr")]
pub mod ptr_purchase;
pub use categories::CatalogShopCategoryInfo;
pub use layout::{CatalogShopBundleChildInfo, CatalogShopSectionInfo};

/// Explicit per-environment inputs; no built-in storefront products.
#[derive(Clone, Debug, Default)]
pub struct CatalogShopProducts {
    pub categories: Vec<CatalogShopCategoryInfo>,
    pub products: HashMap<i32, CatalogShopProductInfo>,
    pub displays: HashMap<i32, CatalogShopProductDisplayInfo>,
    pub bundle_children: HashMap<i32, Vec<CatalogShopBundleChildInfo>>,
    pub sections: HashMap<(i32, i32), CatalogShopSectionInfo>,
    /// INFERRED host "new" labels in display order, independent of ownership.
    pub new_product_ids: Vec<i32>,
    #[cfg(not(feature = "client-wrath"))]
    pub observations: observations::CatalogObservations,
    #[cfg(feature = "client-ptr")]
    pub balance_requests: ptr_purchase::BalanceRequests,
}

#[derive(Clone, Debug, Default)]
pub struct CatalogShopProductInfo {
    pub catalog_shop_product_id: f64,
    pub name: String,
    pub r#type: Option<String>,
    pub description: String,
    pub icon_texture: String,
    pub is_fully_owned: bool,
    pub is_purchase_pending: bool,
    pub refundable: bool,
    pub price: String,
    pub original_price: String,
    pub discount_percentage: f64,
    pub item_id: f64,
    pub mount_id: f64,
    pub mount_type_name: String,
    pub species_id: f64,
    pub transmog_set_id: f64,
    pub item_modified_appearance_id: f64,
    pub sub_items: Vec<CatalogShopSubItemInfo>,
    pub sub_items_loaded: bool,
    pub background_texture: String,
    pub foreground_texture: Option<String>,
    pub small_card_bg_texture: Option<String>,
    pub small_card_fg_texture: Option<String>,
    pub wide_card_bg_texture: Option<String>,
    pub wide_card_fg_texture: Option<String>,
    pub preview_icon_texture: Option<String>,
    pub optional_wide_card_background_texture: Option<String>,
    pub is_bundle: bool,
    pub bundle_children_size: f64,
    pub license_term_type: f64,
    pub license_term_duration: f64,
    pub virtual_currencies: Vec<CatalogShopVirtualCurrency>,
    pub is_hidden: bool,
    pub is_mystery: bool,
    pub has_pending_orders: bool,
    pub num_bundle_detail_cards: f64,
    pub is_dynamically_discounted: bool,
    pub should_show_original_price: bool,
    pub wide_card_bg_override_product_url: Option<String>,
    pub preview_bg_override_product_url: Option<String>,
    pub preview_small_bg_override_product_url: Option<String>,
    pub decor_quantity: Option<DecorQuantity>,
    pub is_vc_product: bool,
    pub contains_housing_item: bool,
    pub deferred_game_time_days: f64,
}

#[derive(Clone, Debug, Default)]
pub struct CatalogShopProductDisplayInfo {
    pub default_preview_model_scene_id: f64,
    pub default_card_model_scene_id: f64,
    pub default_wide_card_model_scene_id: f64,
    pub item_id: f64,
    pub override_preview_model_scene_id: Option<f64>,
    pub override_card_model_scene_id: Option<f64>,
    pub override_wide_card_model_scene_id: Option<f64>,
    pub creature_display_info_ids: Vec<f64>,
    pub spell_visual_ids: Vec<f64>,
    pub main_hand_item_modified_appearance_id: Option<f64>,
    pub off_hand_item_modified_appearance_id: Option<f64>,
    pub item_modified_appearance_ids: Vec<f64>,
    pub icon_file_data_id: Option<f64>,
    pub icon_texture_kit: Option<String>,
    pub product_type: Option<String>,
    pub item_description: Option<String>,
    pub has_unknown_license: bool,
    pub product_pmt_url: Option<String>,
    pub additional_product_pmt_urls: Vec<String>,
    pub other_product_image_atlas_name: Option<String>,
    pub other_product_game_title_base_tag: Option<String>,
    pub other_product_game_type: Option<String>,
    pub custom_looping_sound_start: Option<f64>,
    pub custom_looping_sound_middle: Option<f64>,
    pub custom_looping_sound_end: Option<f64>,
    pub special_actor_id_1: Option<String>,
    pub special_actor_id_2: Option<String>,
    pub special_actor_id_3: Option<String>,
    pub special_actor_id_4: Option<String>,
    pub special_actor_id_5: Option<String>,
    pub game_flavor_id: Option<f64>,
    pub decor_file_data_id: Option<f64>,
    pub quantity: Option<f64>,
    pub house_texture_atlas: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct CatalogShopSubItemInfo {
    pub name: String,
    pub item_id: f64,
    pub item_appearance_id: f64,
    pub inv_type: String,
    pub quality: i32,
}

#[derive(Clone, Debug, Default)]
pub struct CatalogShopVirtualCurrency {
    pub amount: f64,
    pub currency_code: String,
}

#[derive(Clone, Debug, Default)]
pub struct DecorQuantity {
    pub placed_quantity: f64,
    pub stored_quantity: f64,
}
