//! Tests for C_* system API namespaces (c_system_api.rs).
//!
//! Covers: C_XMLUtil, C_Console, C_VoiceChat, C_TTSSettings, C_Reputation,
//! C_Texture, C_CreatureInfo, C_Covenants, C_Soulbinds.

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

// ============================================================================
// C_XMLUtil
// ============================================================================

#[test]
fn test_c_xml_util_get_template_info_unknown() {
    let env = env();
    let is_nil: bool = env
        .eval("return C_XMLUtil.GetTemplateInfo('NonExistentTemplate12345') == nil")
        .unwrap();
    assert!(is_nil);
}

#[test]
fn test_c_xml_util_namespace_exists() {
    let env = env();
    let is_table: bool = env.eval("return type(C_XMLUtil) == 'table'").unwrap();
    assert!(is_table);
}

#[test]
fn test_c_xml_util_get_template_info_is_function() {
    let env = env();
    let is_func: bool = env
        .eval("return type(C_XMLUtil.GetTemplateInfo) == 'function'")
        .unwrap();
    assert!(is_func);
}

// ============================================================================
// C_Console
// ============================================================================

#[test]
fn test_c_console_get_all_commands_returns_table() {
    let env = env();
    let is_table: bool = env
        .eval("return type(ConsoleGetAllCommands()) == 'table'")
        .unwrap();
    assert!(is_table);
}

#[test]
fn test_c_console_get_all_commands_live_cvars() {
    let env = env();
    let valid: bool = env
        .eval(
            r#"
            local before = ConsoleGetAllCommands()
            RegisterCVar('ConsoleRegistryFixture', '27')
            RegisterCVar('consoleregistryfixture', '99')
            local found = {}
            for _, record in ipairs(ConsoleGetAllCommands()) do
                assert(type(record.command) == 'string')
                assert(type(record.help) == 'string')
                assert(type(record.scriptContents) == 'string')
                assert(type(record.scriptParameters) == 'string')
                assert(type(record.category) == 'number')
                if record.commandType == Enum.ConsoleCommandType.Cvar then
                    assert(GetCVar(record.command) ~= nil)
                    found[record.command] = (found[record.command] or 0) + 1
                end
            end
            for _, record in ipairs(before) do
                assert(record.command ~= 'ConsoleRegistryFixture')
            end
            return found.ConsoleRegistryFixture == 1 and found.uiScale == 1
                and GetCVar('ConsoleRegistryFixture') == '27'
            "#,
        )
        .unwrap();
    assert!(valid);
}

#[test]
fn test_c_console_get_all_commands_command_records() {
    let env = env();
    let count: i32 = env
        .eval(
            r#"
            local found = {}
            for _, record in ipairs(ConsoleGetAllCommands()) do
                if record.command == 'fetchBleepProxies' or record.command == 'MemUsageStackTrace' then
                    assert(record.commandType == Enum.ConsoleCommandType.Command)
                    assert(record.category == Enum.ConsoleCategory.None)
                    assert(record.help == '' and record.scriptContents == '' and record.scriptParameters == '')
                    assert(GetCVar(record.command) == nil)
                    assert(C_CVar.GetCVarDefault(record.command) == nil)
                    assert(not found[record.command])
                    found[record.command] = true
                end
            end
            return (found.fetchBleepProxies and 1 or 0) + (found.MemUsageStackTrace and 1 or 0)
            "#,
        )
        .unwrap();
    let supported = wow_ui_sim::client_profile::ACTIVE.uses_retail_model()
        && wow_ui_sim::client_profile::ACTIVE_INTERFACE_VERSION >= 120007;
    assert_eq!(count, if supported { 2 } else { 0 });
}

#[test]
fn test_c_console_get_color_from_type() {
    let env = env();
    let (r, g, b): (f64, f64, f64) = env
        .eval(
            r#"
            local c = ConsoleGetColorFromType(0)
            return c.r, c.g, c.b
            "#,
        )
        .unwrap();
    assert_eq!(r, 1.0);
    assert_eq!(g, 1.0);
    assert_eq!(b, 1.0);
}

#[test]
fn test_console_font_height_globals_round_trip() {
    let env = env();
    let (before, after): (f64, f64) = env
        .eval(
            r#"
            local before = ConsoleGetFontHeight()
            ConsoleSetFontHeight(18)
            return before, ConsoleGetFontHeight()
            "#,
        )
        .unwrap();

    assert_eq!(before, 14.0);
    assert_eq!(after, 18.0);
}

// ============================================================================
// C_VoiceChat
// ============================================================================

// The 3.3.5 client has no text to speech.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_c_voice_chat_speak_text_noop() {
    let env = env();
    env.eval::<()>("C_VoiceChat.SpeakText(0, 'hello', 0, 0, false)")
        .unwrap();
}

/// The arguments that `Blizzard_ChatFrame/Shared/TextToSpeechFrame.lua:178-184` passes.
#[cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn classic_clients_record_speech_requests() {
    let env = env();
    env.exec(
        "C_VoiceChat.SpeakText(1, 'hello', 2, 90, true); C_VoiceChat.SpeakText(1, 'bye', 2, 90)",
    )
    .unwrap();
    let state = env.state().borrow();
    let requests: Vec<_> = state
        .voice_chat_speak_requests
        .iter()
        .map(|request| {
            (
                request.voice_id,
                request.text.as_str(),
                request.rate,
                request.volume,
                request.overlap,
            )
        })
        .collect();
    assert_eq!(
        requests,
        [
            (1.0, "hello", 2.0, 90.0, true),
            (1.0, "bye", 2.0, 90.0, false)
        ]
    );
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_c_voice_chat_stop_speaking_text_records_each_call() {
    let env = env();
    env.exec("C_VoiceChat.StopSpeakingText(); C_VoiceChat.StopSpeakingText()")
        .unwrap();
    assert_eq!(env.state().borrow().voice_chat_speak_stop_count, 2);
}

#[test]
fn test_c_voice_chat_get_tts_voices_empty() {
    let env = env();
    let count: i32 = env
        .eval(
            r#"
            local n = 0
            for _ in pairs(C_VoiceChat.GetTtsVoices()) do n = n + 1 end
            return n
            "#,
        )
        .unwrap();
    assert_eq!(count, 0);
}

// ============================================================================
// C_TTSSettings
// ============================================================================

fn assert_tts_settings_applicability(env: &WowLuaEnv) -> bool {
    use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};

    if ACTIVE == ClientProfile::Wrath {
        assert!(
            env.eval::<bool>("return rawget(_G, 'C_TTSSettings') == nil")
                .unwrap()
        );
        return false;
    }
    true
}

#[test]
fn test_c_tts_settings_publication_matches_profile() {
    use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};

    let env = env();
    if ACTIVE == ClientProfile::Wrath {
        assert!(
            env.eval::<bool>("return rawget(_G, 'C_TTSSettings') == nil")
                .unwrap()
        );
        return;
    }
    env.eval::<()>(
        r#"
        local namespace = rawget(_G, "C_TTSSettings")
        assert(type(namespace) == "table")
        for _, name in ipairs({
            "GetSpeechRate", "SetSpeechRate", "GetSpeechVolume", "SetSpeechVolume",
            "GetVoiceOptionID", "GetVoiceOptionName", "SetVoiceOption", "SetVoiceOptionName",
            "GetSetting", "SetSetting", "GetChatTypeEnabled", "SetChatTypeEnabled",
            "GetChannelEnabled", "SetChannelEnabled", "SetChannelKeyEnabled",
            "SetDefaultSettings", "GetCharacterSettingsSaved", "MarkCharacterSettingsSaved",
        }) do
            assert(type(rawget(namespace, name)) == "function", name)
        end
        "#,
    )
    .unwrap();
}

#[test]
fn test_c_tts_settings_get_speech_rate() {
    let env = env();
    if !assert_tts_settings_applicability(&env) {
        return;
    }
    let rate: i32 = env.eval("return C_TTSSettings.GetSpeechRate()").unwrap();
    assert_eq!(rate, 0);
}

#[test]
fn test_c_tts_settings_set_speech_rate_noop() {
    let env = env();
    if !assert_tts_settings_applicability(&env) {
        return;
    }
    env.eval::<()>("C_TTSSettings.SetSpeechRate(5)").unwrap();
}

#[test]
fn test_c_tts_settings_get_speech_volume() {
    let env = env();
    if !assert_tts_settings_applicability(&env) {
        return;
    }
    let volume: i32 = env.eval("return C_TTSSettings.GetSpeechVolume()").unwrap();
    assert_eq!(volume, 100);
}

#[test]
fn test_c_tts_settings_set_speech_volume_noop() {
    let env = env();
    if !assert_tts_settings_applicability(&env) {
        return;
    }
    env.eval::<()>("C_TTSSettings.SetSpeechVolume(50)").unwrap();
}

#[test]
fn test_c_tts_settings_get_voice_option_id() {
    let env = env();
    if !assert_tts_settings_applicability(&env) {
        return;
    }
    let id: i32 = env
        .eval("return C_TTSSettings.GetVoiceOptionID(1)")
        .unwrap();
    // Blizzard_ChatFrame/Shared/TextToSpeechFrame.lua:11,332 sets Alternate to 1.
    // This is the legacy UI default, not a claim of native default parity.
    assert_eq!(id, 1);
}

#[test]
fn test_c_tts_settings_set_voice_option_noop() {
    let env = env();
    if !assert_tts_settings_applicability(&env) {
        return;
    }
    env.eval::<()>("C_TTSSettings.SetVoiceOption(1, 2)")
        .unwrap();
}

// ============================================================================
// C_Reputation
// ============================================================================

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[test]
fn test_c_reputation_get_faction_data_by_id_nil() {
    let env = env();
    let is_nil: bool = env
        .eval("return C_Reputation.GetFactionDataByID(1) == nil")
        .unwrap();
    assert!(is_nil);
}

#[test]
fn test_c_reputation_is_faction_paragon_false() {
    let env = env();
    let is_paragon: bool = env.eval("return C_Reputation.IsFactionParagon(1)").unwrap();
    assert!(!is_paragon);
}

#[test]
fn test_c_reputation_get_faction_paragon_info_nil() {
    let env = env();
    let is_nil: bool = env
        .eval("return C_Reputation.GetFactionParagonInfo(1) == nil")
        .unwrap();
    assert!(is_nil);
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[test]
fn test_c_reputation_get_num_factions() {
    let env = env();
    supply_reputation_row(&env);
    let count: i32 = env.eval("return C_Reputation.GetNumFactions()").unwrap();
    assert!(count > 0, "expected faction list to have entries");
}

// Wrath has no list or watch member in the namespace.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_c_reputation_get_watched_faction_data() {
    let env = env();
    supply_reputation_row(&env);
    let name: String = env
        .eval("return C_Reputation.GetWatchedFactionData().name")
        .unwrap();
    assert!(!name.is_empty(), "expected watched faction to have a name");
}

/// PTR reads the Rust models of Retail, so its shipped session needs the same start data.
#[cfg(feature = "client-ptr")]
#[test]
fn ptr_shipped_scenario_fills_reputation_and_achievements() {
    let env = env();
    env.state().borrow_mut().populate_shipped_scenario();
    let (factions, watched, completed): (i32, i32, bool) = env
        .eval(
            "return C_Reputation.GetNumFactions(), \
             C_Reputation.GetWatchedFactionData().factionID, HasCompletedAnyAchievement()",
        )
        .unwrap();
    assert_eq!((factions, watched, completed), (6, 2710, true));
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[test]
fn test_c_reputation_set_watched_faction_by_id_noop() {
    let env = env();
    env.eval::<()>("C_Reputation.SetWatchedFactionByID(1)")
        .unwrap();
}

// ============================================================================
// C_Texture
// ============================================================================

#[test]
fn test_c_texture_get_atlas_info_unknown_nil() {
    let env = env();
    let is_nil: bool = env
        .eval("return C_Texture.GetAtlasInfo('NonExistentAtlas99999') == nil")
        .unwrap();
    assert!(is_nil);
}

#[test]
fn test_c_texture_get_atlas_info_is_function() {
    let env = env();
    let is_func: bool = env
        .eval("return type(C_Texture.GetAtlasInfo) == 'function'")
        .unwrap();
    assert!(is_func);
}

#[test]
fn test_c_texture_get_filename_from_file_data_id_nil() {
    let env = env();
    // Miss contract: exactly one return, the empty string (never nil).
    let result: (i32, String) = env
        .eval(
            "return select('#', C_Texture.GetFilenameFromFileDataID(12345)), \
             C_Texture.GetFilenameFromFileDataID(12345)",
        )
        .unwrap();
    assert_eq!(result.0, 1);
    assert_eq!(result.1, "");
}

#[cfg(feature = "retail-12-0-0")]
#[test]
fn test_c_creature_info_get_creature_id_returns_numeric_ids() {
    env()
        .eval::<()>(
            r#"
            local cases = {
                {guid = "Creature-0-0-0-0-448-000001", id = 448},
                {guid = "Creature-0-0-0-0-17306-000002", id = 17306},
            }
            for _, case in ipairs(cases) do
                assert(select('#', C_CreatureInfo.GetCreatureID(case.guid)) == 1)
                local actual = C_CreatureInfo.GetCreatureID(case.guid)
                assert(type(actual) == "number" and actual == case.id)
            end
            "#,
        )
        .expect("Creature GUIDs return exactly one numeric creature ID");
}

#[cfg(feature = "retail-12-0-0")]
#[test]
fn test_c_creature_info_get_creature_id_player_guid_returns_nil() {
    env()
        .eval::<()>(
            r#"
            local guid = "Player-1-00000001"
            assert(select('#', C_CreatureInfo.GetCreatureID(guid)) == 1)
            assert(C_CreatureInfo.GetCreatureID(guid) == nil)
            "#,
        )
        .expect("existing parser policy returns exactly one nil for a Player GUID");
}

#[cfg(feature = "retail-12-0-0")]
#[test]
fn test_c_creature_info_get_creature_id_empty_guid_returns_nil() {
    env()
        .eval::<()>(
            r#"
            -- Existing simulator parser policy, not native validation proof.
            assert(select('#', C_CreatureInfo.GetCreatureID("")) == 1)
            assert(C_CreatureInfo.GetCreatureID("") == nil)
            "#,
        )
        .expect("existing parser policy returns exactly one nil for an empty GUID");
}

// ============================================================================
// C_CreatureInfo - GetClassInfo
// ============================================================================

#[test]
fn test_c_creature_info_get_class_info_warrior() {
    let env = env();
    let (class_name, class_file, class_id): (String, String, i32) = env
        .eval(
            r#"
            local info = C_CreatureInfo.GetClassInfo(1)
            return info.className, info.classFile, info.classID
            "#,
        )
        .unwrap();
    assert_eq!(class_name, "Warrior");
    assert_eq!(class_file, "WARRIOR");
    assert_eq!(class_id, 1);
}

#[cfg(modern_retail_api)]
#[test]
fn test_c_creature_info_get_class_info_evoker() {
    let env = env();
    let class_name: String = env
        .eval("return C_CreatureInfo.GetClassInfo(13).className")
        .unwrap();
    assert_eq!(class_name, "Evoker");
}

/// Clean-room answer 413, part 9.
#[test]
fn an_unknown_class_gives_nil_or_no_values() {
    env()
        .exec(
            r##"
            local function count(...) return select("#", ...) end
            for _, index in ipairs({ 0, -1, GetNumClasses() + 1, 10000 }) do
                assert(count(GetClassInfo(index)) == 0, "GetClassInfo " .. index)
            end
            for _, wrong in ipairs({ false, "warrior", {} }) do
                local ok, message = pcall(GetClassInfo, wrong)
                assert(not ok and message:find("Usage: GetClassInfo(Index)", 1, true), message)
            end
            assert(not pcall(GetClassInfo))
            for _, id in ipairs({ 0, 99, 999999 }) do
                assert(count(C_CreatureInfo.GetClassInfo(id)) == 1)
                assert(C_CreatureInfo.GetClassInfo(id) == nil, "C_CreatureInfo " .. id)
            end
            "##,
        )
        .unwrap();
}

// ============================================================================
// C_CreatureInfo - GetRaceInfo
// ============================================================================

#[test]
fn test_c_creature_info_get_race_info_human() {
    let env = env();
    let (race_name, client_file, race_id): (String, String, i32) = env
        .eval(
            r#"
            local info = C_CreatureInfo.GetRaceInfo(1)
            return info.raceName, info.clientFileString, info.raceID
            "#,
        )
        .unwrap();
    assert_eq!(race_name, "Human");
    assert_eq!(client_file, "Human");
    assert_eq!(race_id, 1);
}

#[test]
fn test_c_creature_info_get_race_info_night_elf() {
    let env = env();
    let (race_name, client_file): (String, String) = env
        .eval(
            r#"
            local info = C_CreatureInfo.GetRaceInfo(4)
            return info.raceName, info.clientFileString
            "#,
        )
        .unwrap();
    assert_eq!(race_name, "Night Elf");
    assert_eq!(client_file, "NightElf");
}

#[test]
fn test_c_creature_info_get_race_info_dracthyr() {
    let env = env();
    let name: String = env
        .eval("return C_CreatureInfo.GetRaceInfo(52).raceName")
        .unwrap();
    assert_eq!(name, "Dracthyr");
    let name: String = env
        .eval("return C_CreatureInfo.GetRaceInfo(70).raceName")
        .unwrap();
    assert_eq!(name, "Dracthyr");
}

#[test]
fn test_c_creature_info_get_race_info_earthen() {
    let env = env();
    let name: String = env
        .eval("return C_CreatureInfo.GetRaceInfo(84).raceName")
        .unwrap();
    assert_eq!(name, "Earthen");
    let name: String = env
        .eval("return C_CreatureInfo.GetRaceInfo(85).raceName")
        .unwrap();
    assert_eq!(name, "Earthen");
}

#[test]
fn test_c_creature_info_get_race_info_unknown() {
    let env = env();
    let name: String = env
        .eval("return C_CreatureInfo.GetRaceInfo(9999).raceName")
        .unwrap();
    assert_eq!(name, "Unknown");
}

// ============================================================================
// C_CreatureInfo - GetCreatureTypeIDs / GetCreatureTypeInfo
// ============================================================================

#[test]
fn test_c_creature_info_get_creature_type_ids() {
    let env = env();
    let count: i32 = env
        .eval("return #C_CreatureInfo.GetCreatureTypeIDs()")
        .unwrap();
    assert_eq!(count, 10);
}

#[test]
fn test_c_creature_info_get_creature_type_info_beast() {
    let env = env();
    let (name, type_id): (String, i32) = env
        .eval(
            r#"
            local info = C_CreatureInfo.GetCreatureTypeInfo(1)
            return info.name, info.creatureTypeID
            "#,
        )
        .unwrap();
    assert_eq!(name, "Beast");
    assert_eq!(type_id, 1);
}

#[test]
fn test_c_creature_info_get_creature_type_info_humanoid() {
    let env = env();
    let name: String = env
        .eval("return C_CreatureInfo.GetCreatureTypeInfo(7).name")
        .unwrap();
    assert_eq!(name, "Humanoid");
}

#[test]
fn test_c_creature_info_get_creature_type_info_unknown() {
    let env = env();
    let name: String = env
        .eval("return C_CreatureInfo.GetCreatureTypeInfo(99).name")
        .unwrap();
    assert_eq!(name, "Unknown");
}

// ============================================================================
// C_CreatureInfo - GetCreatureFamilyIDs / GetCreatureFamilyInfo
// ============================================================================

#[test]
fn creature_family_ids_name_the_rows_of_the_client() {
    let env = env();
    let count: i32 = env
        .eval(
            r#"
            local n = 0
            for _, id in ipairs(C_CreatureInfo.GetCreatureFamilyIDs()) do
                local info = C_CreatureInfo.GetCreatureFamilyInfo(id)
                assert(info.id == id and info.name ~= "")
                n = n + 1
            end
            return n
            "#,
        )
        .unwrap();
    assert!(count > 20, "{count}");
}

#[test]
fn creature_family_info_gives_name_and_icon() {
    let env = env();
    env.exec(
        r#"
        local wolf = C_CreatureInfo.GetCreatureFamilyInfo(1)
        assert(wolf.name == "Wolf" and wolf.iconFile == 132203)
        assert(C_CreatureInfo.GetCreatureFamilyInfo(9999) == nil)
        "#,
    )
    .unwrap();
}

// ============================================================================
// C_CreatureInfo - GetFactionInfo
// ============================================================================

#[test]
fn test_c_creature_info_get_faction_info_alliance_human() {
    let env = env();
    let (name, group_tag): (String, String) = env
        .eval(
            r#"
            local info = C_CreatureInfo.GetFactionInfo(1)
            return info.name, info.groupTag
            "#,
        )
        .unwrap();
    assert_eq!(name, "Alliance");
    assert_eq!(group_tag, "Alliance");
}

#[test]
fn test_c_creature_info_get_faction_info_horde_orc() {
    let env = env();
    let name: String = env
        .eval("return C_CreatureInfo.GetFactionInfo(2).name")
        .unwrap();
    assert_eq!(name, "Horde");
}

#[test]
fn test_c_creature_info_get_faction_info_neutral_pandaren() {
    let env = env();
    let name: String = env
        .eval("return C_CreatureInfo.GetFactionInfo(24).name")
        .unwrap();
    assert_eq!(name, "Neutral");
}

#[test]
fn test_c_creature_info_get_faction_info_unknown_nil() {
    let env = env();
    let is_nil: bool = env
        .eval("return C_CreatureInfo.GetFactionInfo(9999) == nil")
        .unwrap();
    assert!(is_nil);
}

// ============================================================================
// C_Covenants
// ============================================================================

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn test_c_covenants_get_covenant_data_kyrian() {
    let env = env();
    let (id, name, soulbind_ids): (i32, String, String) = env
        .eval(
            r#"
            local data = C_Covenants.GetCovenantData(1)
            return data.ID, data.name, table.concat(data.soulbindIDs, ",")
            "#,
        )
        .unwrap();
    assert_eq!(id, 1);
    assert_eq!(name, "Kyrian");
    assert_eq!(soulbind_ids, "7,13,18");
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn test_c_covenants_get_covenant_data_necrolord() {
    let env = env();
    let name: String = env
        .eval("return C_Covenants.GetCovenantData(4).name")
        .unwrap();
    assert_eq!(name, "Necrolord");
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn test_c_covenants_get_covenant_data_for_each_id() {
    env()
        .exec(
            r##"
            local ids = C_Covenants.GetCovenantIDs()
            for _, id in ipairs(ids) do
                local data = C_Covenants.GetCovenantData(id)
                assert(data.ID == id and type(data.name) == "string", id)
                assert(type(data.textureKit) == "string" and type(data.soulbindIDs) == "table", id)
                assert(type(data.factionID) == "number", id)
                assert(type(data.celebrationSoundKit) == "number", id)
            end
            local unknown = ids[#ids] + 1
            assert(select("#", C_Covenants.GetCovenantData(unknown)) == 1)
            assert(C_Covenants.GetCovenantData(unknown) == nil)
            "##,
        )
        .unwrap();
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn test_c_covenants_get_active_covenant_id_zero() {
    let env = env();
    let id: i32 = env
        .eval("return C_Covenants.GetActiveCovenantID()")
        .unwrap();
    assert_eq!(id, 0);
}

/// Clean-room 416: every row of the client table Covenant.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn test_c_covenants_get_covenant_ids() {
    let expected = if cfg!(feature = "client-wowforever") {
        "46,48"
    } else {
        "1,2,3,4,12,13,14,15,20,21,23,24,25,26,27,28,29,30,31,32,33,34,35,36,37,38,39,40,41,43,44,\
         45,47,49,55"
    };
    let ids: String = env()
        .eval("return table.concat(C_Covenants.GetCovenantIDs(), ',')")
        .unwrap();
    assert_eq!(ids, expected);
}

/// Clean-room 416: Mists does not have these functions. The other Classic clients have no table.
#[cfg(not(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
)))]
#[test]
fn test_c_covenants_is_absent_on_classic_clients() {
    let absent: bool = env().eval("return C_Covenants == nil").unwrap();
    assert!(absent);
}

#[test]
fn test_c_specialization_info_get_spec_ids_returns_table() {
    let env = env();
    if cfg!(feature = "client-wowforever") {
        env.exec(r#"
            for _, row in ipairs({{1,1491},{2,1486},{8,1482}}) do
                local specs=C_SpecializationInfo.GetSpecIDs(row[1]); assert(type(specs)=='table' and #specs==1 and specs[1]==row[2])
            end
        "#).unwrap();
        return;
    }
    let (is_table, holy, protection, retribution): (bool, i32, i32, i32) = env
        .eval(
            r#"
            local specs = C_SpecializationInfo.GetSpecIDs(1)
            local paladinSpecs = C_SpecializationInfo.GetSpecIDs(2)
            return type(specs) == "table", paladinSpecs[1], paladinSpecs[2], paladinSpecs[3]
            "#,
        )
        .unwrap();
    assert!(is_table);
    assert_eq!((holy, protection, retribution), (65, 66, 70));
}

// ============================================================================
// C_Soulbinds
// ============================================================================

#[cfg(not(classic_client_api))]
#[test]
fn test_c_soulbinds_get_active_soulbind_id_zero() {
    let env = env();
    let id: i32 = env
        .eval("return C_Soulbinds.GetActiveSoulbindID()")
        .unwrap();
    assert_eq!(id, 0);
}

#[cfg(not(classic_client_api))]
#[test]
fn test_c_soulbinds_get_soulbind_data_defaults() {
    let env = env();
    let (id, name, covenant_id): (i32, String, i32) = env
        .eval(
            r#"
            local data = C_Soulbinds.GetSoulbindData(18)
            return data.ID, data.name, data.covenantID
            "#,
        )
        .unwrap();
    assert_eq!(id, 18);
    assert_eq!(name, "Forgelite Prime Mikanikos");
    assert_eq!(covenant_id, 1);
}

#[cfg(modern_retail_api)]
#[test]
fn test_c_soulbinds_get_conduit_collection_empty() {
    let env = env();
    let count: i32 = env
        .eval(
            r#"
            local n = 0
            for _ in pairs(C_Soulbinds.GetConduitCollection(1)) do n = n + 1 end
            return n
            "#,
        )
        .unwrap();
    assert_eq!(count, 0);
}

#[cfg(modern_retail_api)]
#[test]
fn test_c_soulbinds_get_conduit_collection_data_nil() {
    let env = env();
    let is_nil: bool = env
        .eval("return C_Soulbinds.GetConduitCollectionData(1) == nil")
        .unwrap();
    assert!(is_nil);
}

#[cfg(modern_retail_api)]
#[test]
fn test_c_soulbinds_is_conduit_installed_false() {
    let env = env();
    let installed: bool = env
        .eval("return C_Soulbinds.IsConduitInstalled(1, 1)")
        .unwrap();
    assert!(!installed);
}

// ============================================================================
// All namespaces exist as tables
// ============================================================================

#[cfg(not(classic_client_api))]
#[test]
fn test_all_namespaces_are_tables() {
    let env = env();
    for ns in &[
        "C_XMLUtil",
        "C_VoiceChat",
        "C_TTSSettings",
        "C_Reputation",
        "C_Texture",
        "C_CreatureInfo",
        "C_Covenants",
        "C_Soulbinds",
    ] {
        // The 3.3.5 client has no text to speech.
        if cfg!(feature = "client-wrath") && *ns == "C_TTSSettings" {
            continue;
        }
        // `test_c_covenants_is_absent_on_classic_clients` has these clients.
        if *ns == "C_Covenants"
            && !cfg!(any(
                feature = "client-retail",
                feature = "client-ptr",
                feature = "client-wowforever"
            ))
        {
            continue;
        }
        let is_table: bool = env
            .eval(&format!("return type({}) == 'table'", ns))
            .unwrap();
        assert!(is_table, "{} should be a table", ns);
    }
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn supply_reputation_row(env: &wow_ui_sim::lua_api::WowLuaEnv) {
    use wow_ui_sim::c_api::reputation_model::ReputationFaction;
    let mut state = env.state().borrow_mut();
    state.reputation.factions.push(ReputationFaction {
        faction_id: 899_101,
        name: Some("Fixture reputation".to_owned()),
        ..Default::default()
    });
    state.reputation.watched_faction_id = Some(899_101);
}

#[cfg(vanilla_client_api)]
fn supply_reputation_row(env: &wow_ui_sim::lua_api::WowLuaEnv) {
    env.state().borrow_mut().factions = vec![wow_ui_sim::lua_api::state::FactionEntry {
        faction_id: 899_101,
        name: "Fixture reputation".to_owned(),
        is_watched: true,
        ..Default::default()
    }];
}

#[cfg(feature = "client-mists")]
fn supply_reputation_row(env: &wow_ui_sim::lua_api::WowLuaEnv) {
    use wow_ui_sim::c_api::reputation_model::ReputationFaction;
    let mut state = env.state().borrow_mut();
    state.reputation.factions.push(ReputationFaction {
        faction_id: 899_101,
        name: Some("Fixture reputation".to_owned()),
        reputation_index: Some(1),
        ..Default::default()
    });
    state.watched_reputation_slot = Some(1);
}
