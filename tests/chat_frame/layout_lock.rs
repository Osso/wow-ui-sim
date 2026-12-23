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

#[cfg(not(feature = "client-retail"))]
#[test]
fn chat_frame_layout_stays_locked() {
    let env = setup_env();
    chat_frame_layout_stays_locked::run(&env);
}
