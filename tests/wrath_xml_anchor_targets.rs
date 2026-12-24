//! Anchors of original Wrath XML whose target the file declares later.
#![cfg(feature = "client-wrath")]

use crate::common;
use wow_ui_sim::lua_api::WowLuaEnv;

/// `MacOptionsFrame.xml:338` names `MacOptionsFrameText1`, which `:357` creates.
#[test]
fn wrath_anchor_to_a_later_frame_is_dropped() {
    let env = WowLuaEnv::new().expect("Wrath environment");
    common::load_profile_framexml(&env);
    env.exec(
        r#"
        assert(MacOptionsFrameText1, "the target exists after the load")
        assert(MovieRecordingFrameTextTooltip2:GetNumPoints() == 0)
        "#,
    )
    .expect("the anchor has no target when the frame loads");
}
