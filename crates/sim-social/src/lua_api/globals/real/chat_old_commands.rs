//! Old chat and Battle.net globals of every client except Wrath that no stock file calls.
//! Evidence: clean-room answer 651j.

use crate::c_api::helpers::usage_text;
use crate::lua_api::globals::real::stdlib_arguments::{coerce_number, text_argument};
use crate::lua_api::methods::create_string;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, RustFn, Val};
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;

const FUNCTIONS: &[(&str, RustFn)] = &[
    ("BNTokenFindName", token_find_name),
    ("ChannelSetAllSilent", set_all_silent),
    ("ChannelSetPartyMemberSilent", set_party_member_silent),
    ("IsBNLogin", is_battle_net_login),
];

pub fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    FUNCTIONS
        .iter()
        .try_for_each(|&(name, function)| LuaApiMut::register_function(lua, name, function))
}

/// The text before and after a protected Battle.net name, or no value without one. INFERRED: the
/// marker is the `|K...|k` text of such a name.
fn token_find_name(state: &mut LuaState) -> LuaResult<u32> {
    let text = usage_text(state, 1, "Usage: BNTokenFindName(tokenstring)")?;
    let Some((prefix, suffix)) = around_protected_name(&text) else {
        return Ok(0);
    };
    for part in [prefix, suffix] {
        let value = create_string(state, part);
        state.push(value);
    }
    Ok(2)
}

fn around_protected_name(text: &str) -> Option<(&str, &str)> {
    let (prefix, rest) = text.split_once("|K")?;
    let (_, suffix) = rest.split_once("|k")?;
    Some((prefix, suffix))
}

/// The voice server gets the request, and there is none here.
fn set_all_silent(state: &mut LuaState) -> LuaResult<u32> {
    let is_channel_number = coerce_number(state, stack_val(state, 1)).is_some();
    if !is_channel_number && text_argument(state, 2).is_none() {
        return Err(plain_usage_error(
            state,
            "Usage: ChannelSetAllSilent(channel, memberName, silenceOn)",
        ));
    }
    Ok(0)
}

fn set_party_member_silent(state: &mut LuaState) -> LuaResult<u32> {
    usage_text(
        state,
        1,
        "Usage: ChannelSetPartyMemberSilent(partyMemberName, silenceOn)",
    )?;
    Ok(0)
}

/// VERIFIED: the client always answers true.
fn is_battle_net_login(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(true));
    Ok(1)
}
