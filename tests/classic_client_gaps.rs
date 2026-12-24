//! Globals that Mists, Era and Anniversary vendor code calls.
#![cfg(classic_client_api)]

use wow_ui_sim::lua_api::WowLuaEnv;

/// `Blizzard_FrameXMLBase/{Vanilla,Mists}/Constants.lua` give the caps.
#[test]
fn player_level_cap_is_the_cap_of_the_client() {
    let cap = if cfg!(feature = "client-mists") {
        90
    } else {
        60
    };
    let env = WowLuaEnv::new().unwrap();
    env.exec(&format!(
        r#"
        assert(GetMaxPlayerLevel() == {cap}, GetMaxPlayerLevel())
        assert(GetMaxLevelForPlayerExpansion() == {cap})
        assert(GetMaxLevelForLatestExpansion() == {cap})
        assert(GetMaxLevelForExpansionLevel(0) == 60)
        assert(GetMaxLevelForExpansionLevel(1) == 70)
        "#
    ))
    .unwrap();
}

fn community_voice_channel() -> wow_ui_sim::c_api::c_voice_chat_channels::VoiceChannel {
    wow_ui_sim::c_api::c_voice_chat_channels::VoiceChannel {
        name: "Raid talk".into(),
        channel_id: 7,
        channel_type: 4,
        club_id: "10".into(),
        stream_id: "20".into(),
        volume: 1.0,
        is_active: false,
        is_muted: false,
        is_transmitting: false,
        is_transcribing: false,
        members: Vec::new(),
    }
}

/// `CommunitiesMemberList.lua:223`, `ChannelButton.lua:88,345` and
/// `FloatingChatFrame.lua:1533` call the three queries.
#[test]
fn voice_channels_are_found_by_community_stream_and_type() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("assert(C_VoiceChat.GetChannelForCommunityStream('10', '20') == nil)")
        .unwrap();
    {
        let mut sim = env.state().borrow_mut();
        sim.voice_channels = vec![community_voice_channel()];
        sim.voice_chat.is_transcribing = true;
    }
    env.exec(
        r#"
        local channel = C_VoiceChat.GetChannelForCommunityStream('10', '20')
        assert(channel.channelID == 7 and channel.name == 'Raid talk')
        assert(C_VoiceChat.GetChannelForCommunityStream('10', '21') == nil)
        assert(C_VoiceChat.GetChannelForChannelType(4).channelID == 7)
        assert(C_VoiceChat.GetChannelForChannelType(1) == nil)
        assert(C_VoiceChat.IsTranscribing() == true)
        "#,
    )
    .unwrap();
}

/// `UnitPopupSharedButtonMixins.lua:3210-3281` and `UnitPopupButtons_Shared.lua:159`.
#[test]
fn unit_menu_reads_and_sets_the_loot_threshold() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape(
        &["Blizzard_UnitPopup"],
        &[],
        |env, _| {
            env.exec(
                r#"
                A_Admin.SetPartySize(1)
                A_Admin.SetPartyMember(1, "Thrynn", 2, 60)
                assert(UnitPopupLootThresholdButtonMixin:GetText() == ITEM_QUALITY2_DESC)
                UnitPopupItemQuality4DescButtonMixin:OnClick()
                assert(UnitPopupItemQuality4DescButtonMixin:IsChecked())
                assert(UnitPopupLootThresholdButtonMixin:GetText() == ITEM_QUALITY4_DESC)

                assert(UnitPopupOptOutLootDisableMixin:IsChecked())
                UnitPopupOptOutLootEnableMixin:OnClick()
                assert(UnitPopupOptOutLootEnableMixin:IsChecked())
                "#,
            )
            .unwrap();
        },
    );
}
