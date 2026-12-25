use super::*;

prefork_full_ui_case! {
fn chat_frame_layout_stays_locked(env: &WowLuaEnv) {

        // CHAT_FRAME_ANCHOR_OFFSET_Y in EditModePresetLayoutConstants.lua of the client.
        let offset_y = if cfg!(feature = "client-wowforever") { 145 } else { 50 };
        env.exec(&format!("CHAT_OFFSET_Y = {offset_y}")).unwrap();
        let result: String = env
            .eval(if cfg!(feature = "client-wrath") {
                include_str!("wrath_layout_lock.lua")
            } else {
                include_str!("layout_lock.lua")
            })
            .expect("chat frame lock eval failed");

        assert_eq!(
            result, "ok",
            "ChatFrame1 layout should remain fully locked: {result}"
        );

}
}

// Mists, Era and Anniversary start with the Classic preset, which has another chat layout;
// frame_positions checks it. Retail runs the case in the prefork harness.
#[cfg(any(
    feature = "client-ptr",
    feature = "client-wowforever",
    feature = "client-wrath"
))]
#[test]
fn chat_frame_layout_stays_locked() {
    let env = setup_env();
    chat_frame_layout_stays_locked::run(&env);
}

/// The Classic clients have their own chat source, preset place and button column.
#[cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn classic_chat_frame_layout_stays_locked() {
    // Classic/EditModePresetLayouts.lua (Mists :398, Era and Anniversary :404) gives
    // (35,110). Classic/UIParentPanelManagerOverrides.lua:77 adds Clamp(stack - 30, 0, 28).
    // The stack is StanceBar 30 + 10 (:50-55) and on Mists 15 for the secondary status bar
    // (:141), which needs a watched faction. The seeded Era and Anniversary player is at the level cap: no status bar.
    let chat_y = if cfg!(feature = "client-mists") {
        135
    } else {
        120
    };
    // The managed place depends on the bars of the real game start.
    let env = WowLuaEnv::new().expect("create classic Lua environment");
    env.set_screen_size(1024.0, 768.0);
    // A chat style that the host saved must not decide if the edit box shows.
    env.exec("SetCVar('chatStyle', GetCVarDefault('chatStyle'))")
        .expect("use the chat style of a fresh client");
    common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    if cfg!(feature = "client-mists") {
        common::supply_watched_reputation(&env);
    }
    // The button column is laid out on the next frame.
    env.fire_on_update(0.016).unwrap();
    env.exec(&format!("CLASSIC_CHAT_Y = {chat_y}")).unwrap();

    let result: String = env
        .eval(include_str!("classic_layout_lock.lua"))
        .expect("Classic chat frame lock eval failed");

    assert_eq!(
        result, "ok",
        "ChatFrame1 layout should remain fully locked: {result}"
    );
}
