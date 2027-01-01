#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn original_collections() -> WowLuaEnv {
    let ui = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path().unwrap();
    let env = crate::common::blizzard_addon_harness::new_blizzard_addon_env(&ui);
    crate::common::load_game_startup_inventory(&env);
    crate::common::blizzard_addon_harness::load_blizzard_addon_closure_into_env(
        &env,
        &ui,
        &["Blizzard_TransmogShared"],
        &[],
    );
    env
}

#[test]
fn confirmed_wardrobe_favorites_mutate_the_collection() {
    let env = original_collections();
    env.exec(
        r#"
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
    "#,
    )
    .unwrap();
}

#[test]
fn original_preferred_source_uses_collection_policy() {
    let env = original_collections();
    env.exec(SOURCES).unwrap();
    env.state()
        .borrow_mut()
        .transmog_collectable_sources
        .extend([(990101, true), (990102, false)]);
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
    for id = 990101, 990102 do
        local row = C_TransmogCollection.GetAppearanceInfoBySource(id)
        assert(C_TransmogCollection.PlayerKnowsSource(id) == row.sourceIsKnown, id)
    end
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
fn source_without_supplied_policy_has_no_conditions() {
    let env = original_collections();
    env.exec(SOURCES).unwrap();
    env.exec(
        r#"
        local C = C_TransmogCollection
        A_Admin.AddTransmog(990101)
        A_Admin.RemoveTransmog(990102)
        for id, collected in pairs({[990101] = true, [990102] = false}) do
            local known, collect = C.PlayerCanCollectSource(id)
            assert(known and collect, id)
            assert(C.PlayerKnowsSource(id) == collected, id)
            assert(C.GetAppearanceInfoBySource(id).sourceIsKnown == collected, id)
        end
        local known, collect = C.PlayerCanCollectSource(990999)
        assert(not known and not collect)
        "#,
    )
    .unwrap();
}

#[test]
fn renown_reward_illusion_uses_the_matching_source() {
    let env = original_collections();
    supply_illusions(&env);
    env.exec("assert(C_TransmogCollection.GetIllusionInfo(601).icon == 132261)")
        .unwrap();
    env.exec(r#"
        A_Admin.SetCollectionObservation('{"illusionStrings":{"601":{"name":"Amber","hyperlink":"enchant:601","sourceText":"Trial A"},"602":{"name":"Azure","hyperlink":"enchant:602"}}}')
    "#).unwrap();
    env.exec(ILLUSIONS).unwrap();
}

fn supply_illusions(env: &WowLuaEnv) {
    use wow_ui_sim::c_api::IllusionInfo;
    env.state().borrow_mut().transmog_illusions = vec![
        IllusionInfo {
            category: Some(14),
            visual_id: 501,
            source_id: 601,
            icon: 132261,
            is_collected: true,
            is_usable: true,
            is_hide_visual: false,
        },
        IllusionInfo {
            category: Some(13),
            visual_id: 502,
            source_id: 602,
            icon: 132262,
            is_collected: false,
            is_usable: false,
            is_hide_visual: true,
        },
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

#[cfg(feature = "client-retail")]
#[test]
fn original_wardrobe_acquisition_tooltip_and_artifact_pair() {
    let env = original_collections();
    env.exec(WARDROBE_ACQUISITION).unwrap();
    env.state()
        .borrow_mut()
        .transmog_collectable_sources
        .extend([(990101, false), (990102, true), (990103, true)]);
    env.exec(WARDROBE_PAIR).unwrap();
}

#[cfg(feature = "client-retail")]
const WARDROBE_ACQUISITION: &str = r#"
    A_Admin.AddTransmogAppearance(990101, 1, 6948)
    A_Admin.AddTransmogAppearance(990102, 4, 7005)
    A_Admin.AddTransmogAppearance(990103, 4, 25)
    A_Admin.SetCollectionObservation([=[{"wardrobeAcquisition":{"fallbackWeaponSourceId":990102,"sources":{
      "990101":{"artifact":{"name":"Amber Edge","hyperlink":"item:6948"},"pairedSourceId":990102,"holiday":"Winter Veil","drops":[{"instance":"North Keep","instanceType":1,"tiers":["Northern"],"encounter":"Ice Lord","difficulties":["Heroic"]}]},
      "990102":{"artifact":{"name":"Azure Edge","hyperlink":"item:7005"},"holiday":"Brewfest","drops":[{"instance":"South Keep","instanceType":2,"tiers":["Southern"],"encounter":"Fire Lord","difficulties":["Mythic"]}]}
    }}}]=])
    local api = C_TransmogCollection
    local tooltip = {lines={}}
    function tooltip:ClearLines() self.lines = {} end
    function tooltip:AddLine(text) table.insert(self.lines, text) end
    function tooltip:Show() self.shown = true end
    local function tooltipFor(source, collected)
        CollectionWardrobeUtil.SetAppearanceTooltip(tooltip, {selectedIndex=1, inLegionArtifactCategory=true, sources={
            {sourceID=source, visualID=source, name='Base', quality=2, isCollected=collected, sourceType=TRANSMOG_SOURCE_BOSS_DROP}}})
        assert(tooltip.shown)
        return table.concat(tooltip.lines, '\n')
    end
    local first, second = tooltipFor(990101,false), tooltipFor(990102,false)
    assert(first:find('Amber Edge',1,true) and first:find('Ice Lord',1,true) and first:find('Heroic',1,true),first)
    assert(second:find('Azure Edge',1,true) and second:find('Fire Lord',1,true) and second:find('Mythic',1,true),second)
    assert(tooltipFor(990101,true):find('Winter Veil',1,true))
    assert(tooltipFor(990102,true):find('Brewfest',1,true))
    local name, link = api.GetArtifactAppearanceStrings(990101)
    assert(name == 'Amber Edge' and link == 'item:6948')
    assert(api.GetAppearanceSourceDrops(990103) == nil and api.GetSourceRequiredHoliday(990103) == nil)
    assert(api.GetArtifactAppearanceStrings(990103) == nil)
"#;

#[cfg(feature = "client-retail")]
const WARDROBE_PAIR: &str = r#"
    local api = C_TransmogCollection
    local none, paired = Constants.Transmog.NoTransmogID, Constants.Transmog.MainHandTransmogIsPairedWeapon
    local list = {}
    for i=1,INVSLOT_OFFHAND do list[i] = ItemUtil.CreateItemTransmogInfo(none,none,none) end
    list[INVSLOT_MAINHAND] = ItemUtil.CreateItemTransmogInfo(990101,paired,none)
    list[INVSLOT_OFFHAND] = ItemUtil.CreateItemTransmogInfo(990102,none,none)
    assert(not TransmogUtil.IsValidItemTransmogInfoList(list))
    list[INVSLOT_OFFHAND] = ItemUtil.CreateItemTransmogInfo(990103,none,none)
    assert(TransmogUtil.IsValidItemTransmogInfoList(list))
    assert(api.GetPairedArtifactAppearance(990101) == 990102 and api.GetPairedArtifactAppearance(990102) == nil)
    local location = TransmogUtil.GetTransmogLocation('MAINHANDSLOT', Enum.TransmogType.Appearance, false)
    local source, visual = TransmogUtil.GetWeaponInfoForEnchant(location)
    assert(source == 990102 and visual == api.GetAppearanceSourceInfo(990102).itemAppearanceID)
    A_Admin.SetCollectionObservation('{"wardrobeAcquisition":{"fallbackWeaponSourceId":990103}}')
    source, visual = TransmogUtil.GetWeaponInfoForEnchant(location)
    assert(source == 990103 and visual == api.GetAppearanceSourceInfo(990103).itemAppearanceID)
    A_Admin.SetCollectionObservation('{}')
    assert(api.GetAppearanceSourceInfo(api.GetFallbackWeaponAppearance()).canHaveIllusion)
"#;

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_wardrobe_acquisition_sources_are_distinct() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"
        A_Admin.AddTransmogAppearance(990101, 1, 6948)
        A_Admin.AddTransmogAppearance(990102, 4, 7005)
        A_Admin.SetCollectionObservation([=[{"wardrobeAcquisition":{"fallbackWeaponSourceId":990102,"sources":{
          "990101":{"artifact":{"name":"Amber","hyperlink":"item:6948"},"pairedSourceId":990102,"holiday":"Winter Veil","drops":[{"instance":"North","instanceType":1,"tiers":[],"encounter":"Ice","difficulties":[]}]},
          "990102":{"artifact":{"name":"Azure","hyperlink":"item:7005"},"holiday":"Brewfest","drops":[{"instance":"South","instanceType":2,"tiers":[],"encounter":"Fire","difficulties":[]}]}}}}]=])
        local api = C_TransmogCollection
        assert(api.GetArtifactAppearanceStrings(990101) == 'Amber' and api.GetArtifactAppearanceStrings(990102) == 'Azure')
        assert(api.GetSourceRequiredHoliday(990101) == 'Winter Veil' and api.GetSourceRequiredHoliday(990102) == 'Brewfest')
        assert(api.GetAppearanceSourceDrops(990101)[1].instance == 'North' and api.GetAppearanceSourceDrops(990102)[1].instance == 'South')
        assert(api.GetPairedArtifactAppearance(990101) == 990102 and api.GetPairedArtifactAppearance(990102) == nil)
        assert(api.GetFallbackWeaponAppearance() == 990102)
        A_Admin.SetCollectionObservation('{"wardrobeAcquisition":{"fallbackWeaponSourceId":990101}}')
        assert(api.GetFallbackWeaponAppearance() == 990101)
    "#).unwrap();
}
