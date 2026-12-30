//! The macro window of Mists, Era and Anniversary over the shared macro model,
//! after the full UI. See `docs/specs/macro-getters.md`.
#![cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

use wow_ui_sim::lua_api::WowLuaEnv;

/// The highest known rank of Flash of Light. Mists has no ranks.
const FLASH_OF_LIGHT: u32 = if cfg!(feature = "client-mists") {
    19750
} else {
    19943
};

fn env() -> WowLuaEnv {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_UIPanels_Game"]);
    {
        let mut sim = env.state().borrow_mut();
        sim.macros.clear();
        sim.lua_errors.clear();
    }
    env
}

fn run(env: &WowLuaEnv, lua: &str) {
    env.exec(lua).expect("macro script");
}

fn assert_no_lua_errors(env: &WowLuaEnv) {
    let errors = env.state().borrow().lua_errors.clone();
    assert!(errors.is_empty(), "{errors:?}");
}

/// Makes `Made` on the account tab with the buttons of the macro window.
fn make_macro_in_the_window(env: &WowLuaEnv) {
    run(
        env,
        r#"
        ShowMacroFrame()
        assert(MacroFrame:IsShown() and MacroFrame.MacroSelector.numMacros == 0)
        MacroNewButton:Click()
        MacroPopupFrame.BorderBox.IconSelectorEditBox:SetText("Made")
        MacroPopupFrame:OkayButton_OnClick()
        MacroFrameText:SetText("/cast Flash of Light")
        "#,
    );
    // `OnTextChanged` marks the text as changed in the next update.
    env.fire_on_update(0.016).unwrap();
    run(env, "MacroSaveButton:Click()");
}

#[test]
fn a_macro_made_in_the_window_is_visible_and_runs() {
    let env = env();
    make_macro_in_the_window(&env);

    run(
        &env,
        r#"
        assert(MacroFrame.MacroSelector.numMacros == 1)
        assert(MacroFrameSelectedMacroName:GetText() == "Made")
        local name, icon, body = GetMacroInfo(1)
        assert(name == "Made" and icon == 134400 and body == "/cast Flash of Light")
        HideUIPanel(MacroFrame)
        SetBindingMacro("F9", "Made")
        "#,
    );
    env.send_key_press("F9", None).expect("press the bound key");

    let casting = env
        .state()
        .borrow()
        .casting
        .as_ref()
        .map(|cast| cast.spell_id);
    assert_eq!(casting, Some(FLASH_OF_LIGHT));
    assert_no_lua_errors(&env);
}

/// `UPDATE_MACROS` arrives inside `CreateMacro` and selects the old macro again; the
/// vendor code then selects the new one.
#[test]
fn a_second_new_macro_is_the_selected_one() {
    let env = env();
    make_macro_in_the_window(&env);
    run(
        &env,
        r#"
        MacroNewButton:Click()
        MacroPopupFrame.BorderBox.IconSelectorEditBox:SetText("Second")
        MacroPopupFrame:OkayButton_OnClick()
        assert(MacroFrame:GetSelectedIndex() == 2 and MacroFrame.MacroSelector.numMacros == 2)
        assert(MacroFrameSelectedMacroName:GetText() == "Second")
        assert(MacroFrameText:GetText() == "")
        HideUIPanel(MacroFrame)
        local _, _, first = GetMacroInfo(1)
        local _, _, second = GetMacroInfo(2)
        assert(first == "/cast Flash of Light" and second == "")
        "#,
    );
    assert_no_lua_errors(&env);
}

#[test]
fn a_macro_is_edited_and_deleted_in_the_window() {
    let env = env();
    make_macro_in_the_window(&env);

    run(
        &env,
        r#"
        MacroEditButton:Click()
        assert(MacroPopupFrame.BorderBox.IconSelectorEditBox:GetText() == "Made")
        MacroPopupFrame.BorderBox.IconSelectorEditBox:SetText("Edited")
        MacroPopupFrame:OkayButton_OnClick()
        local name, _, body = GetMacroInfo(1)
        assert(name == "Edited" and body == "/cast Flash of Light")
        assert(MacroFrameSelectedMacroName:GetText() == "Edited")

        MacroDeleteButton:Click()
        StaticPopup1Button1:Click()
        assert(GetNumMacros() == 0 and GetMacroInfo(1) == nil)
        assert(MacroFrame.MacroSelector.numMacros == 0)
        "#,
    );
    assert_no_lua_errors(&env);
}

#[test]
fn account_and_character_macros_stop_at_the_vendor_limits() {
    let env = env();

    run(
        &env,
        r#"
        assert(MAX_ACCOUNT_MACROS == 120 and MAX_CHARACTER_MACROS == 30)
        for i = 1, MAX_ACCOUNT_MACROS do CreateMacro("a" .. i, 134400) end
        for i = 1, MAX_CHARACTER_MACROS do CreateMacro("c" .. i, 134400, nil, true) end
        local account, character = GetNumMacros()
        assert(account == 120 and character == 30)
        assert(not pcall(CreateMacro, "extra", 134400))
        assert(not pcall(CreateMacro, "extra", 134400, nil, true))

        ShowMacroFrame()
        assert(not MacroNewButton:IsEnabled())
        MacroFrameTab2:Click()
        assert(MacroFrame.MacroSelector.numMacros == 30)
        assert(MacroFrameSelectedMacroName:GetText() == "c1")
        assert(not MacroNewButton:IsEnabled())
        "#,
    );
    assert_no_lua_errors(&env);
}

#[test]
fn icon_count_is_the_spell_icon_table() {
    let env = env();
    {
        let mut sim = env.state().borrow_mut();
        sim.macro_icons.loose_spells = vec![Some("Ability_Loose.".into())];
        sim.macro_icons.loose_items = vec![Some("INV_Loose.".into())];
        sim.macro_icons.spells = vec![135_907, 134_400].into();
        sim.macro_icons.items = vec![134_400, 134_414].into();
    }

    run(
        &env,
        r#"
        assert(C_Macro.GetNumIcons() == 2, tostring(C_Macro.GetNumIcons()))
        local icons = {"first"}
        assert(GetMacroIcons(icons) == icons and select('#', GetMacroItemIcons(icons)) == 1)
        assert(table.concat(icons, ",") == "first,135907,134400,134400,134414")
        local provider = CreateFromMixins(IconDataProviderMixin)
        provider:Init(IconDataProviderExtraType.None, false)
        assert(provider:GetNumIcons() == 7, "the question mark and the four lists")
        provider:Release()
        "#,
    );
    assert_no_lua_errors(&env);
}

#[test]
fn get_macro_spell_reads_the_macro_body() {
    let env = env();

    run(
        &env,
        r##"
        CreateMacro("Cast", 134400, "/say a\n/cast [nocombat] Flash of Light; Holy Light")
        CreateMacro("Shown", 134400, "#showtooltip Flash of Light\n/cast Holy Light")
        CreateMacro("Say", 134400, "/say hello")
        CreateMacro("Unknown", 134400, "/cast Pyroblast")
        assert(GetMacroSpell("Say") == nil)
        assert(GetMacroSpell("Unknown") == nil)
        assert(GetMacroSpell(99) == nil)
        "##,
    );
    run(
        &env,
        &format!(
            r#"
            assert(GetMacroSpell("Cast") == {FLASH_OF_LIGHT}, tostring(GetMacroSpell("Cast")))
            assert(GetMacroSpell("Shown") == {FLASH_OF_LIGHT}, tostring(GetMacroSpell("Shown")))
            "#
        ),
    );
    assert_no_lua_errors(&env);
}
