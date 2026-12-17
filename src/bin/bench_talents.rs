//! Benchmark binary: load UI then repeatedly open/close the class talent panel.

use wow_ui_sim::loader::load_blizzard_startup_addons_for_screen;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::paths::default_blizzard_ui_addons_path;
use wow_ui_sim::screen::ScreenKind;

fn main() {
    let env = load_ui_env();
    fire_startup(&env);
    benchmark_talents(&env);
}

fn load_ui_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.set_screen_size(1024.0, 768.0);
    let ui = default_blizzard_ui_addons_path().expect("missing Blizzard UI addon tree");
    env.state().borrow_mut().addon_base_paths = vec![ui.clone()];
    for (name, result) in load_blizzard_startup_addons_for_screen(&env, &ui, ScreenKind::Game) {
        if let Err(error) = result {
            eprintln!("[load {name}] FAILED: {error}");
        }
    }
    env.apply_post_load_workarounds();
    env
}

fn fire_startup(env: &WowLuaEnv) {
    wow_ui_sim::startup::fire_startup_events(env);
    env.apply_post_event_workarounds();
    wow_ui_sim::startup::process_pending_timers(env);
    wow_ui_sim::startup::fire_one_on_update_tick(env);
}

fn benchmark_talents(env: &WowLuaEnv) {
    eprintln!("=== Opening talent panel (first open) ===");
    let start = std::time::Instant::now();
    env.exec("PlayerSpellsUtil.ToggleClassTalentFrame()")
        .expect("Failed to open talent panel");
    eprintln!("First open: {:.2?}", start.elapsed());

    for i in 2..=10 {
        env.exec("PlayerSpellsUtil.ToggleClassTalentFrame()").ok();
        let start = std::time::Instant::now();
        env.exec("PlayerSpellsUtil.ToggleClassTalentFrame()").ok();
        if i == 2 {
            eprintln!("Subsequent open: {:.2?}", start.elapsed());
        }
    }
    eprintln!("Done (10 opens total)");
}
