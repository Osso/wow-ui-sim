//! The Classic chat button frame gets its layout from the OnShow that ChatFrame1 sends
//! when `hidden="false"` overrides the hidden FloatingChatFrameTemplate.
#![cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use crate::common;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::startup::fire_startup_events_for_screen;

#[test]
fn chat_frame_button_frame_lays_out_its_six_buttons() {
    let env = WowLuaEnv::new().unwrap();
    common::load_game_startup_inventory(&env);
    env.apply_post_load_workarounds();
    fire_startup_events_for_screen(&env, ScreenKind::Game);
    env.fire_on_update(0.016).unwrap();
    env.exec(
        r#"
        local frame = ChatFrame1ButtonFrame
        assert(frame == ChatFrame1.buttonFrame)
        local buttons = {
            FriendsMicroButton, ChatFrameChannelButton, ChatFrameMenuButton,
            frame.upButton, frame.downButton, frame.bottomButton,
        }
        assert(#buttons == 6, "six buttons")
        for index, button in ipairs(buttons) do
            assert(button:GetParent() == frame, "parent of button " .. index)
            assert(button:GetNumPoints() == 1, "anchors of button " .. index .. ": " .. button:GetNumPoints())
        end
        local height = frame:GetHeight()
        assert(height > 5 * 32, "height " .. height)
        frame:Layout()
        assert(frame:GetHeight() == height, "a second layout changes the height to " .. frame:GetHeight())
        "#,
    )
    .unwrap();
}
