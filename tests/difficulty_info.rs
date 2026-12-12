//! `GetDifficultyInfo` / `IsLegacyDifficulty` (InstanceDocumentation.lua,
//! Retail) over the pinned Retail 12.1.5.70961 Difficulty DB2 rows.
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use crate::common;
#[cfg(feature = "client-retail")]
use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(feature = "client-wowforever")]
const SUPPLIED_DIFFICULTIES: &str = r#"
    assert(select('#', GetDifficultyInfo(710001)) == 0)
    A_Admin.SetDifficultyInfoObservations([=[[
        {"difficultyID":710001,"name":"Small scenario","instanceType":"party",
         "isHeroic":true,"isChallengeMode":false,"displayHeroic":true,
         "displayMythic":false,"isLFR":false,"minPlayers":3,"maxPlayers":5,"isUserSelectable":true},
        {"difficultyID":710002,"name":"Large scenario","instanceType":"raid",
         "isHeroic":false,"isChallengeMode":false,"displayHeroic":false,
         "displayMythic":true,"toggleDifficultyID":710001,"isLFR":true,
         "minPlayers":10,"maxPlayers":20,"isUserSelectable":false}
    ]]=])
    local first, second = {GetDifficultyInfo(710001)}, {GetDifficultyInfo(710002)}
    assert(first[1] == 'Small scenario' and first[2] == 'party' and first[7] == nil)
    assert(first[3] and first[5] and not first[4] and not first[6] and not first[8])
    assert(first[9] == 3 and first[10] == 5 and first[11])
    assert(second[1] == 'Large scenario' and second[2] == 'raid' and second[7] == 710001)
    assert(not second[3] and not second[4] and not second[5] and second[6] and second[8])
    assert(second[9] == 10 and second[10] == 20 and not second[11])
    assert(DifficultyUtil.GetMaxPlayers(710001) == 5)
    assert(DifficultyUtil.GetMaxPlayers(710002) == 20)
    assert(not pcall(A_Admin.SetDifficultyInfoObservations, '[{"difficultyID":710001}]'))
    assert(GetDifficultyInfo(710001) == 'Small scenario')
    A_Admin.SetDifficultyInfoObservations('[]')
    assert(select('#', GetDifficultyInfo(710001)) == 0)
"#;

#[test]
fn original_difficulty_util_reads_distinct_max_player_counts() {
    common::blizzard_addon_harness::with_blizzard_addon_smoke_shape(
        &["Blizzard_FrameXMLUtil"],
        &[],
        |env, loaded| {
            assert!(loaded.iter().any(|name| name == "Blizzard_FrameXMLUtil"));
            #[cfg(feature = "client-retail")]
            env.exec("assert(DifficultyUtil.GetMaxPlayers(2) == 5); assert(DifficultyUtil.GetMaxPlayers(16) == 20)").unwrap();
            #[cfg(feature = "client-wowforever")]
            env.exec(SUPPLIED_DIFFICULTIES).unwrap();
        },
    );
}

#[cfg(feature = "client-retail")]
const DIFFICULTY_ROWS: &str = r#"
    local function info(id) return { GetDifficultyInfo(id) } end
    local heroic = info(2)
    assert(heroic[1] == "Heroic" and heroic[2] == "party")
    assert(heroic[3] == true and heroic[5] == false and heroic[6] == false)
    assert(heroic[7] == nil and heroic[8] == false)
    assert(heroic[9] == 5 and heroic[10] == 5 and heroic[11] == true)
    local mythic = info(16)
    assert(mythic[1] == "Mythic" and mythic[2] == "raid")
    assert(mythic[5] == false and mythic[6] == true)
    assert(mythic[9] == 20 and mythic[10] == 20)
    local raid10 = info(3)
    assert(raid10[1] == "10 Player" and raid10[7] == 5)
    local flexHeroic = info(15)
    assert(flexHeroic[3] == false and flexHeroic[5] == true)
    assert(flexHeroic[9] == 10 and flexHeroic[10] == 30)
    assert(info(7)[8] == true)
    assert(select('#', GetDifficultyInfo(999)) == 0)
"#;

#[cfg(feature = "client-retail")]
const LEGACY_ROWS: &str = r#"
    assert(IsLegacyDifficulty(3) == true)
    assert(IsLegacyDifficulty(9) == true)
    assert(IsLegacyDifficulty(14) == false)
    assert(IsLegacyDifficulty(16) == false)
    assert(IsLegacyDifficulty(999) == nil)
"#;

#[cfg(feature = "client-retail")]
#[test]
fn instance_difficulty_banner_uses_supplied_difficulty_flags() {
    common::with_timeout(120, || {
        let env = WowLuaEnv::new().expect("Lua environment");
        common::load_game_startup_inventory(&env);
        env.sync_addon_names_to_lua();
        env.apply_post_load_workarounds();
        wow_ui_sim::startup::fire_startup_events_for_screen(
            &env,
            wow_ui_sim::screen::ScreenKind::Game,
        );
        env.exec(
            r#"
            A_Admin.SetManualClock(0)
            local banner = MinimapCluster.InstanceDifficulty
            for _, case in ipairs({ { 2, "HeroicTexture" }, { 16, "MythicTexture" } }) do
                A_Admin.SetInstanceInfo("Test Instance", "party", case[1], 5)
                A_Admin.FireEvent("UPDATE_INSTANCE_INFO")
                A_Admin.AdvanceTime(0.3)
                assert(banner.Default[case[2]]:IsShown(), case[2])
                local other = case[2] == "HeroicTexture" and "MythicTexture" or "HeroicTexture"
                assert(not banner.Default[other]:IsShown(), other)
            end
            "#,
        )
        .expect("instance banner textures follow each supplied difficulty");
    });
}

#[cfg(feature = "client-retail")]
#[test]
fn guild_banner_tooltip_tracks_instance_size_and_closes_between_events() {
    let env = WowLuaEnv::new().unwrap();
    common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::settle_headless_startup(&env);
    env.exec("A_Admin.SetInstanceInfo('Test raid', 'raid', 16, 20)")
        .unwrap();
    for size in [12, 17] {
        env.state().borrow_mut().world.instance_group_size = size;
        env.exec(&format!(r#"
            local banner = MinimapCluster.InstanceDifficulty
            A_Admin.FireEvent('GUILD_PARTY_STATE_UPDATED', true)
            assert(banner.Guild:IsShown() and not banner.Default:IsShown())
            banner.Guild:OnEnter()
            assert(GameTooltip:IsShown() and GameTooltip:GetOwner() == banner.Guild)
            assert(GameTooltipTextLeft2:GetText() == '{size}/20 Players')
            assert(GameTooltipTextLeft4:GetText() == GUILD_GROUP)
            assert(GameTooltipTextLeft5:GetText():find('out of {size} players', 1, true))
            banner.Guild:OnLeave()
            A_Admin.FireEvent('GUILD_PARTY_STATE_UPDATED', false)
            assert(not GameTooltip:IsShown() and not banner.Guild:IsShown() and banner.Default:IsShown())
        "#)).unwrap();
    }
}

#[cfg(feature = "client-retail")]
#[test]
fn difficulty_info_reads_the_pinned_difficulty_rows() {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(DIFFICULTY_ROWS).expect("GetDifficultyInfo rows");
    env.exec(LEGACY_ROWS).expect("IsLegacyDifficulty rows");
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_unit_popup_normalizes_supplied_legacy_difficulty() {
    common::blizzard_addon_harness::with_blizzard_addon_smoke_shape(
        &["Blizzard_UnitPopup"],
        &[],
        |env, loaded| {
            assert!(loaded.iter().any(|name| name == "Blizzard_UnitPopup"));
            env.exec(
                r#"
                local function supply(legacy)
                    A_Admin.SetDifficultyInfoObservations(string.format([=[[
                      {"difficultyID":5,"name":"Scenario raid","instanceType":"raid",
                       "isHeroic":true,"isChallengeMode":false,"displayHeroic":true,
                       "displayMythic":false,"isLFR":false,"isUserSelectable":true,
                       "isLegacy":%s}
                    ]]=], tostring(legacy)))
                end
                supply(true)
                assert(NormalizeLegacyDifficultyID(5) == 3)
                supply(false)
                assert(NormalizeLegacyDifficultyID(5) == 5)
                assert(IsLegacyDifficulty(999999) == nil)
            "#,
            )
            .unwrap();
        },
    );
}
