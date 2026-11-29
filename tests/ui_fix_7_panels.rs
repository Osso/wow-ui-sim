#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::c_api::c_pvp::catalog::HonorRewardInfo;
use wow_ui_sim::lua_api::WowLuaEnv;

fn game() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_size(1600.0, 1200.0);
    env.state().borrow_mut().addon_base_paths = vec![crate::common::blizzard_ui_dir()];
    crate::common::supply_empty_forever_spellbook_outfits(&env);
    crate::common::load_game_startup_inventory(&env);
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env.state().borrow_mut().lua_errors.clear();
    env
}

fn assert_clean(env: &WowLuaEnv) {
    let sim = env.state().borrow();
    assert!(sim.lua_errors.is_empty(), "{:?}", sim.lua_errors);
}

const HONOR_PANEL: &str = r#"
    PVEFrame_ShowFrame('PVPUIFrame')
    assert(PVPUIFrame:IsVisible())
    local panel = PVPQueueFrame.HonorInset.CasualPanel.HonorLevelDisplay
    assert(panel:IsVisible())
    assert(panel.NextRewardLevel.LevelLabel:GetText() == '20')
    A_Admin.SetHonorLevel(20)
    panel:Update()
    assert(panel.NextRewardLevel.LevelLabel:GetText() == '40')
"#;

#[test]
fn honor_panel_displays_successive_catalog_milestones() {
    let env = game();
    env.exec("A_Admin.SetHonorLevel(10)").unwrap();
    for level in [20, 40] {
        env.state().borrow_mut().pvp_catalog.honor_rewards.insert(
            level,
            HonorRewardInfo {
                honor_level_name: format!("Honor {level}"),
                badge_file_data_id: 134400,
                achievement_rewarded_id: 6,
            },
        );
    }
    env.exec(HONOR_PANEL).unwrap();
    assert_clean(&env);
}
