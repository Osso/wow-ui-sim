//! Personal-resource display predicate and its original consumer.

use wow_ui_sim::lua_api::WowLuaEnv;

/// Every client but Wrath documents the predicate.
#[test]
fn predicate_follows_game_rule_and_cvar_where_documented() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    if cfg!(feature = "client-wrath") {
        env.exec("assert(C_GameRules.IsPersonalResourceDisplayEnabled == nil)")
            .expect("Wrath documents no predicate");
        return;
    }
    env.exec(
        r#"
        local enabled = C_GameRules.IsPersonalResourceDisplayEnabled
        SetCVar('nameplateShowSelf', '0')
        assert(enabled() == false, 'CVar off')
        SetCVar('nameplateShowSelf', '1')
        assert(enabled() == true, 'CVar on')
        A_Admin.SetGameRule('PersonalResourceDisplayDisabled', 1)
        assert(enabled() == false, 'rule active')
        A_Admin.SetGameRule('PersonalResourceDisplayDisabled', false)
        assert(enabled() == true, 'rule inactive')
    "#,
    )
    .expect("predicate contract");
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn personal_resource_display_shown_state_uses_game_rule_and_cvar(env: &WowLuaEnv) {
    env.exec(r#"
        assert(C_AddOns.IsAddOnLoaded('Blizzard_PersonalResourceDisplay'))
        local frame = assert(PersonalResourceDisplayFrame)
        local source = debug.getinfo(PersonalResourceDisplayMixin.UpdateShownState, 'S').source
        assert(source:find('Blizzard_PersonalResourceDisplay.lua', 1, true))
        frame.isInEditMode = false
        frame.visibleSetting = Enum.PersonalResourceDisplayVisibleSetting.Always
        SetCVar('nameplateShowSelf', '0')
        A_Admin.SetGameRule('PersonalResourceDisplayDisabled', false)
        frame:UpdateShownState()
        assert(not frame:IsShown())
        SetCVar('nameplateShowSelf', '1')
        frame:UpdateShownState()
        assert(frame:IsShown())
        A_Admin.SetGameRule('PersonalResourceDisplayDisabled', 1)
        frame:UpdateShownState()
        assert(not frame:IsShown())
    "#).unwrap();
}
}
