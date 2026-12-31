//! `C_LiveEvent` click reports of the Glue screens (docs/specs/active-timerunning-season.md).
#![cfg(modern_retail_api)]

use wow_ui_sim::c_api::c_live_event::LiveEventClick;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

#[test]
fn only_the_glue_screens_report_live_event_clicks() {
    let mut env = WowLuaEnv::new().unwrap();
    env.exec("assert(not C_LiveEvent or not C_LiveEvent.OnLiveEventBannerClicked)")
        .unwrap();
    env.set_screen_mode(ScreenKind::CharacterSelect);
    env.exec(
        r##"
        assert(select("#", C_LiveEvent.OnLiveEventBannerClicked(1)) == 0)
        assert(select("#", C_LiveEvent.OnLiveEventPopupClicked("2")) == 0)
        for _, name in ipairs({ "OnLiveEventBannerClicked", "OnLiveEventPopupClicked" }) do
            local usage = "Usage: C_LiveEvent." .. name .. "(timerunningSeasonID)"
            for _, call in ipairs({
                function() C_LiveEvent[name]() end,
                function() C_LiveEvent[name]({}) end,
            }) do
                local ok, message = pcall(call)
                assert(not ok and message:find(usage, 1, true), message)
            end
        end
        "##,
    )
    .unwrap();
    assert_eq!(
        env.state().borrow().live_event_clicks,
        [LiveEventClick::Banner(1), LiveEventClick::Popup(2)]
    );
    env.set_screen_mode(ScreenKind::Game);
    env.exec("assert(C_LiveEvent.OnLiveEventPopupClicked == nil)")
        .unwrap();
}
