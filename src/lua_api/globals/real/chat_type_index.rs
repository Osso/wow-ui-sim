//! Chat-type lookup on every client.
//!
//! `ChatTypeInfoColors.lua` consumes this while assigning `ChatTypeInfo[name].id`.
//! INFERRED "R88g9 (native evidence pending)": the fixed-name order projects the
//! pinned Retail `Blizzard_ChatFrameBase/Shared/ChatTypeInfoConstants.lua`
//! declaration order. `SMART_WHISPER` aliases `WHISPER`. Channel slots follow
//! `CHANNEL1`..`CHANNEL20`. INFERRED: every client uses this order. The names
//! after `PING` are not in those constants; each has its own id so that one
//! type's color event does not recolor another type's lines.

use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{Lua, LuaApiMut, LuaResult, Val, runtime_error};

const CHAT_TYPE_NAMES: &[&str] = &[
    "SYSTEM",
    "SAY",
    "PARTY",
    "RAID",
    "GUILD",
    "OFFICER",
    "GUILD_DISCORD",
    "YELL",
    "WHISPER",
    "WHISPER_INFORM",
    "REPLY",
    "EMOTE",
    "TEXT_EMOTE",
    "MONSTER_SAY",
    "MONSTER_PARTY",
    "MONSTER_YELL",
    "MONSTER_WHISPER",
    "MONSTER_EMOTE",
    "CHANNEL",
    "CHANNEL_JOIN",
    "CHANNEL_LEAVE",
    "CHANNEL_LIST",
    "CHANNEL_NOTICE",
    "CHANNEL_NOTICE_USER",
    "TARGETICONS",
    "AFK",
    "DND",
    "IGNORED",
    "SKILL",
    "LOOT",
    "CURRENCY",
    "MONEY",
    "OPENING",
    "TRADESKILLS",
    "PET_INFO",
    "COMBAT_MISC_INFO",
    "COMBAT_XP_GAIN",
    "COMBAT_HONOR_GAIN",
    "COMBAT_FACTION_CHANGE",
    "BG_SYSTEM_NEUTRAL",
    "BG_SYSTEM_ALLIANCE",
    "BG_SYSTEM_HORDE",
    "RAID_LEADER",
    "RAID_WARNING",
    "RAID_BOSS_WHISPER",
    "RAID_BOSS_EMOTE",
    "QUEST_BOSS_EMOTE",
    "ENCOUNTER_EVENT",
    "FILTERED",
    "INSTANCE_CHAT",
    "INSTANCE_CHAT_LEADER",
    "RESTRICTED",
    "ACHIEVEMENT",
    "GUILD_ACHIEVEMENT",
    "PARTY_LEADER",
    "BN_WHISPER",
    "BN_WHISPER_INFORM",
    "BN_ALERT",
    "BN_BROADCAST",
    "BN_BROADCAST_INFORM",
    "BN_INLINE_TOAST_ALERT",
    "BN_INLINE_TOAST_BROADCAST",
    "BN_INLINE_TOAST_BROADCAST_INFORM",
    "BN_WHISPER_PLAYER_OFFLINE",
    "PET_BATTLE_COMBAT_LOG",
    "PET_BATTLE_INFO",
    "COMMUNITIES_CHANNEL",
    "VOICE_TEXT",
    "PING",
    "WHISPER_FOREIGN",
    "BATTLENET",
    "ARENA_POINTS",
    "BN_INLINE_TOAST_CONVERSATION",
    "ENCOUNTER_RAID_BOSS_EMOTE",
    "ENCOUNTER_RAID_BOSS_WHISPER",
    "COLLECTED_APPEARANCE",
    "DISCORD_PLAYER_NAME",
    // Declared by Wrath's ChatFrame.lua only.
    "BATTLEGROUND",
    "BATTLEGROUND_LEADER",
    "BN_CONVERSATION",
    "BN_CONVERSATION_NOTICE",
    "BN_CONVERSATION_LIST",
    // A vendor CopyTable of GUILD_ACHIEVEMENT with its own color. INFERRED id.
    "GUILD_ITEM_LOOTED",
];

pub(crate) fn register_all(lua: &mut Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetChatTypeIndex", get_chat_type_index)?;
    #[cfg(any(modern_retail_api, classic_client_api))]
    register_chat_info_queries(lua.state_mut())?;
    Ok(())
}

/// ChatInfoDocumentation: byte-identical Retail/Forever blocks. Original consumers:
/// TextToSpeechFrame.lua (GetChatTypeName) and Blizzard_Channels ChannelButton /
/// VoiceChatPrompt (IsPartyChannelType).
#[cfg(any(modern_retail_api, classic_client_api))]
fn register_chat_info_queries(state: &mut LuaState) -> LuaResult<()> {
    let namespace = crate::c_api::ensure_namespace(state, "C_ChatInfo")?;
    crate::lua_bridge::table_set_rust_fn_static(
        state,
        namespace,
        "GetChatTypeName",
        get_chat_type_name,
    )?;
    crate::lua_bridge::table_set_rust_fn_static(
        state,
        namespace,
        "IsPartyChannelType",
        is_party_channel_type,
    )
}

/// Inverse of `GetChatTypeIndex`; nil for ids no chat type occupies.
#[cfg(any(modern_retail_api, classic_client_api))]
fn get_chat_type_name(state: &mut LuaState) -> LuaResult<u32> {
    let Val::Num(id) = stack_val(state, 1) else {
        return Err(runtime_error(
            "C_ChatInfo.GetChatTypeName: typeID must be a number",
        ));
    };
    let name = chat_type_name(id).map(|name| crate::lua_api::methods::create_string(state, &name));
    state.push(name.unwrap_or(Val::Nil));
    Ok(1)
}

#[cfg(any(modern_retail_api, classic_client_api))]
fn chat_type_name(id: f64) -> Option<String> {
    if id.fract() != 0.0 || id < 1.0 {
        return None;
    }
    let id = id as usize;
    match id {
        1..=51 => CHAT_TYPE_NAMES.get(id - 1).map(|name| (*name).to_string()),
        52..=71 => Some(format!("CHANNEL{}", id - 51)),
        _ => CHAT_TYPE_NAMES.get(id - 21).map(|name| (*name).to_string()),
    }
}

/// Highest accepted `Enum.ChatChannelType` (answer 462): `DiscordSolo` on PTR and Forever,
/// `Communities` on Retail. The limit of the Classic clients is not known, so they have none.
#[cfg(any(modern_retail_api, classic_client_api))]
const LAST_CHAT_CHANNEL_TYPE: f64 =
    if cfg!(any(feature = "client-ptr", feature = "client-wowforever")) {
        7.0
    } else if cfg!(feature = "client-retail") {
        4.0
    } else {
        f64::INFINITY
    };

/// Enum.ChatChannelType: PrivateParty (2) and PublicParty (3) are party channels; DiscordParty (5)
/// is not. The text of the range error is INFERRED.
#[cfg(any(modern_retail_api, classic_client_api))]
fn is_party_channel_type(state: &mut LuaState) -> LuaResult<u32> {
    let Val::Num(kind) = stack_val(state, 1) else {
        return Err(runtime_error(
            "C_ChatInfo.IsPartyChannelType: channelType must be a number",
        ));
    };
    if !(0.0..=LAST_CHAT_CHANNEL_TYPE).contains(&kind) {
        return Err(runtime_error(
            "C_ChatInfo.IsPartyChannelType: channelType is out of range",
        ));
    }
    state.push(Val::Bool(kind == 2.0 || kind == 3.0));
    Ok(1)
}

fn get_chat_type_index(state: &mut LuaState) -> LuaResult<u32> {
    let index = match stack_val(state, 1) {
        Val::Num(_) => 0,
        Val::Str(interned) => {
            let name = state
                .gc
                .string_arena
                .get(interned)
                .map(|bytes| String::from_utf8_lossy(bytes.data()).to_ascii_uppercase())
                .unwrap_or_default();
            lookup_type(&name).unwrap_or(0)
        }
        value => {
            let got = if state.top <= state.base {
                "no value"
            } else {
                value.type_name()
            };
            return Err(runtime_error(format!(
                "bad argument #1 to 'GetChatTypeIndex' (string expected, got {got})"
            )));
        }
    };
    state.push(Val::Num(index as f64));
    Ok(1)
}

/// The index of an uppercase type name; `None` when there is no such type.
pub(crate) fn lookup_type(name: &str) -> Option<u32> {
    lookup_fixed_type(name).or_else(|| lookup_channel_type(name))
}

fn lookup_fixed_type(name: &str) -> Option<u32> {
    if name == "SMART_WHISPER" {
        return lookup_fixed_type("WHISPER");
    }
    CHAT_TYPE_NAMES
        .iter()
        .position(|candidate| *candidate == name)
        .map(|index| chat_type_index(index))
}

fn lookup_channel_type(name: &str) -> Option<u32> {
    let number = name.strip_prefix("CHANNEL")?.parse::<u32>().ok()?;
    (1..=20).contains(&number).then(|| 51 + number)
}

fn chat_type_index(zero_based: usize) -> u32 {
    let index = zero_based + 1;
    if index > 51 {
        (index + 20) as u32
    } else {
        index as u32
    }
}

#[cfg(test)]
mod tests {
    use super::{CHAT_TYPE_NAMES, lookup_type};
    use std::collections::HashSet;

    #[test]
    #[cfg(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ))]
    fn party_channel_type_rejects_values_above_the_client_enum() {
        let env = crate::lua_api::WowLuaEnv::new().unwrap();
        let last = if cfg!(feature = "client-retail") {
            4
        } else {
            7
        };
        env.exec(&format!("LAST = {last}")).unwrap();
        env.exec(
            r#"
            for kind = 0, LAST do
                assert(C_ChatInfo.IsPartyChannelType(kind) == (kind == 2 or kind == 3), kind)
            end
            assert(not pcall(C_ChatInfo.IsPartyChannelType, LAST + 1))
            assert(not pcall(C_ChatInfo.IsPartyChannelType, -1))
            "#,
        )
        .unwrap();
    }

    #[test]
    fn only_smart_whisper_shares_an_id() {
        let fixed = CHAT_TYPE_NAMES.iter().map(|name| name.to_string());
        let slots = (1..=20).map(|slot| format!("CHANNEL{slot}"));
        let names: Vec<String> = fixed.chain(slots).collect();
        let ids: HashSet<u32> = names.iter().filter_map(|name| lookup_type(name)).collect();
        assert_eq!(ids.len(), names.len());
        assert_eq!(lookup_type("SMART_WHISPER"), lookup_type("WHISPER"));
    }
}
