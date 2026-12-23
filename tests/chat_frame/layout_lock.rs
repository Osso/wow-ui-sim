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
