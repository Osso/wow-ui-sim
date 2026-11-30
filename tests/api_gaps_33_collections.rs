#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn original_collections() -> WowLuaEnv {
    let ui = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path().unwrap();
    let env = crate::common::blizzard_addon_harness::new_blizzard_addon_env(&ui);
    crate::common::load_game_startup_inventory(&env);
    crate::common::blizzard_addon_harness::load_blizzard_addon_closure_into_env(
        &env, &ui, &["Blizzard_TransmogShared"], &[],
    );
    env
}

#[test]
fn confirmed_wardrobe_favorites_mutate_the_collection() {
    let env = original_collections();
    env.exec(r#"
        A_Admin.SetCollectionObservation('{}')
        TransmogUtil.ToggleFavorite(70001, true, nil, true)
        assert(C_TransmogCollection.GetIsAppearanceFavorite(70001))
        assert(not C_TransmogCollection.GetIsAppearanceFavorite(70002))
        assert(C_TransmogCollection.HasFavorites())
        TransmogUtil.ToggleFavorite(70002, true, nil, true)
        TransmogUtil.ToggleFavorite(70001, false, nil, true)
        assert(not C_TransmogCollection.GetIsAppearanceFavorite(70001))
        assert(C_TransmogCollection.GetIsAppearanceFavorite(70002))
        TransmogUtil.ToggleFavorite(70002, false, nil, true)
        assert(not C_TransmogCollection.HasFavorites())
    "#).unwrap();
}

#[test]
fn original_preferred_source_uses_collection_policy() {
    let env = original_collections();
    env.exec(SOURCES).unwrap();
    env.state().borrow_mut().transmog_collectable_sources.extend([(990101, true), (990102, false)]);
    env.exec(PREFERRED).unwrap();
}

const SOURCES: &str = r#"
    A_Admin.AddTransmogAppearance(990101, 1, 6948)
    A_Admin.AddTransmogAppearance(990102, 4, 7005)
"#;

const PREFERRED: &str = r#"
    assert(C_TransmogCollection.GetCategoryForItem(990101) == 1)
    assert(C_TransmogCollection.GetCategoryForItem(990102) == 4)
    assert(C_TransmogCollection.GetCategoryForItem(990999) == nil)
    local known, collect = C_TransmogCollection.PlayerCanCollectSource(990101)
    assert(known and collect)
    local known, collect = C_TransmogCollection.PlayerCanCollectSource(990102)
    assert(known and not collect)
    A_Admin.SetCollectionObservation([=[{"accountCollectableSources":[990102],"appearanceDetails":{
      "990101":{"sourceIsCollectedPermanent":true,"sourceIsCollectedConditional":false,"meetsTransmogPlayerCondition":true,"appearanceHasAnyNonLevelRequirements":false,"appearanceMeetsNonLevelRequirements":true,"appearanceIsUsable":true,"sourceIsKnown":true,"canDisplayOnPlayer":true,"isAnySourceValidForPlayer":true},
      "990102":{"sourceIsCollectedPermanent":true,"sourceIsCollectedConditional":false,"meetsTransmogPlayerCondition":false,"appearanceHasAnyNonLevelRequirements":true,"appearanceMeetsNonLevelRequirements":false,"appearanceIsUsable":false,"sourceIsKnown":true,"canDisplayOnPlayer":false,"isAnySourceValidForPlayer":false}}}]=])
    local first = C_TransmogCollection.GetAppearanceInfoBySource(990101)
    local second = C_TransmogCollection.GetAppearanceInfoBySource(990102)
    assert(first.appearanceID ~= second.appearanceID and first.appearanceIsUsable and not second.appearanceIsUsable)
    assert(first.appearanceNumSources == 1 and first.sourceIsCollectedPermanent)
    local source, known, collect = CollectionWardrobeUtil.GetPreferredSourceID(990101)
    assert(source == 990101 and known and collect)
    local source, known, collect = CollectionWardrobeUtil.GetPreferredSourceID(990102)
    assert(source == 990102 and known and not collect)
    local known, collect = C_TransmogCollection.AccountCanCollectSource(990102)
    assert(known and collect)
    local known, collect = C_TransmogCollection.AccountCanCollectSource(990999)
    assert(not known and not collect)
"#;

#[test]
fn renown_reward_illusion_uses_the_matching_source() {
    let env = original_collections();
    supply_illusions(&env);
    env.exec("assert(C_TransmogCollection.GetIllusionInfo(601).icon == 132261)").unwrap();
    env.exec(r#"
        A_Admin.SetCollectionObservation('{"illusionStrings":{"601":{"name":"Amber","hyperlink":"enchant:601","sourceText":"Trial A"},"602":{"name":"Azure","hyperlink":"enchant:602"}}}')
    "#).unwrap();
    env.exec(ILLUSIONS).unwrap();
}

fn supply_illusions(env: &WowLuaEnv) {
    use wow_ui_sim::c_api::IllusionInfo;
    env.state().borrow_mut().transmog_illusions = vec![
        IllusionInfo { category: 14, visual_id: 501, source_id: 601, icon: 132261, is_collected: true, is_usable: true, is_hide_visual: false },
        IllusionInfo { category: 13, visual_id: 502, source_id: 602, icon: 132262, is_collected: false, is_usable: false, is_hide_visual: true },
    ];
}

const ILLUSIONS: &str = r#"
    local icon, name = RenownRewardUtil.GetUnformattedRenownRewardInfo({transmogIllusionSourceID=601})
    assert(icon == 132261 and name == 'Amber')
    icon, name = RenownRewardUtil.GetUnformattedRenownRewardInfo({transmogIllusionSourceID=602})
    assert(icon == 132262 and name == 'Azure')
    local row = C_TransmogCollection.GetIllusionInfo(602)
    assert(row.sourceID == 602 and row.visualID == 502 and not row.isCollected and row.isHideVisual)
    local name, link, source = C_TransmogCollection.GetIllusionStrings(601)
    assert(name == 'Amber' and link == 'enchant:601' and source == 'Trial A')
    local name, link, source = C_TransmogCollection.GetIllusionStrings(602)
    assert(name == 'Azure' and link == 'enchant:602' and source == nil)
    assert(C_TransmogCollection.GetIllusionInfo(999) == nil)
    assert(C_TransmogCollection.GetIllusionStrings(999) == nil)
"#;
