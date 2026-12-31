//! Host-supplied game-message metadata and measured Forever message rows.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::state_backed_queries::dispatch_named_game_error;
use crate::lua_api::globals::strings::string_data::GAME_ERRORS;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

#[derive(Clone, Debug)]
pub(crate) struct GameMessageInfo {
    error_name: String,
    sound_kit: Option<u32>,
    vocal_error: Option<u32>,
}

// R88h225: VERIFIED 70707 table rows + 1 are the numeric API inputs. INFERRED: the input is
// the `LE_GAME_ERR_*` number with the same symbolic label; publication unmeasured.
// VERIFIED (R88h221/R88h225): vocal selectors from the 70707 records. These rows have no
// standalone kit. Selector zero is present, not the absence marker 68.
const FOREVER_MESSAGES: &[(&str, Option<u32>)] = &[
    ("ERR_INV_FULL", Some(0)),
    ("ERR_LOOT_LOCKED", Some(33)),
    ("ERR_MUST_EQUIP_ITEM", Some(49)),
    ("ERR_VOICE_CHAT_GENERIC_UNABLE_TO_CONNECT", None),
    ("ERR_VOICE_CHAT_SERVICE_LOST", None),
    ("ERR_VOICE_CHAT_CHANNEL_NAME_TOO_SHORT", None),
    ("ERR_VOICE_CHAT_CHANNEL_NAME_TOO_LONG", None),
    ("ERR_VOICE_CHAT_CHANNEL_ALREADY_EXISTS", None),
    ("ERR_VOICE_CHAT_TARGET_NOT_FOUND", None),
    ("ERR_VOICE_CHAT_TOO_MANY_REQUESTS", None),
    ("ERR_VOICE_CHAT_PLAYER_SILENCED", None),
    ("ERR_VOICE_CHAT_PARENTAL_DISABLE_ALL", None),
    ("ERR_VOICE_CHAT_DISABLED", None),
];

fn game_error_number(text_global: &str) -> u32 {
    let (_, number) = GAME_ERRORS
        .iter()
        .find(|(name, _)| name.strip_prefix("LE_GAME_") == Some(text_global))
        .expect("the Forever table has every message row");
    number.unsigned_abs()
}

pub(crate) fn default_rows() -> std::collections::HashMap<u32, GameMessageInfo> {
    if ACTIVE != ClientProfile::WowForever {
        return Default::default();
    }
    FOREVER_MESSAGES
        .iter()
        .map(|&(name, vocal_error)| {
            let info = GameMessageInfo {
                error_name: name.to_owned(),
                sound_kit: None,
                vocal_error,
            };
            (game_error_number(name), info)
        })
        .collect()
}

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    if ACTIVE == ClientProfile::WowForever {
        return register_forever(lua);
    }
    // The stock complete button without a choice (`QuestFrame.lua`).
    if cfg!(classic_client_api) || crate::client_profile::ACTIVE.uses_retail_model() {
        register_quest_choice_error(lua)?;
    }
    if cfg!(classic_client_api) {
        // Consumer on Mists, Era and Anniversary: `Classic/UIErrorsFrame.lua:142`.
        return rilua::LuaApiMut::register_function(lua, "GetGameMessageInfo", query);
    }
    if crate::client_profile::ACTIVE.uses_retail_model() {
        rilua::LuaApiMut::register_function(lua, "NotWhileDeadError", not_while_dead_error)?;
    }
    crate::c_api::register_global_function_from_r88y(lua, "GetGameMessageInfo", query)
}

fn register_quest_choice_error(lua: &mut rilua::Lua) -> LuaResult<()> {
    rilua::LuaApiMut::register_function(lua, "QuestChooseRewardError", quest_choose_reward_error)
}

fn register_forever(lua: &mut rilua::Lua) -> LuaResult<()> {
    register_quest_choice_error(lua)?;
    crate::lua_api::globals::security::register_native_function_with_flags(
        lua,
        "NotWhileDeadError",
        not_while_dead_error,
        3,
    )?;
    crate::lua_api::globals::security::register_native_function_with_flags(
        lua,
        "GetGameMessageInfo",
        query,
        3,
    )
}

// INFERRED: GameErrorDocumentation.lua:28; the panel manager rejects dead players.
fn not_while_dead_error(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_named_game_error(state, "LE_GAME_ERR_PLAYER_DEAD", "ERR_PLAYER_DEAD")?;
    Ok(0)
}

// INFERRED: QuestFrame.lua:150 and shipped quest-choice error identifiers.
fn quest_choose_reward_error(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_named_game_error(
        state,
        "LE_GAME_ERR_QUEST_MUST_CHOOSE",
        "ERR_QUEST_MUST_CHOOSE",
    )?;
    Ok(0)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetGameMessageInfo", supply)
}

fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)?;
    let Some(error_name) = Option::<String>::from_stack(state, 2)? else {
        borrow_state_mut(state)?.game_message_info.remove(&index);
        return Ok(0);
    };
    let info = GameMessageInfo {
        error_name,
        sound_kit: Option::<u32>::from_stack(state, 3)?,
        vocal_error: Option::<u32>::from_stack(state, 4)?,
    };
    borrow_state_mut(state)?
        .game_message_info
        .insert(index, info);
    Ok(0)
}

fn query(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)?;
    let Some(info) = borrow_state(state)?.game_message_info.get(&index).cloned() else {
        return Ok(0);
    };
    let name = create_string(state, &info.error_name);
    state.push(name);
    state.push(optional_id(info.sound_kit));
    state.push(optional_id(info.vocal_error));
    Ok(3)
}

fn optional_id(id: Option<u32>) -> Val {
    id.map_or(Val::Nil, |id| Val::Num(f64::from(id)))
}
