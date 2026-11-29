#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use crate::common::blizzard_addon_harness::{
    load_blizzard_addon_closure_into_env, new_blizzard_addon_env,
};

#[test]
fn customer_order_favorites_drive_original_recipe_rows() {
    let ui = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path().unwrap();
    let env = new_blizzard_addon_env(&ui);
    crate::common::load_game_startup_inventory(&env);
    load_blizzard_addon_closure_into_env(&env, &ui, &["Blizzard_ProfessionsCustomerOrders"], &[]);
    env.exec(CASE).unwrap();
}

const CASE: &str = r#"
    local a = CreateFromMixins(ProfessionsCustomerOrdersRecipeListElementMixin)
    local b = CreateFromMixins(ProfessionsCustomerOrdersRecipeListElementMixin)
    a.option = {spellID = 365729}
    b.option = {spellID = 365730}
    assert(not a:IsFavorite() and not b:IsFavorite())
    C_CraftingOrders.SetCustomerOptionFavorited(a.option.spellID, true)
    assert(a:IsFavorite() and not b:IsFavorite())
    assert(C_CraftingOrders.GetNumFavoriteCustomerOptions() == 1)
    assert(C_CraftingOrders.HasFavoriteCustomerOptions())
    C_CraftingOrders.SetCustomerOptionFavorited(b.option.spellID, true)
    assert(a:IsFavorite() and b:IsFavorite())
    assert(C_CraftingOrders.GetNumFavoriteCustomerOptions() == 2)
    C_CraftingOrders.SetCustomerOptionFavorited(a.option.spellID, false)
    assert(not a:IsFavorite() and b:IsFavorite())
    C_CraftingOrders.SetCustomerOptionFavorited(b.option.spellID, false)
    assert(C_CraftingOrders.GetNumFavoriteCustomerOptions() == 0)
    assert(not C_CraftingOrders.HasFavoriteCustomerOptions())
"#;
