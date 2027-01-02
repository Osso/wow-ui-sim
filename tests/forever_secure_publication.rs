//! The secure environment of Forever has only what a registration gives it
//! (`docs/specs/forever-secure-publication.md`).
#![cfg(feature = "client-wowforever")]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

/// `Member(env, "C_Name.Member")` reads without metatables.
const MEMBER: &str = r#"
    function Member(env, path)
        for name in path:gmatch("[^.]+") do
            env = type(env) == "table" and rawget(env, name) or nil
        end
        return env
    end
"#;

fn env_on(screen: ScreenKind) -> WowLuaEnv {
    let env = WowLuaEnv::new_for_screen(screen).unwrap();
    env.set_screen_mode(screen);
    env.exec(MEMBER).unwrap();
    env
}

#[test]
fn a_member_of_both_environments_is_two_functions() {
    env_on(ScreenKind::Game)
        .exec(
            r#"
            -- Of Retail, only of Forever, and a global of Forever.
            for _, path in ipairs({"C_Ping.GetDefaultPingOptions", "C_ActionBar.ShouldShowKeyring",
                    "C_SkillInfo.GetNumSkillLines", "UnitRace", "UnitClass", "SetPortraitTexture"}) do
                local ordinary, secure = Member(_G, path), Member(__secureenv, path)
                assert(type(ordinary) == "function" and type(secure) == "function", path)
                assert(not rawequal(ordinary, secure), path .. " is one function")
            end
            assert(not rawequal(C_Ping, __secureenv.C_Ping))
            "#,
        )
        .unwrap();
}

#[test]
fn an_ordinary_name_without_a_registration_is_not_secure() {
    env_on(ScreenKind::Game)
        .exec(
            r#"
            ADDON_GLOBAL = 1
            for _, name in ipairs({"getglobal", "A_Admin", "ADDON_GLOBAL", "newproxy"}) do
                assert(rawget(_G, name) ~= nil and rawget(__secureenv, name) == nil, name)
            end
            assert(rawget(_G, "C_UnitAurasPrivate") == nil and __secureenv.C_UnitAurasPrivate)
            "#,
        )
        .unwrap();
}

/// The strings of the client table and the older numbers are in both environments.
#[test]
fn secure_code_has_the_strings_and_numbers_of_the_client() {
    env_on(ScreenKind::Game)
        .exec(
            r#"
            for _, name in ipairs({"RAID_TARGET_1", "LE_TOKEN_RESULT_SUCCESS", "LE_LFG_CATEGORY_LFD"}) do
                local value = rawget(_G, name)
                assert(value ~= nil and rawget(__secureenv, name) == value, name)
            end
            "#,
        )
        .unwrap();
}

/// Retail names that Forever does not have are in no environment.
#[test]
fn a_member_that_only_retail_has_is_absent() {
    env_on(ScreenKind::Game)
        .exec(
            r#"
            for _, path in ipairs({"C_TransmogOutfitInfo.GetWeaponOptionsForSlot",
                    "C_TransmogOutfitInfo.SetViewedWeaponOptionForSlot", "BNSetBlocked"}) do
                assert(Member(_G, path) == nil and Member(__secureenv, path) == nil, path)
            end
            "#,
        )
        .unwrap();
}

/// In the secure environment, a member of the login screens is absent in the game, and the other
/// way. `_G` keeps the game functions on the login screens, as on Retail.
#[test]
fn a_secure_member_is_there_on_its_screen_only() {
    let probe = r#"
        return Member(__secureenv, "C_CharacterCreation.SetCharacterTemplateSetID") ~= nil,
            Member(__secureenv, "UnitXP") ~= nil
    "#;
    let on = |screen| env_on(screen).eval::<(bool, bool)>(probe).unwrap();
    assert_eq!(on(ScreenKind::Game), (false, true));
    assert_eq!(on(ScreenKind::CharacterCreate), (true, false));
}
