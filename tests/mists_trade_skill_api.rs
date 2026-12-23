#![cfg(feature = "client-mists")]

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

/// Twenty known recipes of the first Blacksmithing tier under seven item
/// subclass headers, from the Mists client tables.
#[test]
fn trade_skill_window_lists_the_current_tier_under_headers() {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_FrameXML"]);
    env.state().borrow_mut().lua_errors.clear();
    env.exec(
        r#"
        CastSpellByID(2018)
        assert(TradeSkillFrame:IsVisible(), "trade skill window opens")
        local line, rank, maxRank = GetTradeSkillLine()
        assert(line == "Blacksmithing" and rank == 80 and maxRank == 150, line)
        assert(GetNumTradeSkills() == 27, GetNumTradeSkills())
        local name, kind = GetTradeSkillInfo(1)
        assert(name == "Axe" and kind == "header", name)
        assert(GetTradeSkillInfo(2) == "Copper Battle Axe")
        for index = 1, GetNumTradeSkills() do
            assert(not GetTradeSkillInfo(index):find("Ghost Iron"), "Pandaria recipe")
        end
        TradeSkillCollapseAllButton:Click()
        assert(GetNumTradeSkills() == 7, "headers only")
        TradeSkillCollapseAllButton:Click()
        SetTradeSkillItemNameFilter("sharpening")
        assert(GetNumTradeSkills() == 4, "two headers and two recipes")
        SetTradeSkillItemNameFilter("")
        assert(GetNumTradeSkills() == 27)
    "#,
    )
    .expect("trade skill window");
    let errors = env.state().borrow().lua_errors.clone();
    assert!(errors.is_empty(), "Lua errors: {errors:?}");
}
