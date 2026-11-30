#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[test]
fn original_reagent_consumer_distinguishes_currency_and_item_links() {
    use crate::common::blizzard_addon_harness::{
        load_blizzard_addon_closure_into_env, new_blizzard_addon_env,
    };
    let cache = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path().unwrap();
    let env = new_blizzard_addon_env(&cache);
    crate::common::load_game_startup_inventory(&env);
    load_blizzard_addon_closure_into_env(&env, &cache, &["Blizzard_ProfessionsTemplates"], &[]);
    env.exec(r#"
        assert(C_AddOns.IsAddOnLoaded('Blizzard_ProfessionsTemplates'))
        local badge = Professions.CreateReagentFromLink('|cnIQ1:|Hcurrency:1166:5|h[Timewarped Badge]|h|r')
        local other = Professions.CreateReagentFromLink('|cnIQ1:|Hcurrency:2003:2|h[Dragon Isles Supplies]|h|r')
        local item = Professions.CreateReagentFromLink('|Hitem:6948::::::::|h[Hearthstone]|h')
        assert(badge.currencyID == 1166 and badge.itemID == nil)
        assert(other.currencyID == 2003 and other.itemID == nil)
        assert(item.itemID == 6948 and item.currencyID == nil)
    "#).unwrap();
}
