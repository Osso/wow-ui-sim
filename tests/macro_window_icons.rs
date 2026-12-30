//! The icon list of the client in the original macro window (each client but
//! Wrath) and in the Mists equipment set window. See `docs/specs/macro-getters.md`.
#![cfg(not(feature = "client-wrath"))]

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

use wow_ui_sim::lua_api::WowLuaEnv;

/// (spell icons, item icons) of the client tables.
const ICONS: (usize, usize) = if cfg!(feature = "client-retail") {
    (2690, 27560)
} else if cfg!(feature = "client-ptr") {
    (2690, 27604)
} else if cfg!(feature = "client-wowforever") {
    (2688, 25077)
} else if cfg!(feature = "client-mists") {
    (1730, 8873)
} else {
    (1106, 4532)
};

/// `PickIcon(popup, icon)` clicks a visible button of the icon list.
const PICK_ICON: &str = r#"
    function PickIcon(popup, icon)
        local shown = 0
        for button in popup.IconSelector:EnumerateButtons() do
            if button:IsVisible() and button:GetIconTexture() then shown = shown + 1 end
        end
        assert(shown > 10, "visible icons: " .. shown)
        for button in popup.IconSelector:EnumerateButtons() do
            if button:GetIconTexture() == icon then
                button:Click()
                assert(popup.BorderBox.SelectedIconArea.SelectedIconButton:GetIconTexture() == icon)
                return
            end
        end
        error("no button with icon " .. icon)
    end
"#;

fn env() -> WowLuaEnv {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_UIPanels_Game"]);
    {
        let mut sim = env.state().borrow_mut();
        sim.macros.clear();
        sim.lua_errors.clear();
    }
    env.exec(PICK_ICON).expect("icon helper");
    env
}

fn run(env: &WowLuaEnv, lua: &str) {
    env.exec(lua).expect("icon window script");
    env.fire_on_update(0.1).expect("next frame");
}

fn assert_no_lua_errors(env: &WowLuaEnv) {
    let errors = env.state().borrow().lua_errors.clone();
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn the_getters_return_the_tables_of_the_client() {
    let env = WowLuaEnv::new().expect("Lua environment");
    let counts: (f64, f64) = env
        .eval("return #GetMacroIcons(), #GetMacroItemIcons()")
        .expect("icon getters");

    assert_eq!(counts, (ICONS.0 as f64, ICONS.1 as f64));
    if cfg!(classic_client_api) {
        let count: f64 = env.eval("return C_Macro.GetNumIcons()").expect("count");
        assert_eq!(count, ICONS.0 as f64, "the spell icon table only");
    }
}

#[test]
fn the_macro_window_shows_the_icons_and_saves_the_selected_one() {
    let env = env();
    run(
        &env,
        r#"
        ShowMacroFrame()
        MacroNewButton:Click()
        assert(MacroPopupFrame:IsVisible())
        "#,
    );
    // The spell list starts with the icons of the spellbook; the item list does not.
    run(
        &env,
        "MacroPopupFrame:SetIconFilter(IconSelectorPopupFrameIconFilterTypes.Item)",
    );
    run(
        &env,
        r#"
        assert(MacroPopupFrame:GetNumIcons() == #GetMacroItemIcons() + 1)
        PickIcon(MacroPopupFrame, 132374)
        MacroPopupFrame.BorderBox.IconSelectorEditBox:SetText("Made")
        "#,
    );
    // `OnTextChanged` enables the button in the next update.
    env.fire_on_update(0.016).unwrap();
    run(
        &env,
        r#"
        MacroPopupFrame.BorderBox.OkayButton:Click()
        local name, icon = GetMacroInfo(1)
        assert(name == "Made" and icon == 132374, tostring(icon))
        assert(MacroFrame.SelectedMacroButton.Icon:GetTexture() == 132374)

        MacroEditButton:Click()
        assert(MacroPopupFrame:GetIconByIndex(MacroPopupFrame:GetSelectedIndex()) == 132374)
        "#,
    );
    assert_no_lua_errors(&env);
}

#[cfg(feature = "client-mists")]
#[test]
fn the_equipment_set_window_saves_the_selected_icon() {
    let env = env();
    run(
        &env,
        r#"
        ToggleCharacter("PaperDollFrame")
        PaperDollFrame_SetSidebar(PaperDollFrame, 3)
        GearSetButton_OnClick({})
        assert(GearManagerPopupFrame:IsVisible())
        "#,
    );
    // The item list starts with the icons of the equipped items; the spell list does not.
    run(
        &env,
        "GearManagerPopupFrame:SetIconFilter(IconSelectorPopupFrameIconFilterTypes.Spell)",
    );
    run(
        &env,
        r#"
        PickIcon(GearManagerPopupFrame, 132089)
        GearManagerPopupFrame.BorderBox.IconSelectorEditBox:SetText("Tank")
        "#,
    );
    // `OnTextChanged` enables the button in the next update.
    env.fire_on_update(0.016).unwrap();
    run(
        &env,
        r#"
        GearManagerPopupFrame.BorderBox.OkayButton:Click()
        local _, icon = C_EquipmentSet.GetEquipmentSetInfo(C_EquipmentSet.GetEquipmentSetID("Tank"))
        assert(icon == 132089, tostring(icon))
        "#,
    );
    assert_no_lua_errors(&env);
}
