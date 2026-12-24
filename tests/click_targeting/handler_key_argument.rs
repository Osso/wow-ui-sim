//! An original world frame's inline `OnKeyDown` reads `key`
//! (Blizzard_FrameXML/DestinyFrame.xml).

use super::click_targeting_full_ui::env_with_full_ui;

#[test]
fn original_destiny_frame_hides_on_the_game_menu_key() {
    test_timeout! {
        let env = env_with_full_ui();
        env.exec(
            r#"
            DestinyFrame:Show()
            local onKeyDown = DestinyFrame:GetScript("OnKeyDown")
            onKeyDown(DestinyFrame, "W")
            assert(DestinyFrame:IsShown(), "a movement key must not close the frame")
            onKeyDown(DestinyFrame, "ESCAPE")
            assert(not DestinyFrame:IsShown(), "the game menu key must close the frame")
        "#,
        )
        .expect("DestinyFrame OnKeyDown");
    }
}
