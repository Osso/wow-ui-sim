//! Host-supplied game-message metadata and measured Forever voice message rows.

use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

#[derive(Clone, Debug)]
pub(crate) struct GameMessageInfo {
    error_name: String,
    sound_kit: Option<u32>,
    vocal_error: Option<u32>,
}

// R88h225: VERIFIED 70707 table rows + 1 are the numeric API inputs.
// INFERRED named constant join from exact symbolic labels; publication unmeasured.
const FOREVER_VOICE_MESSAGES: &[(u32, &str)] = &[
    (1090, "ERR_VOICE_CHAT_GENERIC_UNABLE_TO_CONNECT"),
    (1091, "ERR_VOICE_CHAT_SERVICE_LOST"),
    (1092, "ERR_VOICE_CHAT_CHANNEL_NAME_TOO_SHORT"),
    (1093, "ERR_VOICE_CHAT_CHANNEL_NAME_TOO_LONG"),
    (1094, "ERR_VOICE_CHAT_CHANNEL_ALREADY_EXISTS"),
    (1095, "ERR_VOICE_CHAT_TARGET_NOT_FOUND"),
    (1096, "ERR_VOICE_CHAT_TOO_MANY_REQUESTS"),
    (1097, "ERR_VOICE_CHAT_PLAYER_SILENCED"),
    (1098, "ERR_VOICE_CHAT_PARENTAL_DISABLE_ALL"),
    (1099, "ERR_VOICE_CHAT_DISABLED"),
];

// VERIFIED (R88h221/R88h225): input indices and vocal selectors from the 70707 records.
// These rows have no standalone kit. Selector zero is present, not the absence marker 68.
const FOREVER_VOCAL_MESSAGES: &[(u32, &str, u32)] = &[
    (3, "ERR_INV_FULL", 0),
    (178, "ERR_LOOT_LOCKED", 33),
    (213, "ERR_MUST_EQUIP_ITEM", 49),
];

fn forever_message_rows() -> impl Iterator<Item = (u32, &'static str, Option<u32>)> {
    FOREVER_VOICE_MESSAGES
        .iter()
        .map(|&(index, name)| (index, name, None))
        .chain(
            FOREVER_VOCAL_MESSAGES
                .iter()
                .map(|&(index, name, voice)| (index, name, Some(voice))),
        )
}

pub(crate) fn default_rows() -> std::collections::HashMap<u32, GameMessageInfo> {
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::WowForever {
        return Default::default();
    }
    forever_message_rows()
        .map(|(index, name, vocal_error)| {
            (
                index,
                GameMessageInfo {
                    error_name: name.to_owned(),
                    sound_kit: None,
                    vocal_error,
                },
            )
        })
        .collect()
}

fn register_forever_voice_indices(lua: &mut rilua::Lua) {
    for (index, name, _) in forever_message_rows() {
        let key = format!("LE_GAME_{name}");
        crate::c_api::set_global_val(lua.state_mut(), &key, Val::Num(f64::from(index)));
    }
}

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
        register_forever_voice_indices(lua);
        crate::lua_api::globals::security::register_native_function_with_flags(
            lua,
            "NotWhileDeadError",
            not_while_dead_error,
            3,
        )?;
        return crate::lua_api::globals::security::register_native_function_with_flags(
            lua,
            "GetGameMessageInfo",
            query,
            3,
        );
    }
    if cfg!(not(feature = "client-retail")) {
        // Consumer on Mists, Era and Anniversary: `Classic/UIErrorsFrame.lua:142`.
        return rilua::LuaApiMut::register_function(lua, "GetGameMessageInfo", query);
    }
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Retail {
        rilua::LuaApiMut::register_function(lua, "NotWhileDeadError", not_while_dead_error)?;
        rilua::LuaApiMut::register_function(
            lua,
            "QuestChooseRewardError",
            quest_choose_reward_error,
        )?;
    }
    crate::c_api::register_global_function_from_r88y(lua, "GetGameMessageInfo", query)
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

pub(crate) fn dispatch_named_game_error(
    state: &mut LuaState,
    type_global: &str,
    text_global: &str,
) -> LuaResult<()> {
    let code = crate::c_api::global_val(state, type_global);
    let message = crate::c_api::global_val(state, text_global);
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "UI_ERROR_MESSAGE",
        &[code, message],
    )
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
