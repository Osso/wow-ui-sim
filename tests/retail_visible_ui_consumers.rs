//! Behavioral coverage of the original Retail visible panels.
#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn game_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.set_screen_size(1600.0, 1200.0);
    env.state().borrow_mut().addon_base_paths = vec![crate::common::blizzard_ui_dir()];
    env.state().borrow_mut().populate_shipped_scenario();
    crate::common::load_game_startup_inventory(&env);
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::settle_headless_startup(&env);
    env
}

#[test]
fn original_auction_search_delivers_matching_browse_rows() {
    let env = game_env();
    env.exec(r#"
        A_Admin.ClearAuctionBrowseResults()
        A_Admin.AddAuctionBrowseResult(210935, 70, 25000, 400, false)
        A_Admin.AddAuctionBrowseResult(122245, 50, 1500000, 1, true)
        ShowAuctionHouseFrame()
        assert(AuctionHouseFrame:IsVisible())
    "#).unwrap();
    for (name, item, quantity) in [("Aqirite", 210935, 400), ("Polished Helm", 122245, 1)] {
        env.exec(&format!(r#"
            AuctionHouseFrame.SearchBar.SearchBox:SetText('{name}')
            AuctionHouseFrame.SearchBar.SearchButton:Click()
        "#)).unwrap();
        env.process_timers().unwrap();
        env.exec(&format!(r#"
            local rows = AuctionHouseFrame:GetBrowseResultsFrame().browseResults
            assert(#rows == 1, 'visible browse rows: ' .. #rows)
            assert(rows[1].itemKey.itemID == {item} and rows[1].totalQuantity == {quantity})
            local api = C_AuctionHouse.GetBrowseResults()
            assert(#api == 1 and api[1].itemKey.itemID == {item})
        "#)).unwrap();
    }
}

fn open_premade_category(env: &WowLuaEnv, category: i32) {
    env.exec(&format!(r#"
        PVEFrame_ShowFrame('GroupFinderFrame', 'LFGListPVEStub')
        local selection = LFGListFrame.CategorySelection
        LFGListFrame_SetActivePanel(LFGListFrame, selection)
        for _, button in ipairs(selection.CategoryButtons) do
            if button:IsVisible() and button.categoryID == {category} then
                button:Click()
                selection.FindGroupButton:Click()
                break
            end
        end
        local panel = LFGListFrame.SearchPanel
        assert(panel:IsVisible() and panel.categoryID == {category})
    "#)).unwrap();
    env.process_timers().unwrap();
}

#[test]
fn original_premade_search_restricts_results_to_selected_category() {
    let env = game_env();
    let not_recommended: i32 = env.eval("return Enum.LFGListFilter.NotRecommended").unwrap();
    env.state().borrow_mut().lfg_activities.iter_mut()
        .find(|activity| activity.activity_id == 1190).unwrap().filters = not_recommended as u32;
    env.exec("A_Admin.AddPremadeListing('Not recommended', '', 1190, 2, 5)").unwrap();
    for (category, first_id, second_id) in [(2, 1, 2), (3, 3, 4)] {
        open_premade_category(&env, category);
        env.exec(&format!(r#"
            local panel = LFGListFrame.SearchPanel
            assert(panel.totalResults == 2 and #panel.results == 2, panel.totalResults)
            local seen = {{}}
            for _, id in ipairs(panel.results) do
                local row = C_LFGList.GetSearchResultInfo(id)
                local activity = C_LFGList.GetActivityInfoTable(row.activityIDs[1])
                assert(activity.categoryID == {category})
                seen[id] = true
            end
            assert(seen[{first_id}] and seen[{second_id}])
        "#)).unwrap();
    }
}
