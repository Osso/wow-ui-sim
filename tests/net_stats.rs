//! `GetNetStats` + `A_Admin.SetNetStats` round-trip coverage.

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn network_globals_are_classified_by_backing_model() {
    let globals_mod = concat!(
        include_str!("../crates/sim-base/src/lua_api/globals/mod.rs"),
        include_str!("../crates/sim-system/src/lua_api/globals/mod.rs"),
        include_str!("../crates/sim-combat/src/lua_api/globals/mod.rs"),
        include_str!("../crates/sim-loading/src/lua_api/globals/mod.rs"),
        include_str!("../crates/sim-items/src/lua_api/globals/mod.rs"),
        include_str!("../crates/sim-social/src/lua_api/globals/mod.rs"),
        include_str!("../crates/sim-frames/src/lua_api/globals/mod.rs"),
        include_str!("../crates/sim-quests/src/lua_api/globals/mod.rs"),
        include_str!("../crates/sim-housing/src/lua_api/globals/mod.rs"),
        include_str!("../src/lua_api/globals/mod.rs")
    );
    let real_mod = concat!(
        include_str!("../crates/sim-base/src/lua_api/globals/real/mod.rs"),
        include_str!("../crates/sim-system/src/lua_api/globals/real/mod.rs"),
        include_str!("../crates/sim-combat/src/lua_api/globals/real/mod.rs"),
        include_str!("../crates/sim-loading/src/lua_api/globals/real/mod.rs"),
        include_str!("../crates/sim-items/src/lua_api/globals/real/mod.rs"),
        include_str!("../crates/sim-social/src/lua_api/globals/real/mod.rs"),
        include_str!("../crates/sim-frames/src/lua_api/globals/real/mod.rs"),
        include_str!("../crates/sim-quests/src/lua_api/globals/real/mod.rs"),
        include_str!("../crates/sim-housing/src/lua_api/globals/real/mod.rs"),
        include_str!("../src/lua_api/globals/real/mod.rs")
    );
    let registrar = concat!(
        include_str!("../crates/sim-system/src/lua_api/globals/register.rs"),
        include_str!("../src/lua_api/globals/register.rs")
    );

    assert!(
        !globals_mod.contains("pub mod net_stats;"),
        "state-backed network stats should not live in the globals base module"
    );
    assert!(
        real_mod.contains("pub mod net_stats;"),
        "state-backed GetNetStats should be classified under globals::real"
    );
    assert!(
        registrar.contains("real::net_stats::register_all"),
        "global registrar should wire GetNetStats through globals::real"
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn selected_performance_bar_aggregates_supplied_movie_downloads() {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_PerformanceBar"]);
    env.exec(
        r#"
        local active, bytes, total = MainMenu_GetMovieDownloadProgress(1)
        assert(not active and bytes == 0 and total == 0)
        A_Admin.SetMovieDownloadProgress(1, true, 20, 100)
        A_Admin.SetMovieDownloadProgress(2, false, 40, 40)
        active, bytes, total = MainMenu_GetMovieDownloadProgress(1)
        assert(active and bytes == 60 and total == 140)
        assert(not pcall(A_Admin.SetMovieDownloadProgress, 1, true, 101, 100))
        A_Admin.SetMovieDownloadProgress(1, false, 100, 100)
        active, bytes, total = MainMenu_GetMovieDownloadProgress(1)
        assert(not active and bytes == 140 and total == 140)
    "#,
    )
    .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn assert_streaming_microbutton_atlas(env: &WowLuaEnv, file: u32, background: u32, atlas: &str) {
    {
        let mut sim = env.state().borrow_mut();
        sim.performance_inputs.file_streaming_status = file;
        sim.performance_inputs.background_loading_status = background;
    }
    let actual: String = env
        .eval(
            r#"
        MainMenuMicroButton.updateInterval = 0
        MainMenuMicroButton:OnUpdate(0)
        return MainMenuMicroButton:GetNormalTexture():GetAtlas()
    "#,
        )
        .expect("selected main-menu button must project streaming status");
    assert_eq!(actual, atlas);
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn selected_main_menu_button_projects_file_and_background_streaming() {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_MicroMenu"]);
    assert_streaming_microbutton_atlas(&env, 0, 0, "UI-HUD-MicroMenu-GameMenu-Up");
    assert_streaming_microbutton_atlas(&env, 2, 0, "UI-HUD-MicroMenu-StreamDLYellow-Up");
    assert_streaming_microbutton_atlas(&env, 0, 1, "UI-HUD-MicroMenu-StreamDLGreen-Up");
    assert_streaming_microbutton_atlas(&env, 3, 1, "UI-HUD-MicroMenu-StreamDLRed-Up");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn performance_observations_distinguish_frame_scope_and_download_state() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.SetFrameCPUUsage(UIParent, false, 3.5, 2)
        A_Admin.SetFrameCPUUsage(UIParent, true, 12, 7)
        local t, n = GetFrameCPUUsage(UIParent)
        assert(t == 3.5 and n == 2)
        t, n = GetFrameCPUUsage(UIParent, true)
        assert(t == 12 and n == 7)
        A_Admin.SetDownloadedPercentage(0.35)
        assert(GetDownloadedPercentage() == 0.35)
        A_Admin.SetDownloadedPercentage(0.8)
        assert(GetDownloadedPercentage() == 0.8)
        assert(not pcall(A_Admin.SetDownloadedPercentage, 1.2))
        A_Admin.SetPerformanceProtocolTypes(1, 2)
        local home, world = GetProtocolTypes()
        assert(home == 1 and world == 2)
        A_Admin.SetPerformanceProtocolTypes(2, 1)
        home, world = GetProtocolTypes()
        assert(home == 2 and world == 1)
    "#,
    )
    .unwrap();
}

#[test]
fn get_net_stats_defaults_to_zero() {
    let env = WowLuaEnv::new().expect("env");
    let (bw_in, bw_out, lat_home, lat_world): (f64, f64, f64, f64) = env
        .eval("return GetNetStats()")
        .expect("GetNetStats should return four numbers");
    assert_eq!(bw_in, 0.0);
    assert_eq!(bw_out, 0.0);
    assert_eq!(lat_home, 0.0);
    assert_eq!(lat_world, 0.0);
}

#[test]
fn admin_set_net_stats_flows_through_to_get_net_stats() {
    let env = WowLuaEnv::new().expect("env");
    env.exec("A_Admin.SetNetStats(128, 64, 47, 89)")
        .expect("A_Admin.SetNetStats should succeed");
    let (bw_in, bw_out, lat_home, lat_world): (f64, f64, f64, f64) = env
        .eval("return GetNetStats()")
        .expect("GetNetStats should read admin-set values");
    assert_eq!(bw_in, 128.0);
    assert_eq!(bw_out, 64.0);
    assert_eq!(lat_home, 47.0);
    assert_eq!(lat_world, 89.0);
}

#[test]
fn admin_set_net_stats_accepts_missing_trailing_args() {
    let env = WowLuaEnv::new().expect("env");
    env.exec("A_Admin.SetNetStats(10, 20)")
        .expect("partial SetNetStats should succeed");
    let (bw_in, bw_out, lat_home, lat_world): (f64, f64, f64, f64) =
        env.eval("return GetNetStats()").expect("GetNetStats");
    assert_eq!(bw_in, 10.0);
    assert_eq!(bw_out, 20.0);
    assert_eq!(lat_home, 0.0, "missing latencyHome should default to 0");
    assert_eq!(lat_world, 0.0, "missing latencyWorld should default to 0");
}

#[test]
fn admin_set_net_stats_overwrites_previous_values() {
    let env = WowLuaEnv::new().expect("env");
    env.exec("A_Admin.SetNetStats(100, 200, 300, 400)").unwrap();
    env.exec("A_Admin.SetNetStats(1, 2, 3, 4)").unwrap();
    let (bw_in, bw_out, lat_home, lat_world): (f64, f64, f64, f64) =
        env.eval("return GetNetStats()").expect("GetNetStats");
    assert_eq!((bw_in, bw_out, lat_home, lat_world), (1.0, 2.0, 3.0, 4.0));
}

// No stock file of 3.3.5 uses the function; a later client added it.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn get_downloaded_percentage_defaults_to_fully_downloaded() {
    let env = WowLuaEnv::new().expect("env");
    let percent: f64 = env
        .eval("return GetDownloadedPercentage()")
        .expect("GetDownloadedPercentage should be callable");
    assert_eq!(percent, 1.0);
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn get_movie_download_progress_defaults_to_no_active_download() {
    let env = WowLuaEnv::new().expect("env");
    let (in_progress, downloaded, total): (bool, f64, f64) = env
        .eval("return GetMovieDownloadProgress(1)")
        .expect("GetMovieDownloadProgress should be callable");
    assert!(!in_progress);
    assert_eq!(downloaded, 0.0);
    assert_eq!(total, 0.0);
}
