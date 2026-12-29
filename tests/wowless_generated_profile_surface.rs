//! Regression coverage for product-declared modern namespace publication.
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn declared_modern_surface_returns_state_backed_values() {
    let env = WowLuaEnv::new().expect("create bare simulator environment");
    let script = r#"
        local function expect_function(name, namespace, field)
            local ns = rawget(_G, namespace)
            assert(type(ns) == 'table', namespace .. ' namespace missing')
            assert(type(rawget(ns, field)) == 'function', name .. ' missing')
        end

        local retail = {retail}
        if not retail then
            for _, field in ipairs({
                'IsLinearEnabledOnStart',
                'IsOutlineModeSupported',
                'IsPBRWaterSupported',
                'IsSecondaryLightingSupported',
            }) do
                expect_function('C_VideoOptions.' .. field, 'C_VideoOptions', field)
                local result = C_VideoOptions[field]()
                assert(type(result) == 'boolean', field .. ' must return boolean')
                assert(select('#', C_VideoOptions[field]()) == 1, field .. ' arity')
            end
            expect_function('C_MountJournal.MountEquipmentAvailable', 'C_MountJournal', 'MountEquipmentAvailable')
            expect_function('C_MountJournal.HasDisplayableMount', 'C_MountJournal', 'HasDisplayableMount')
            expect_function('C_ToyBoxInfo.HasAnyToy', 'C_ToyBoxInfo', 'HasAnyToy')
            expect_function('C_HeirloomInfo.HeirloomsAvailable', 'C_HeirloomInfo', 'HeirloomsAvailable')
            expect_function('C_WarbandScene.WarbandScenesAvailable', 'C_WarbandScene', 'WarbandScenesAvailable')
            expect_function('C_TransmogCollection.HasAnyAppearance', 'C_TransmogCollection', 'HasAnyAppearance')
            expect_function('C_TransmogSets.HasAnyValidSets', 'C_TransmogSets', 'HasAnyValidSets')
            expect_function('C_DateAndTime.IsDayTime', 'C_DateAndTime', 'IsDayTime')
            expect_function('C_SeasonInfo.GetTimeUntilCurrentPVPSeasonEnd', 'C_SeasonInfo', 'GetTimeUntilCurrentPVPSeasonEnd')
            expect_function('C_GameRules.IsHardcoreActive', 'C_GameRules', 'IsHardcoreActive')
            assert(type(C_DateAndTime.IsDayTime()) == 'boolean')
            assert(type(C_SeasonInfo.GetTimeUntilCurrentPVPSeasonEnd()) == 'number')
            assert(type(C_GameRules.IsHardcoreActive()) == 'boolean')
            assert(type(C_MountJournal.MountEquipmentAvailable()) == 'boolean')
            assert(type(C_MountJournal.HasDisplayableMount()) == 'boolean')
            assert(type(C_ToyBoxInfo.HasAnyToy()) == 'boolean')
            assert(type(C_HeirloomInfo.HeirloomsAvailable()) == 'boolean')
            assert(type(C_WarbandScene.WarbandScenesAvailable()) == 'boolean')
            assert(type(C_TransmogCollection.HasAnyAppearance()) == 'boolean')
            assert(type(C_TransmogSets.HasAnyValidSets()) == 'boolean')
            expect_function('C_GameRules.IsSelfFoundAllowed', 'C_GameRules', 'IsSelfFoundAllowed')
            expect_function('C_GameRules.IsSDHDToggleEnabled', 'C_GameRules', 'IsSDHDToggleEnabled')
            expect_function('C_GameRules.AccountHasSDEnabled', 'C_GameRules', 'AccountHasSDEnabled')
            expect_function('C_GameRules.SetSDHDToggleValue', 'C_GameRules', 'SetSDHDToggleValue')
            assert(type(C_GameRules.IsSelfFoundAllowed()) == 'boolean')
            assert(type(C_GameRules.IsSDHDToggleEnabled()) == 'boolean')
            assert(type(C_GameRules.AccountHasSDEnabled()) == 'boolean')
        else
            assert(C_MountJournal.MountEquipmentAvailable == nil)
            assert(C_MountJournal.HasDisplayableMount == nil)
            assert(C_ToyBoxInfo.HasAnyToy == nil)
            assert(C_HeirloomInfo.HeirloomsAvailable == nil)
            assert(C_WarbandScene.WarbandScenesAvailable == nil)
            assert(C_TransmogCollection.HasAnyAppearance == nil)
            assert(C_GameRules.IsHardcoreActive == nil)
            assert(C_GameRules.IsSelfFoundAllowed == nil)
            assert(C_GameRules.IsSDHDToggleEnabled == nil)
            assert(C_GameRules.AccountHasSDEnabled == nil)
            assert(C_GameRules.SetSDHDToggleValue == nil)
        end
        if not retail then
            local forever = {forever}
            assert(C_VideoOptions.IsLinearEnabledOnStart() == forever)
            assert(C_VideoOptions.IsOutlineModeSupported() == (not forever))
            assert(C_VideoOptions.IsPBRWaterSupported() == forever)
            assert(C_VideoOptions.IsSecondaryLightingSupported() == forever)
            assert(C_VideoOptions.AreHighResTexturesAvailable() == false)
            assert(C_MountJournal.MountEquipmentAvailable() == (not forever))
            assert(C_HeirloomInfo.HeirloomsAvailable() == (not forever))
            assert(C_WarbandScene.WarbandScenesAvailable() == (not forever))
            assert(C_MountJournal.HasDisplayableMount() == true)
            assert(C_ToyBoxInfo.HasAnyToy() == (not forever), 'default toys')
            assert(C_TransmogCollection.HasAnyAppearance() == true)
        end
        "#;
    let forever = if cfg!(feature = "client-wowforever") {
        "true"
    } else {
        "false"
    };
    let retail = if cfg!(feature = "client-retail") {
        "true"
    } else {
        "false"
    };
    env.exec(
        &script
            .replace("{forever}", forever)
            .replace("{retail}", retail),
    )
    .expect("declared modern namespace surface");
}

/// The default data of Forever has no toy, so the test gives it some.
#[cfg(feature = "client-wowforever")]
#[test]
fn has_any_toy_reads_the_collected_toys() {
    let env = WowLuaEnv::new().expect("create bare simulator environment");
    crate::common::collection_rows::supply_toys(&env);
    assert!(env.eval::<bool>("return C_ToyBoxInfo.HasAnyToy()").unwrap());
}

#[cfg(feature = "client-wowforever")]
#[test]
fn raid_list_status_projection_tracks_supplied_input() {
    let env = WowLuaEnv::new().expect("create bare simulator environment");
    env.exec(
        r#"
        assert(type(C_PartyInfo.IsRaidListSupported) == 'function')
        assert(type(C_PartyInfo.IsRaidListEnabled) == 'function')
        A_Admin.SetRaidListStatus(false, false)
        assert(C_PartyInfo.IsRaidListSupported() == false and C_PartyInfo.IsRaidListEnabled() == false)
        A_Admin.SetRaidListStatus(true, false)
        assert(C_PartyInfo.IsRaidListSupported() == true and C_PartyInfo.IsRaidListEnabled() == false)
        A_Admin.SetRaidListStatus(true, true)
        assert(C_PartyInfo.IsRaidListSupported() == true and C_PartyInfo.IsRaidListEnabled() == true)
        "#,
    )
    .expect("raid list status projection");
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn daylight_projection_tracks_supplied_input() {
    let env = WowLuaEnv::new().expect("create bare simulator environment");
    env.exec(
        r#"
        if C_DateAndTime.IsDayTime then
            assert(C_DateAndTime.IsDayTime() == false)
            A_Admin.SetDayTime(true)
            assert(C_DateAndTime.IsDayTime() == true)
            A_Admin.SetDayTime(false)
            assert(C_DateAndTime.IsDayTime() == false)
        end
        "#,
    )
    .expect("daylight projection");
}

#[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
#[test]
fn game_rule_queries_track_supplied_rule_values() {
    let env = WowLuaEnv::new().expect("create bare simulator environment");
    env.exec(
        r#"
        A_Admin.SetGameRule('SelfFoundAllowed', 0)
        assert(C_GameRules.IsSelfFoundAllowed() == false)
        A_Admin.SetGameRule('SelfFoundAllowed', 1)
        assert(C_GameRules.IsSelfFoundAllowed() == true)
        A_Admin.SetGameRule(22, 0)
        assert(C_GameRules.IsSelfFoundAllowed() == false)
        A_Admin.SetGameRule(22, 1)
        assert(C_GameRules.IsSelfFoundAllowed() == true)
        if C_GameRules.IsHardcoreActive then
            A_Admin.SetGameRule('HardcoreRuleset', 0)
            assert(C_GameRules.IsHardcoreActive() == false)
            A_Admin.SetGameRule('HardcoreRuleset', 1)
            assert(C_GameRules.IsHardcoreActive() == true)
            A_Admin.SetGameRule(10, 0)
            assert(C_GameRules.IsHardcoreActive() == false)
            A_Admin.SetGameRule(10, 1)
            assert(C_GameRules.IsHardcoreActive() == true)
        end
        "#,
    )
    .expect("game rule queries");
}

#[cfg(feature = "client-wowforever")]
#[test]
fn transmog_set_availability_tracks_supplied_catalog() {
    let env = WowLuaEnv::new().expect("create bare simulator environment");
    env.exec(
        r#"
        assert(C_TransmogSets.HasAnyValidSets() == false)
        A_Admin.SetTransmogSetCatalog({
            { setID = 1, name = 'Generated Set', collected = true, validForCharacter = true },
        })
        assert(C_TransmogSets.HasAnyValidSets() == true)
        A_Admin.SetTransmogSetCatalog({
            { setID = 2, name = 'Invalid Set', collected = true, validForCharacter = false },
        })
        assert(C_TransmogSets.HasAnyValidSets() == false)
        "#,
    )
    .expect("transmog set availability projection");
}

#[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
#[test]
fn collection_predicates_follow_supplied_collection_state() {
    let env = WowLuaEnv::new().expect("create bare simulator environment");
    {
        let mut state = env.state().borrow_mut();
        state.world.mounts.clear();
        state.world.toys.clear();
        state.world.transmog_appearances.clear();
    }
    env.exec(
        r#"
        assert(C_MountJournal.HasDisplayableMount() == false)
        assert(C_ToyBoxInfo.HasAnyToy() == false)
        assert(C_TransmogCollection.HasAnyAppearance() == false)
        "#,
    )
    .expect("cleared collection state must disable collected predicates");
}

#[test]
fn build_identity_functions_match_profile() {
    let env = WowLuaEnv::new().expect("create bare simulator environment");
    // PTR 12.1.7.70668: IsTestBuild, IsPublicTestClient and IsPublicBuild are true.
    let ptr = cfg!(feature = "client-ptr");
    let linux_client = if cfg!(target_os = "linux") {
        "true"
    } else {
        "false"
    };
    env.exec(&format!(
        "assert(IsTestBuild() == {ptr});\
         assert(IsPublicTestClient() == {ptr});\
         assert(IsBetaBuild() == false);\
         assert(IsPublicBuild() == true);\
         assert(IsDebugBuild() == false);\
         assert(IsLinuxClient() == {linux_client})"
    ))
    .expect("profile build identity values");
}
