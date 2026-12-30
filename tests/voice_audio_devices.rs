//! Supplied device catalogs through the pinned Audio.lua InitVoiceSettings, not a UI rewrite.
use wow_ui_sim::c_api::c_voice_chat_devices::VoiceAudioDevice;
use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(not(feature = "client-wrath"))]
use crate::voice_settings_access::original_audio_env_with_roots;

/// Forever InitVoiceSettings calls CustomBindingManager, defined by always-loaded
/// Blizzard_FrameXML (Forever Audio.lua:470-473, Blizzard_FrameXML.toc:30).
#[cfg(not(feature = "client-wrath"))]
fn original_audio_env() -> WowLuaEnv {
    original_audio_env_with_roots(&["Blizzard_FrameXML"])
}

fn device(id: &str, name: &str, active: bool, system_default: bool) -> VoiceAudioDevice {
    VoiceAudioDevice {
        device_id: id.into(),
        display_name: name.into(),
        is_active: active,
        is_system_default: system_default,
        is_comms_default: false,
    }
}

#[cfg(not(feature = "client-wrath"))]
fn initialized_audio_env(
    output: Option<Vec<VoiceAudioDevice>>,
    input: Option<Vec<VoiceAudioDevice>>,
) -> WowLuaEnv {
    let env = original_audio_env();
    {
        let mut state = env.state().borrow_mut();
        state.voice_chat.can_access_settings = Some(true);
        state.voice_chat.output_devices = output;
        state.voice_chat.input_devices = input;
    }
    env.exec(include_str!("voice_audio_devices/observe.lua"))
        .unwrap();
    env.eval::<bool>("return RunOriginalVoiceInitialization()")
        .expect("original InitVoiceSettings must consume the supplied device catalogs");
    env
}

#[cfg(not(feature = "client-wrath"))]
fn observe(env: &WowLuaEnv, kind: &str) -> (String, String, String) {
    env.eval(&format!("return ObserveOriginalDeviceSetting('{kind}')"))
        .unwrap()
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn original_voice_initialization_selects_best_guess_system_default() {
    let env = original_audio_env();
    let defaults = env.state().borrow().voice_chat.clone();
    let system = Some(vec![VoiceAudioDevice::system_default()]);
    assert_eq!(defaults.output_devices, system);
    assert_eq!(defaults.input_devices, system);
    // PTR leaves settings access unsupplied; the original callback needs it.
    env.state().borrow_mut().voice_chat.can_access_settings = Some(true);
    env.exec(include_str!("voice_audio_devices/observe.lua"))
        .unwrap();
    env.eval::<bool>("return RunOriginalVoiceInitialization()")
        .expect("original InitVoiceSettings must complete with the best-guess catalogs");
    for (kind, label) in [
        ("OUTPUT", "VOICE_CHAT_OUTPUT_DEVICE_DEFAULT"),
        ("INPUT", "VOICE_CHAT_INPUT_DEVICE_DEFAULT"),
    ] {
        let label: String = env.eval(&format!("return {label}")).unwrap();
        assert_eq!(label, "System Default");
        let id = "Default System Device".to_string();
        assert_eq!(
            observe(&env, kind),
            (id.clone(), id.clone(), format!("{id}={label}"))
        );
    }
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn original_voice_dropdowns_read_supplied_devices() {
    let output = vec![
        device("headset-1", "Headset", true, false),
        device("speakers-2", "Speakers", false, true),
    ];
    let input = vec![device("mic-1", "Microphone", false, true)];
    let env = initialized_audio_env(Some(output.clone()), Some(input));
    let (default_label, rendered): (String, String) = env
        .eval("return VOICE_CHAT_OUTPUT_DEVICE_DEFAULT, 'speakers-2=' .. VOICE_CHAT_OUTPUT_DEVICE_DEFAULT .. ';headset-1=Headset'")
        .unwrap();
    assert!(!default_label.is_empty());
    assert_eq!(
        observe(&env, "OUTPUT"),
        ("headset-1".into(), "speakers-2".into(), rendered)
    );
    let mic_label: String = env.eval("return VOICE_CHAT_INPUT_DEVICE_DEFAULT").unwrap();
    assert_eq!(
        observe(&env, "INPUT"),
        (String::new(), "mic-1".into(), format!("mic-1={mic_label}"))
    );
    // The consumer sorted its copy in place; the supplied catalog keeps its order.
    assert_eq!(env.state().borrow().voice_chat.output_devices, Some(output));

    env.state().borrow_mut().voice_chat.output_devices =
        Some(vec![device("usb-3", "USB", true, true)]);
    let (active, _, options) = observe(&env, "OUTPUT");
    assert_eq!(active, "usb-3", "setting reads the live catalog");
    assert!(options.starts_with("usb-3="), "{options}");
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn original_voice_dropdowns_mark_unsupplied_catalog_invalid() {
    let env = initialized_audio_env(None, Some(Vec::new()));
    let invalid: String = env.eval("return VOICE_CHAT_INVALID_DEVICE").unwrap();
    assert_eq!(
        observe(&env, "OUTPUT"),
        (String::new(), String::new(), format!("{invalid}={invalid}"))
    );
    assert_eq!(
        observe(&env, "INPUT"),
        (String::new(), String::new(), String::new())
    );
}

#[test]
fn device_queries_match_documented_shape() {
    let env = WowLuaEnv::new().unwrap();
    if cfg!(feature = "client-wrath") {
        assert!(
            env.eval::<bool>(
                "return rawget(C_VoiceChat, 'GetAvailableInputDevices') == nil \
                 and rawget(C_VoiceChat, 'GetAvailableOutputDevices') == nil"
            )
            .unwrap()
        );
        return;
    }
    env.state().borrow_mut().voice_chat.input_devices =
        Some(vec![device("mic-1", "Microphone", true, false)]);
    env.exec(
        r#"
        local function pack(...) return select('#', ...), ... end
        local n, devices = pack(C_VoiceChat.GetAvailableInputDevices())
        assert(n == 1 and #devices == 1)
        local row = devices[1]
        assert(row.deviceID == 'mic-1' and row.displayName == 'Microphone')
        assert(row.isActive == true and row.isSystemDefault == false and row.isCommsDefault == false)
        assert(C_VoiceChat.GetAvailableInputDevices() ~= devices, 'fresh table per call')
        n, devices = pack(C_VoiceChat.GetAvailableOutputDevices())
        assert(n == 1 and #devices == 1 and devices[1].deviceID == 'Default System Device')
        assert(devices[1].isActive == true and devices[1].isSystemDefault == true)
        "#,
    )
    .unwrap();
    env.state().borrow_mut().voice_chat.output_devices = None;
    let (arity, is_nil): (i32, bool) = env
        .eval("local function pack(...) return select('#', ...), (...) == nil end; return pack(C_VoiceChat.GetAvailableOutputDevices())")
        .unwrap();
    assert_eq!((arity, is_nil), (1, true));
}

#[cfg(not(feature = "client-wrath"))]
const VOICE_SETTINGS_ROUND_TRIP: &str = r#"
    local function switch(variable, first, second)
        local setting = assert(Settings.GetSetting('PROXY_VOICE_' .. variable))
        setting:SetValue(first, true)
        assert(setting:GetValue() == first, variable)
        setting:SetValue(second, true)
        assert(setting:GetValue() == second, variable)
    end
    switch('INPUT_VOLUME', 25, 75)
    switch('SENSITIVITY', 22, 81)
    switch('CHAT_MODE', Enum.CommunicationMode.OpenMic, Enum.CommunicationMode.PushToTalk)
    switch('INPUT_DEVICE', 'mic-2', 'mic-1')
    switch('OUTPUT_DEVICE', 'speaker-2', 'speaker-1')
"#;

#[cfg(not(feature = "client-wrath"))]
#[test]
fn original_voice_settings_round_trip() {
    let input = vec![
        device("mic-1", "Desktop", true, true),
        device("mic-2", "USB", false, false),
    ];
    let output = vec![
        device("speaker-1", "Headphones", true, true),
        device("speaker-2", "Speakers", false, false),
    ];
    let env = initialized_audio_env(Some(output), Some(input));
    env.exec(VOICE_SETTINGS_ROUND_TRIP).unwrap();
}

/// Retail has no ducking slider.
#[cfg(any(feature = "client-wowforever", classic_client_api))]
#[test]
fn original_voice_ducking_slider() {
    let env = initialized_audio_env(None, None);
    env.exec(
        r#"
        local setting = assert(Settings.GetSetting('PROXY_VOICE_DUCKING'))
        setting:SetValue(.25, true)
        assert(math.abs(C_VoiceChat.GetMasterVolumeScale() - .75) < .0001)
        setting:SetValue(.60, true)
        assert(math.abs(C_VoiceChat.GetMasterVolumeScale() - .40) < .0001)
        assert(math.abs(setting:GetValue() - .60) < .0001)
    "#,
    )
    .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn ready_voice_settings_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec("A_Admin.SetManualClock(0); A_Admin.SetVoiceSettingsAccess(true)")
        .unwrap();
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env.exec("A_Admin.AdvanceTime(5)").unwrap();
    env
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_original_voice_output_slider() {
    let env = ready_voice_settings_env();
    env.exec(
        r#"
        local setting = assert(Settings.GetSetting('PROXY_VOICE_OUTPUT_VOLUME'))
        setting:SetValue(27, true)
        assert(setting:GetValue() == 27)
        setting:SetValue(83, true)
        assert(setting:GetValue() == 83)
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_original_push_to_talk_binding_manager() {
    let env = ready_voice_settings_env();
    env.exec(
        r#"
        local manager = assert(CustomBindingManager)
        local kind = Enum.CustomBindingType.VoicePushToTalk
        manager:MutateValue(kind, {'F8'})
        assert(manager:GetBindingText(kind) == GetBindingText('F8'))
        manager:MutateValue(kind, {'CTRL', 'F9'})
        assert(manager:GetBindingText(kind) == GetBindingText('CTRL-F9'))
        manager:MutateValue(kind, {})
        assert(manager:GetBindingText(kind) == nil)
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
const VOICE_CHANNELS: &str = r#"
    A_Admin.SetVoiceChannel(31, Enum.ChatChannelType.PrivateParty, 'Party fixture')
    A_Admin.SetVoiceChannel(72, Enum.ChatChannelType.PublicParty, 'Instance fixture')
    A_Admin.SetVoiceChatEnabled(true)
    A_Admin.SetVoiceProviderPreferences(Enum.VoiceProviderID.Legacy)
    A_Admin.SetVoiceChatLoggedIn(true)
    local slash = assert(SlashCmdList[SLASH_COMMAND.VOICECHAT])
    slash(PARTY)
    assert(C_VoiceChat.GetActiveChannelID() == 31)
    slash(INSTANCE)
    assert(C_VoiceChat.GetActiveChannelID() == 72)
"#;

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_original_voice_slash_channel_selection_and_leave() {
    let env = ready_voice_settings_env();
    env.exec(VOICE_CHANNELS).unwrap();
    env.exec(
        r#"
        local slash = assert(SlashCmdList[SLASH_COMMAND.VOICECHAT])
        slash(VOICE_LEAVE_COMMAND)
        assert(C_VoiceChat.GetActiveChannelID() == nil)
        slash(PARTY)
        assert(C_VoiceChat.GetActiveChannelID() == 31)
        slash(VOICE_LEAVE_COMMAND)
        assert(C_VoiceChat.GetActiveChannelID() == nil)
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_original_voice_login_queues_channel_request() {
    let env = ready_voice_settings_env();
    env.exec(
        r#"
        A_Admin.SetVoiceChannel(31, Enum.ChatChannelType.PrivateParty, 'Party fixture')
        A_Admin.SetVoiceChannel(72, Enum.ChatChannelType.PublicParty, 'Instance fixture')
        local slash = assert(SlashCmdList[SLASH_COMMAND.VOICECHAT])
        A_Admin.SetVoiceChatEnabled(false)
        A_Admin.SetVoiceChatLoggedIn(false)
        slash(PARTY)
        assert(ChannelFrame.queuedVoiceChannelCommands == nil)
        A_Admin.SetVoiceChatEnabled(true)
        slash(PARTY)
        assert(#ChannelFrame.queuedVoiceChannelCommands == 1)
        A_Admin.SetVoiceChatLoggedIn(true)
        A_Admin.FireEvent('VOICE_CHAT_LOGIN', Enum.VoiceChatStatusCode.Success)
        assert(C_VoiceChat.GetActiveChannelID() == 31)
        assert(ChannelFrame.queuedVoiceChannelCommands == nil)
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_original_voice_discovery_consumes_host_flag() {
    let env = ready_voice_settings_env();
    env.exec(
        r#"
        A_Admin.SetVoiceDiscoveryPending(false)
        assert(not C_VoiceChat.ShouldDiscoverChannels())
        ChannelFrame:CheckDiscoverChannels()
        assert(not C_VoiceChat.ShouldDiscoverChannels())
        A_Admin.SetVoiceDiscoveryPending(true)
        assert(C_VoiceChat.ShouldDiscoverChannels())
        ChannelFrame:CheckDiscoverChannels()
        assert(not C_VoiceChat.ShouldDiscoverChannels())
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_original_microphone_test_restores_two_channels() {
    let env = ready_voice_settings_env();
    env.exec(VOICE_CHANNELS).unwrap();
    for (command, expected) in [("INSTANCE", 72), ("PARTY", 31)] {
        begin_mic_test(&env, command);
        assert_eq!(
            env.state()
                .borrow()
                .voice_chat
                .forever_session
                .capture_listens_to_local_user,
            Some(true)
        );
        end_mic_test(&env, expected);
        assert_eq!(
            env.state()
                .borrow()
                .voice_chat
                .forever_session
                .capture_listens_to_local_user,
            None
        );
    }
}

#[cfg(feature = "client-wowforever")]
fn begin_mic_test(env: &WowLuaEnv, command: &str) {
    env.exec(&format!(r#"
        SlashCmdList[SLASH_COMMAND.VOICECHAT]({command})
        Settings.OpenToCategory(Settings.AUDIO_CATEGORY_ID)
        local list = SettingsPanel:GetSettingsList()
        list:ScrollToElementByName(VOICE_CHAT_TEST_MIC_DEVICE)
        local row = assert(list.ScrollBox:FindFrameByPredicate(function(frame) return frame.ToggleTest and frame.VUMeter end))
        row.ToggleTest:Click()
        assert(C_VoiceChat.GetActiveChannelID() == nil)
        assert(row.data.isTesting)
    "#)).unwrap();
}

#[cfg(feature = "client-wowforever")]
fn end_mic_test(env: &WowLuaEnv, expected: i32) {
    env.exec(&format!(r#"
        local row = assert(SettingsPanel:GetSettingsList().ScrollBox:FindFrameByPredicate(function(frame) return frame.ToggleTest and frame.VUMeter end))
        row.ToggleTest:Click()
        assert(not row.data.isTesting)
        assert(C_VoiceChat.GetActiveChannelID() == {expected})
    "#)).unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_original_voice_restores_preferred_and_party_provider() {
    let env = ready_voice_settings_env();
    env.exec(VOICE_CHANNELS).unwrap();
    env.exec(
        r#"
        local slash = SlashCmdList[SLASH_COMMAND.VOICECHAT]
        local legacy, discord = Enum.VoiceProviderID.Legacy, Enum.VoiceProviderID.Discord
        A_Admin.SetVoiceChannel(93, Enum.ChatChannelType.DiscordParty, 'Discord fixture')
        A_Admin.SetVoiceProviderPreferences(discord)
        slash(PARTY); assert(C_VoiceChat.GetActiveVoiceProviderID() == discord)
        assert(C_VoiceChat.GetActiveChannelID() == 93)
        slash(INSTANCE); assert(C_VoiceChat.GetActiveVoiceProviderID() == legacy)
        assert(C_VoiceChat.GetActiveChannelID() == 72)
        A_Admin.SetVoiceProviderPreferences(discord, legacy)
        slash(PARTY); assert(C_VoiceChat.GetActiveVoiceProviderID() == legacy)
        assert(C_VoiceChat.GetActiveChannelID() == 31)
        A_Admin.SetVoiceProviderPreferences(legacy, discord)
        slash(INSTANCE); slash(PARTY)
        assert(C_VoiceChat.GetActiveVoiceProviderID() == discord)
        assert(C_VoiceChat.GetActiveChannelID() == 93)
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_original_voice_mute_icon_tracks_restrictions() {
    let env = ready_voice_settings_env();
    env.exec(
        r#"
        A_Admin.SetVoiceChatEnabled(true)
        A_Admin.SetVoiceChatLoggedIn(true)
        A_Admin.FireEvent('VOICE_CHAT_LOGIN', Enum.VoiceChatStatusCode.Success)
        local button = assert(ChatFrameToggleVoiceMuteButton)
        assert(button:IsShown())
        local function check(silenced, parentalMuted, atlas)
            A_Admin.SetVoiceMuteRestrictions(silenced, parentalMuted)
            A_Admin.FireEvent('VOICE_CHAT_SILENCED_CHANGED', silenced)
            assert(button.Icon:GetAtlas() == atlas, tostring(button.Icon:GetAtlas()))
        end
        check(false, false, 'chatframe-button-icon-mic-on')
        check(true, false, 'chatframe-button-icon-mic-silenced')
        check(false, true, 'voicechat-icon-mic-silenced')
        check(false, false, 'chatframe-button-icon-mic-on')
    "#,
    )
    .unwrap();
    assert!(env.state().borrow().lua_errors.is_empty());
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_ui32_voice_volume() {
    let env = ready_voice_settings_env();
    env.exec("A_Admin.AdvanceTime(1); Settings.OpenToCategory(Settings.AUDIO_CATEGORY_ID); A_Admin.AdvanceTime(.3)").unwrap();
    env.exec(include_str!("fixtures/ui32_voice_volume.lua"))
        .unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_ui32_voice_mic() {
    let env = ready_voice_settings_env();
    env.exec("A_Admin.AdvanceTime(1); Settings.OpenToCategory(Settings.AUDIO_CATEGORY_ID); A_Admin.AdvanceTime(.3)").unwrap();
    env.exec(include_str!("fixtures/ui32_voice_mic.lua"))
        .unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_original_voice_binding_manager() {
    let env = ready_voice_settings_env();
    env.exec(
        r#"
        local manager = assert(CustomBindingManager)
        local kind = Enum.CustomBindingType.VoicePushToTalk
        manager:MutateValue(kind, {'F8'})
        assert(manager:GetBindingText(kind) == GetBindingText('F8'))
        manager:MutateValue(kind, {'CTRL', 'F9'})
        assert(manager:GetBindingText(kind) == GetBindingText('CTRL-F9'))
        manager:MutateValue(kind, {})
        assert(manager:GetBindingText(kind) == nil)
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-retail")]
const RETAIL_CHANNEL_SETUP: &str = r#"
    assert(C_AddOns.IsAddOnLoaded('Blizzard_Channels'))
    A_Admin.SetVoiceChannel(31, Enum.ChatChannelType.PrivateParty, 'Party fixture')
    A_Admin.SetVoiceChannel(72, Enum.ChatChannelType.PublicParty, 'Instance fixture')
    A_Admin.SetVoiceChatEnabled(true)
"#;

#[cfg(feature = "client-retail")]
#[test]
fn retail_original_voice_slash_channel_selection_and_leave() {
    let env = ready_voice_settings_env();
    env.exec(RETAIL_CHANNEL_SETUP).unwrap();
    env.exec(
        r#"
        A_Admin.SetVoiceChatLoggedIn(true)
        local slash = assert(SlashCmdList[SLASH_COMMAND.VOICECHAT])
        for _, row in ipairs({{PARTY, 31}, {INSTANCE, 72}}) do
            slash(row[1]); assert(C_VoiceChat.GetActiveChannelID() == row[2])
            assert(C_VoiceChat.GetChannel(row[2]).isActive)
            slash(VOICE_LEAVE_COMMAND); assert(C_VoiceChat.GetActiveChannelID() == nil)
            assert(not C_VoiceChat.GetChannel(row[2]).isActive)
        end
    "#,
    )
    .unwrap();
    assert!(env.state().borrow().lua_errors.is_empty());
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_original_voice_login_queues_channel_request() {
    let env = ready_voice_settings_env();
    env.exec(RETAIL_CHANNEL_SETUP).unwrap();
    env.exec(r#"
        A_Admin.SetVoiceChatLoggedIn(false)
        local slash = assert(SlashCmdList[SLASH_COMMAND.VOICECHAT])
        A_Admin.SetVoiceChatEnabled(false)
        slash(PARTY)
        assert(not ChannelFrame.queuedVoiceChannelCommands or #ChannelFrame.queuedVoiceChannelCommands == 0)
        A_Admin.SetVoiceChatEnabled(true)
        slash(PARTY)
        assert(#ChannelFrame.queuedVoiceChannelCommands == 1)
        A_Admin.SetVoiceChatLoggedIn(true)
        A_Admin.FireEvent('VOICE_CHAT_LOGIN', Enum.VoiceChatStatusCode.Success)
        assert(C_VoiceChat.GetActiveChannelID() == 31)
        assert(ChannelFrame.queuedVoiceChannelCommands == nil)
    "#).unwrap();
    assert!(env.state().borrow().lua_errors.is_empty());
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_original_voice_discovery_consumes_host_flag() {
    let env = ready_voice_settings_env();
    env.exec(
        r#"
        for _, pending in ipairs({false, true}) do
            A_Admin.SetVoiceDiscoveryPending(pending)
            assert(C_VoiceChat.ShouldDiscoverChannels() == pending)
            ChannelFrame:CheckDiscoverChannels()
            assert(not C_VoiceChat.ShouldDiscoverChannels())
        end
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_original_voice_mute_icon_tracks_restrictions() {
    let env = ready_voice_settings_env();
    env.exec(
        r#"
        A_Admin.SetVoiceChatEnabled(true)
        C_VoiceChat.SetMuted(false)
        A_Admin.SetVoiceChatLoggedIn(true)
        A_Admin.FireEvent('VOICE_CHAT_LOGIN', Enum.VoiceChatStatusCode.Success)
        local button = assert(ChatFrameToggleVoiceMuteButton)
        assert(button:IsShown())
        local function check(silenced, parentalMuted, atlas)
            A_Admin.SetVoiceMuteRestrictions(silenced, parentalMuted)
            A_Admin.FireEvent('VOICE_CHAT_SILENCED_CHANGED', silenced)
            assert(button.Icon:GetAtlas() == atlas, tostring(button.Icon:GetAtlas()))
        end
        check(false, false, 'chatframe-button-icon-mic-on')
        check(true, false, 'chatframe-button-icon-mic-silenced')
        check(false, true, 'voicechat-icon-mic-silenced')
        check(false, false, 'chatframe-button-icon-mic-on')
    "#,
    )
    .unwrap();
}
