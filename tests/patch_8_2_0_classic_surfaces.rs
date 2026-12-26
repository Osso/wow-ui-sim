//! Mists has the voice volume getter of 8.2.0 and, as Retail, no longer the retired widget
//! getter.
#![cfg(feature = "client-mists")]

#[test]
fn patch_8_2_0_mists_widget_and_volume_preserved() {
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    env.state().borrow_mut().voice_chat.master_volume_scale = 0.41;
    env.exec(r#"
        assert(C_UIWidgetManager.GetTextureWithStateVisualizationInfo == nil)
        assert(C_VoiceChat.GetMasterVolumeScale() == 0.41)
    "#).unwrap();
}
