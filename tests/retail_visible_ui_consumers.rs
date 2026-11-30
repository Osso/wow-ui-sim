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
