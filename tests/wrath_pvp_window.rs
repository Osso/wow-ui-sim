//! The stock PvP window of Wrath (`FrameXML/PVPFrame.lua`) shows the stored numbers.
#![cfg(feature = "client-wrath")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn started_game() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Lua environment");
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    env
}

#[test]
fn the_window_shows_kills_and_honor_of_today_yesterday_and_lifetime() {
    let env = started_game();
    env.exec(
        r#"
        A_Admin.SetPVPLifetimeStats(912, 0, 5)
        A_Admin.SetPVPRecentStats(17, 340, 23, 460)
        PVPHonor_Update()
        local function shown(name) return _G[name]:GetText() end
        assert(shown("PVPHonorTodayKills") == "17", shown("PVPHonorTodayKills"))
        assert(shown("PVPHonorTodayHonor") == "340", shown("PVPHonorTodayHonor"))
        assert(shown("PVPHonorYesterdayKills") == "23", shown("PVPHonorYesterdayKills"))
        assert(shown("PVPHonorYesterdayHonor") == "460", shown("PVPHonorYesterdayHonor"))
        assert(shown("PVPHonorLifetimeKills") == "912", shown("PVPHonorLifetimeKills"))
        "#,
    )
    .expect("stored PvP numbers");
}

#[test]
fn the_window_shows_the_points_of_the_currency_list() {
    let env = started_game();
    env.state().borrow_mut().populate_shipped_scenario();
    env.exec(
        r#"
        PVPHonor_Update()
        assert(PVPFrameHonorPoints:GetText() == "1840", PVPFrameHonorPoints:GetText())
        assert(PVPFrameArenaPoints:GetText() == "250", PVPFrameArenaPoints:GetText())
        "#,
    )
    .expect("points of the currency list");
}

#[test]
fn the_minimap_caption_has_the_color_of_the_territory() {
    let env = started_game();
    env.exec(
        r#"
        local function caption(territory)
            A_Admin.SetZonePVP(territory, false, "")
            Minimap_Update()
            local r, g, b = MinimapZoneText:GetTextColor()
            return string.format("%.2f %.2f %.2f", r, g, b)
        end
        assert(caption("friendly") == "0.10 1.00 0.10", caption("friendly"))
        assert(caption("sanctuary") == "0.41 0.80 0.94", caption("sanctuary"))
        assert(caption("contested") == "1.00 0.70 0.00", caption("contested"))
        "#,
    )
    .expect("territory color");
}

#[test]
fn the_window_shows_the_off_season_notice_without_a_season() {
    let env = started_game();
    env.exec(
        r#"
        PVPFrame:Show()
        assert(not PVPFrameOffSeason:IsShown(), "season 8 runs")
        A_Admin.SetCurrentArenaSeason(0)
        PVPFrame_Update()
        assert(PVPFrameOffSeason:IsShown(), "no season")
        "#,
    )
    .expect("off-season notice");
}
