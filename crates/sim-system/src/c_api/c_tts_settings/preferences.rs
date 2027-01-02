//! The 18 preference functions of `C_TTSSettings`. The model is one Lua table in the registry,
//! in the form that the storage saves: `account`, `character` and `saved`.

use super::storage_manager;
use crate::lua_api::methods::{
    borrow_state, create_string, create_table, registry_get, registry_set, table_get,
    table_get_num, table_get_static, table_set, table_set_num, table_set_static, val_to_string,
};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, RustFn, Val, runtime_error};

const MODEL: &str = "__tts_settings";

/// The chat types that the stock window reads out at first
/// (`TextToSpeechFrame.lua`, `DefaultLegacySettings`; `TextToSpeechCommands.lua:1-5`).
const DEFAULT_CHAT_TYPES: [&str; 18] = [
    "EMOTE",
    "SYSTEM",
    "WHISPER",
    "SAY",
    "YELL",
    "PARTY_LEADER",
    "PARTY",
    "OFFICER",
    "GUILD",
    "GUILD_ACHIEVEMENT",
    "ACHIEVEMENT",
    "RAID_LEADER",
    "RAID",
    "RAID_WARNING",
    "INSTANCE_CHAT_LEADER",
    "INSTANCE_CHAT",
    "BN_WHISPER",
    "PING",
];
/// The same stock defaults for `Enum.TtsBoolSetting` 0 to 4; the last one is `NarrateMyMessages`.
const DEFAULT_SETTINGS: [bool; 5] = [true, true, true, true, false];
/// The values of `Enum.TtsVoiceType`; each starts with the voice ID of the same number.
const VOICE_TYPES: [i32; 2] = [0, 1];
/// The fields of `ChatChannelInfo` (`ChatConstantsDocumentation.lua`). The first two are strings.
const CHANNEL_FIELDS: [&str; 6] = [
    "name",
    "shortcut",
    "localID",
    "instanceID",
    "zoneChannelID",
    "channelType",
];
const CHANNEL_STRING_FIELDS: usize = 2;

const FUNCTIONS: [(&str, RustFn); 18] = [
    ("GetSpeechRate", get_speech_rate),
    ("SetSpeechRate", set_speech_rate),
    ("GetSpeechVolume", get_speech_volume),
    ("SetSpeechVolume", set_speech_volume),
    ("GetVoiceOptionID", get_voice_option_id),
    ("GetVoiceOptionName", get_voice_option_name),
    ("SetVoiceOption", set_voice_option),
    ("SetVoiceOptionName", set_voice_option_name),
    ("GetSetting", get_setting),
    ("SetSetting", set_setting),
    ("GetChatTypeEnabled", get_chat_type_enabled),
    ("SetChatTypeEnabled", set_chat_type_enabled),
    ("GetChannelEnabled", get_channel_enabled),
    ("SetChannelEnabled", set_channel_enabled),
    ("SetChannelKeyEnabled", set_channel_key_enabled),
    ("SetDefaultSettings", set_default_settings),
    ("GetCharacterSettingsSaved", get_character_settings_saved),
    ("MarkCharacterSettingsSaved", mark_character_settings_saved),
];

/// Load the saved model, or make a new one, and publish the functions.
pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> crate::Result<()> {
    let saved = storage_manager(state)?.load_model(state, "TTSSettings")?;
    let model = match saved {
        Val::Nil => new_model(state),
        saved => validated_model(state, saved)?,
    };
    registry_set(state, MODEL, model);
    for (name, function) in FUNCTIONS {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

/// User-approved non-native model: fresh storage is unsaved, `MarkCharacterSettingsSaved` makes it saved.
fn new_model(state: &mut LuaState) -> Val {
    let model = create_table(state);
    for owner in ["account", "character"] {
        let preferences = default_preferences(state);
        table_set_static(state, model, owner, preferences);
    }
    table_set_static(state, model, "saved", Val::Bool(false));
    model
}

fn validated_model(state: &mut LuaState, model: Val) -> LuaResult<Val> {
    let valid = matches!(model, Val::Table(_))
        && matches!(table_get_static(state, model, "account"), Val::Table(_))
        && matches!(table_get_static(state, model, "character"), Val::Table(_))
        && matches!(table_get_static(state, model, "saved"), Val::Bool(_));
    if !valid {
        return Err(runtime_error("invalid persisted TTS model"));
    }
    Ok(model)
}

fn default_preferences(state: &mut LuaState) -> Val {
    let preferences = create_table(state);
    table_set_static(state, preferences, "rate", Val::Num(0.0));
    table_set_static(state, preferences, "volume", Val::Num(100.0));
    let voices = create_table(state);
    table_set_static(state, preferences, "voices", voices);
    for voice_type in VOICE_TYPES {
        let voice = create_table(state);
        table_set_static(state, voice, "id", Val::Num(f64::from(voice_type)));
        set_number_key(state, voices, f64::from(voice_type), voice);
    }
    let settings = create_table(state);
    table_set_static(state, preferences, "settings", settings);
    for (setting, value) in DEFAULT_SETTINGS.into_iter().enumerate() {
        set_number_key(state, settings, setting as f64, Val::Bool(value));
    }
    let chat_types = create_table(state);
    table_set_static(state, preferences, "chatTypes", chat_types);
    for name in DEFAULT_CHAT_TYPES {
        table_set_static(state, chat_types, name, Val::Bool(true));
    }
    for name in ["channels", "channelKeys"] {
        let empty = create_table(state);
        table_set_static(state, preferences, name, empty);
    }
    preferences
}

fn get_number_key(state: &LuaState, table: Val, key: f64) -> Val {
    match table {
        Val::Table(reference) => table_get_num(state, reference, key),
        _ => Val::Nil,
    }
}

fn set_number_key(state: &mut LuaState, table: Val, key: f64, value: Val) {
    if let Val::Table(reference) = table {
        table_set_num(state, reference, key, value);
    }
}

fn save(state: &mut LuaState) -> LuaResult<u32> {
    let model = registry_get(state, MODEL);
    storage_manager(state)?
        .save_model(state, "TTSSettings", model)
        .map_err(|error| runtime_error(error.to_string()))?;
    Ok(0)
}

fn owner(state: &LuaState) -> LuaResult<&'static str> {
    let of_character = borrow_state(state)?
        .cvars
        .get_bool("TTSUseCharacterSettings");
    Ok(if of_character { "character" } else { "account" })
}

/// The table `field` of the preferences that the CVar selects.
fn preference(state: &mut LuaState, field: &'static str) -> LuaResult<Val> {
    let preferences = selected_preferences(state)?;
    Ok(table_get_static(state, preferences, field))
}

fn selected_preferences(state: &mut LuaState) -> LuaResult<Val> {
    let owner = owner(state)?;
    let model = registry_get(state, MODEL);
    Ok(table_get_static(state, model, owner))
}

fn push_preference(state: &mut LuaState, field: &'static str) -> LuaResult<u32> {
    let value = preference(state, field)?;
    state.push(value);
    Ok(1)
}

/// Store argument 1. The range is the one of the stock slider; the native result of another value is UNKNOWN.
fn set_slider_value(
    state: &mut LuaState,
    field: &'static str,
    range: std::ops::RangeInclusive<f64>,
) -> LuaResult<u32> {
    let value = f64::from_stack(state, 1)?;
    if !range.contains(&value) {
        return Err(runtime_error(
            "C_TTSSettings value outside supported UI range",
        ));
    }
    let preferences = selected_preferences(state)?;
    table_set_static(state, preferences, field, Val::Num(value));
    save(state)
}

fn get_speech_rate(state: &mut LuaState) -> LuaResult<u32> {
    push_preference(state, "rate")
}

fn set_speech_rate(state: &mut LuaState) -> LuaResult<u32> {
    set_slider_value(state, "rate", -10.0..=10.0)
}

fn get_speech_volume(state: &mut LuaState) -> LuaResult<u32> {
    push_preference(state, "volume")
}

fn set_speech_volume(state: &mut LuaState) -> LuaResult<u32> {
    set_slider_value(state, "volume", 0.0..=100.0)
}

fn voice_type(state: &LuaState) -> LuaResult<f64> {
    let voice_type = i32::from_stack(state, 1)?;
    if !VOICE_TYPES.contains(&voice_type) {
        return Err(runtime_error("C_TTSSettings requires a TtsVoiceType"));
    }
    Ok(f64::from(voice_type))
}

/// The selection has an `id` or a `name`, as the player gave it.
fn voice_selection(state: &mut LuaState) -> LuaResult<Val> {
    let voice_type = voice_type(state)?;
    let voices = preference(state, "voices")?;
    Ok(get_number_key(state, voices, voice_type))
}

/// The voice of the supplied catalogue that `matches`; never an invented name, or an ID from a name.
fn catalogue_voice(
    state: &LuaState,
    matches: impl Fn(&(i32, String)) -> bool,
) -> LuaResult<(i32, String)> {
    let sim = borrow_state(state)?;
    let found = sim
        .voice_chat
        .local_tts_voices
        .iter()
        .find(|voice| matches(voice));
    found
        .cloned()
        .ok_or_else(|| runtime_error("UNKNOWN: selected TTS voice has no supplied catalogue match"))
}

fn get_voice_option_id(state: &mut LuaState) -> LuaResult<u32> {
    let selection = voice_selection(state)?;
    let mut id = table_get_static(state, selection, "id");
    if matches!(id, Val::Nil) {
        let name = table_get_static(state, selection, "name");
        let name = val_to_string(state, name).unwrap_or_default();
        let (voice_id, _) = catalogue_voice(state, |voice| voice.1 == name)?;
        id = Val::Num(f64::from(voice_id));
    }
    state.push(id);
    Ok(1)
}

fn get_voice_option_name(state: &mut LuaState) -> LuaResult<u32> {
    let selection = voice_selection(state)?;
    let mut name = table_get_static(state, selection, "name");
    if matches!(name, Val::Nil) {
        let id = table_get_static(state, selection, "id");
        let (_, voice_name) = catalogue_voice(
            state,
            |voice| matches!(id, Val::Num(id) if id == f64::from(voice.0)),
        )?;
        name = create_string(state, &voice_name);
    }
    state.push(name);
    Ok(1)
}

fn set_voice_option(state: &mut LuaState) -> LuaResult<u32> {
    let id = Val::Num(f64::from_stack(state, 2)?);
    store_voice(state, "id", id)
}

fn set_voice_option_name(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 2)?;
    let name = create_string(state, &name);
    store_voice(state, "name", name)
}

/// Replace the whole selection, so the other field goes.
fn store_voice(state: &mut LuaState, field: &'static str, value: Val) -> LuaResult<u32> {
    let voice_type = voice_type(state)?;
    let voices = preference(state, "voices")?;
    let voice = create_table(state);
    table_set_static(state, voice, field, value);
    set_number_key(state, voices, voice_type, voice);
    save(state)
}

fn setting(state: &LuaState) -> LuaResult<f64> {
    let setting = f64::from_stack(state, 1)?;
    if !(0..DEFAULT_SETTINGS.len()).any(|known| known as f64 == setting) {
        return Err(runtime_error("C_TTSSettings requires a TtsBoolSetting"));
    }
    Ok(setting)
}

fn get_setting(state: &mut LuaState) -> LuaResult<u32> {
    let setting = setting(state)?;
    let settings = preference(state, "settings")?;
    let value = get_number_key(state, settings, setting);
    state.push(value);
    Ok(1)
}

fn set_setting(state: &mut LuaState) -> LuaResult<u32> {
    let setting = setting(state)?;
    let value = bool::from_stack(state, 2)?;
    let settings = preference(state, "settings")?;
    set_number_key(state, settings, setting, Val::Bool(value));
    save(state)
}

fn get_chat_type_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let chat_types = preference(state, "chatTypes")?;
    let enabled = matches!(table_get(state, chat_types, &name), Val::Bool(true));
    state.push(Val::Bool(enabled));
    Ok(1)
}

fn set_chat_type_enabled(state: &mut LuaState) -> LuaResult<u32> {
    store_named_bool(state, "chatTypes")
}

/// Keeps the keys of old saved data. How the client makes a key from a channel is UNKNOWN.
fn set_channel_key_enabled(state: &mut LuaState) -> LuaResult<u32> {
    store_named_bool(state, "channelKeys")
}

fn store_named_bool(state: &mut LuaState, field: &'static str) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let value = bool::from_stack(state, 2)?;
    let values = preference(state, field)?;
    table_set(state, values, &name, Val::Bool(value));
    save(state)
}

/// The values of the `ChatChannelInfo` in argument 1, in the order of `CHANNEL_FIELDS`.
/// Whether the client compares other fields, or fewer, is UNKNOWN.
fn channel_argument(state: &mut LuaState) -> LuaResult<[Val; CHANNEL_FIELDS.len()]> {
    let info = stack_val(state, 1);
    if !matches!(info, Val::Table(_)) {
        return Err(rilua::stdlib::type_error(state, 0, "table"));
    }
    let mut values = [Val::Nil; CHANNEL_FIELDS.len()];
    for (index, field) in CHANNEL_FIELDS.into_iter().enumerate() {
        let value = table_get_static(state, info, field);
        let valid = match value {
            Val::Str(_) => index < CHANNEL_STRING_FIELDS,
            Val::Num(_) => index >= CHANNEL_STRING_FIELDS,
            _ => false,
        };
        if !valid {
            return Err(runtime_error(format!(
                "invalid ChatChannelInfo field: {field}"
            )));
        }
        values[index] = value;
    }
    Ok(values)
}

/// The stored entry (`info`, `enabled`) of the channel, or else the number of a new entry.
fn find_channel(
    state: &mut LuaState,
    channels: Val,
    wanted: &[Val; CHANNEL_FIELDS.len()],
) -> Result<Val, f64> {
    let mut number = 1.0;
    loop {
        let entry = get_number_key(state, channels, number);
        if matches!(entry, Val::Nil) {
            return Err(number);
        }
        let info = table_get_static(state, entry, "info");
        if (0..CHANNEL_FIELDS.len())
            .all(|index| table_get_static(state, info, CHANNEL_FIELDS[index]) == wanted[index])
        {
            return Ok(entry);
        }
        number += 1.0;
    }
}

fn get_channel_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let wanted = channel_argument(state)?;
    let channels = preference(state, "channels")?;
    let enabled = match find_channel(state, channels, &wanted) {
        Ok(entry) => table_get_static(state, entry, "enabled"),
        Err(_) => Val::Bool(false),
    };
    state.push(enabled);
    Ok(1)
}

fn set_channel_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let wanted = channel_argument(state)?;
    let enabled = Val::Bool(bool::from_stack(state, 2)?);
    let channels = preference(state, "channels")?;
    let entry = match find_channel(state, channels, &wanted) {
        Ok(entry) => entry,
        Err(number) => {
            let entry = create_table(state);
            let info = create_table(state);
            for (field, value) in CHANNEL_FIELDS.into_iter().zip(wanted) {
                table_set_static(state, info, field, value);
            }
            table_set_static(state, entry, "info", info);
            set_number_key(state, channels, number, entry);
            entry
        }
    };
    table_set_static(state, entry, "enabled", enabled);
    save(state)
}

fn set_default_settings(state: &mut LuaState) -> LuaResult<u32> {
    let owner = owner(state)?;
    let model = registry_get(state, MODEL);
    let preferences = default_preferences(state);
    table_set_static(state, model, owner, preferences);
    save(state)
}

fn get_character_settings_saved(state: &mut LuaState) -> LuaResult<u32> {
    let model = registry_get(state, MODEL);
    let saved = table_get_static(state, model, "saved");
    state.push(saved);
    Ok(1)
}

fn mark_character_settings_saved(state: &mut LuaState) -> LuaResult<u32> {
    let model = registry_get(state, MODEL);
    table_set_static(state, model, "saved", Val::Bool(true));
    save(state)
}
