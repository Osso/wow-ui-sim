//! Consumers of the loading screen events (docs/specs/loading-screen-events.md).

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::startup::fire_startup_events_headless;

/// BetterBags reads the bags at the end of the loading screen, not at its own loading.
#[test]
fn an_addon_reads_the_bags_when_the_loading_screen_ends() {
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    env.exec(
        r#"
        Reads = {}
        local read = C_Container and C_Container.GetContainerItemID or GetContainerItemID
        local entered = false
        local frame = CreateFrame('Frame')
        frame:RegisterEvent('PLAYER_ENTERING_WORLD')
        frame:RegisterEvent('LOADING_SCREEN_DISABLED')
        frame:SetScript('OnEvent', function(_, event)
            if event == 'PLAYER_ENTERING_WORLD' then
                entered = true
            else
                assert(entered, 'the world comes first')
                Reads[#Reads + 1] = read(0, 1) or 'empty'
            end
        end)
        "#,
    )
    .expect("install the addon");
    fire_startup_events_headless(&env);
    env.exec(
        r#"
        local read = C_Container and C_Container.GetContainerItemID or GetContainerItemID
        assert(#Reads == 1, 'one login, one read: ' .. #Reads)
        assert(type(Reads[1]) == 'number', 'the first slot holds an item')
        assert(Reads[1] == read(0, 1))
        "#,
    )
    .expect("the bags were read");
}

/// `Blizzard_Game` routes both events to the banner manager of `Blizzard_FrameXML`.
#[cfg(modern_retail_api)]
#[test]
fn the_stock_banner_stops_and_resumes_with_the_loading_screen() {
    use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;

    let roots = ["Blizzard_Game", "Blizzard_FrameXML"];
    with_blizzard_addon_startup_shape(&roots, &[], |env, _| {
        env.exec(
            r#"
            Resumed = {}
            local banner = {}
            function banner:StopBanner() error('no loading screen starts at login') end
            function banner:ResumeBanner(data) Resumed[#Resumed + 1] = data end
            TopBannerMgr.currentBanner = { frame = banner, data = 'data' }
            "#,
        )
        .expect("show a banner");
        fire_startup_events_headless(env);
        env.exec("assert(#Resumed == 1 and Resumed[1] == 'data', #Resumed)")
            .expect("the banner resumes once");
    });
}

/// The stock level-up display starts its waiting toast again.
#[cfg(feature = "client-mists")]
#[test]
fn the_stock_level_up_display_restarts_with_the_loading_screen() {
    use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;

    with_blizzard_addon_startup_shape(&["Blizzard_LevelUpDisplay"], &[], |env, _| {
        env.exec(
            r#"
            Started = 0
            LevelUpDisplay_Start = function(self)
                assert(self == LevelUpDisplay)
                Started = Started + 1
            end
            LevelUpDisplay.type = LEVEL_UP_TYPE_CHARACTER
            "#,
        )
        .expect("a toast waits");
        fire_startup_events_headless(env);
        env.exec("assert(LEVEL_UP_TYPE_CHARACTER and Started == 1, Started)")
            .expect("the toast starts once");
    });
}
