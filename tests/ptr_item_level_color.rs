#![cfg(feature = "client-ptr")]

#[test]
fn ptr_paper_doll_displays_the_selected_quality_color() {
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::settle_headless_startup(&env);
    env.exec("ToggleCharacter('PaperDollFrame'); assert(PaperDollFrame:IsVisible())")
        .unwrap();
    for (superior, epic, expected) in [
        (false, false, "ITEM_STANDARD_COLOR"),
        (true, false, "ITEM_SUPERIOR_COLOR"),
        (true, true, "ITEM_EPIC_COLOR"),
    ] {
        env.state().borrow_mut().item_level_color_condition_23 = Some(superior);
        env.state().borrow_mut().item_level_color_condition_24 = Some(epic);
        env.exec(&format!(r#"
            PaperDollFrame_UpdateStats()
            local r,g,b = CharacterStatsPane.ItemLevelFrame.Value:GetTextColor()
            local c = {expected}
            assert(math.abs(r-c.r)<1e-6 and math.abs(g-c.g)<1e-6 and math.abs(b-c.b)<1e-6, '{expected}')
        "#)).unwrap();
    }
}
