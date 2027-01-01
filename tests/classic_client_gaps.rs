//! Globals that Mists, Era and Anniversary vendor code calls.
#![cfg(classic_client_api)]

use wow_ui_sim::c_api::aura_duration::SpellAuraDuration;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{AuraIcon, AuraInfo};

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
        MAX_PLAYER_LEVEL = 0 -- as in Vanilla/ReputationFrame.lua: the cap does not read it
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

fn timed_aura(id: i32, is_helpful: bool, expiration_time: f64) -> AuraInfo {
    AuraInfo {
        name: format!("Duration fixture {id}"),
        spell_id: 98000 + id,
        icon: AuraIcon::FileId(134973),
        duration: if expiration_time == 0.0 { 0.0 } else { 30.0 },
        expiration_time,
        applications: 1,
        source_unit: "player".into(),
        is_helpful,
        is_raid: false,
        is_nameplate_only: false,
        is_stealable: false,
        can_apply_aura: true,
        is_from_player_or_player_pet: true,
        dispel_type: None,
        aura_instance_id: id,
    }
}

/// `UnitAuraDocumentation.lua` of each of these clients declares the four queries;
/// `CooldownViewer.lua:517` calls two of them. None has `GetRefreshCarryOverDuration`.
/// The base and refresh formulas are a user-approved default, not native evidence.
#[test]
fn aura_duration_queries_read_the_stored_aura() {
    let env = WowLuaEnv::new().unwrap();
    {
        let mut sim = env.state().borrow_mut();
        sim.player.buffs = vec![
            timed_aura(301, true, 130.0),
            timed_aura(302, true, 0.0),
            timed_aura(303, false, 115.0),
        ];
        sim.spell_aura_durations.insert(
            98301,
            SpellAuraDuration {
                base_duration_seconds: 20.0,
                max_carryover_seconds: 6.0,
            },
        );
    }
    env.exec(
        r#"
        A_Admin.SetManualClock(100)
        local auras = C_UnitAuras
        local timed = auras.GetAuraDuration("player", 301)
        assert(timed:GetStartTime() == 100 and timed:GetEndTime() == 130)
        assert(auras.GetAuraDuration("player", 303):GetEndTime() == 115, "a harmful aura")
        assert(auras.GetAuraDuration("player", 302):IsZero(), "a permanent aura")
        assert(not pcall(auras.GetAuraDuration, "player", 999), "an unknown aura")
        assert(auras.DoesAuraHaveExpirationTime("player", 301) == true)
        assert(auras.DoesAuraHaveExpirationTime("player", 302) == false)
        assert(auras.GetAuraBaseDuration("player", 301) == 20)
        assert(auras.GetRefreshExtendedDuration("player", 301) == 26)
        assert(auras.GetAuraBaseDuration("player", 303) == nil, "no recast data")
        assert(auras.GetRefreshExtendedDuration("player", 303) == nil, "no recast data")
        assert(rawget(auras, "GetRefreshCarryOverDuration") == nil)
        "#,
    )
    .unwrap();
}
