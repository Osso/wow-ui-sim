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
        -- The client table has both stones under "Other".
        assert(GetNumTradeSkills() == 3, "one header and two recipes")
        assert(GetTradeSkillInfo(1) == "Other")
        SetTradeSkillItemNameFilter("")
        assert(GetNumTradeSkills() == 27)
    "#,
    )
    .expect("trade skill window");
    let errors = env.state().borrow().lua_errors.clone();
    assert!(errors.is_empty(), "Lua errors: {errors:?}");
}

/// The two checkboxes of the filter menu (`Mists/Blizzard_TradeSkillUI.lua:135-142`)
/// toggle through their getters. At rank 80 six of the twenty recipes are grey.
#[test]
fn filter_menu_hides_grey_recipes_and_recipes_without_materials() {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_FrameXML"]);
    env.state().borrow_mut().lua_errors.clear();
    env.exec(
        r#"
        CastSpellByID(2018)
        local function recipes()
            local shown, grey = 0, 0
            for index = 1, GetNumTradeSkills() do
                local _, kind = GetTradeSkillInfo(index)
                if kind ~= "header" then shown = shown + 1 end
                if kind == "trivial" then grey = grey + 1 end
            end
            return shown, grey
        end
        local function expect(shown, grey)
            local gotShown, gotGrey = recipes()
            assert(gotShown == shown and gotGrey == grey, gotShown .. "/" .. gotGrey)
        end
        expect(20, 6)
        assert(GetOnlyShowSkillUps() == false and GetOnlyShowMakeable() == false)
        TradeSkillOnlyShowSkillUps(not GetOnlyShowSkillUps())
        assert(GetOnlyShowSkillUps() == true)
        expect(14, 0)
        TradeSkillOnlyShowSkillUps(not GetOnlyShowSkillUps())
        expect(20, 6)
        TradeSkillOnlyShowMakeable(not GetOnlyShowMakeable())
        assert(GetOnlyShowMakeable() == true)
        expect(0, 0)
        TradeSkillOnlyShowMakeable(not GetOnlyShowMakeable())
        expect(20, 6)
        assert(IsTradeSkillLinked() == false)
        assert(GetTradeSkillListLink():find("[Blacksmithing]", 1, true))
    "#,
    )
    .expect("trade skill filter menu");
    let errors = env.state().borrow().lua_errors.clone();
    assert!(errors.is_empty(), "Lua errors: {errors:?}");
}
