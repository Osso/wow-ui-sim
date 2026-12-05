//! Host observations for server channel metadata and local joined-channel rulesets.
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};
use std::collections::HashMap;

// VERIFIED: ChatConstantsDocumentation.lua:28 declares None = 0.
const NO_RULESET: i32 = 0;

#[derive(Debug, Default, Clone)]
pub(crate) struct ChannelObservations {
    server_rulesets: HashMap<u32, i32>,
    local_rulesets: HashMap<String, i32>,
    shortcuts: HashMap<u32, String>,
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    general_channel_id: Option<u32>,
}

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "GetChannelShortcutForChannelID", shortcut)?;
    table_set_rust_fn_static(state, namespace, "GetChannelRuleset", local_ruleset)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetChannelRulesetForChannelID",
        server_ruleset,
    )
}

fn server_ruleset(state: &mut LuaState) -> LuaResult<u32> {
    let id = match stack_val(state, 1) {
        Val::Num(id) => id as u32,
        _ => 0,
    };
    let ruleset = borrow_state(state)?
        .chat_channel_observations
        .server_rulesets
        .get(&id)
        .copied()
        .unwrap_or(NO_RULESET);
    state.push(Val::Num(ruleset.into()));
    Ok(1)
}

fn local_ruleset(state: &mut LuaState) -> LuaResult<u32> {
    let index = match stack_val(state, 1) {
        Val::Num(index) if index >= 1.0 => Some(index as usize - 1),
        _ => None,
    };
    let ruleset = {
        let sim = borrow_state(state)?;
        index
            .and_then(|index| sim.chat_channels.get(index))
            .and_then(|channel| {
                sim.chat_channel_observations
                    .local_rulesets
                    .get(&channel.name)
            })
            .copied()
            .unwrap_or(NO_RULESET)
    };
    state.push(Val::Num(ruleset.into()));
    Ok(1)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
pub(crate) fn register_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    builder
        .set_function("SetChatChannelRuleset", set_ruleset)?
        .set_function("SetChatChannelShortcut", set_shortcut)?
        .set_function("SetGeneralChannelID", set_general_channel_id)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn set_ruleset(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::methods::borrow_state_mut;
    use crate::lua_bridge::FromStack;
    let id = u32::from_stack(state, 1)?;
    let name = String::from_stack(state, 2)?;
    let ruleset = i32::from_stack(state, 3)?;
    // VERIFIED: ChatConstantsDocumentation.lua:28–36 defines the nine values.
    if id == 0 || name.is_empty() || !(0..=8).contains(&ruleset) {
        return Err(rilua::runtime_error("invalid chat channel observation"));
    }
    let mut sim = borrow_state_mut(state)?;
    let observations = &mut sim.chat_channel_observations;
    observations.server_rulesets.insert(id, ruleset);
    observations.local_rulesets.insert(name, ruleset);
    Ok(0)
}

fn shortcut(state: &mut LuaState) -> LuaResult<u32> {
    let id = match stack_val(state, 1) {
        Val::Num(id) => id as u32,
        _ => 0,
    };
    let text = borrow_state(state)?
        .chat_channel_observations
        .shortcuts
        .get(&id)
        .cloned()
        .unwrap_or_default();
    let text = create_string(state, &text);
    state.push(text);
    Ok(1)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
pub(crate) fn general_channel_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = borrow_state(state)?
        .chat_channel_observations
        .general_channel_id;
    state.push(id.map_or(Val::Nil, |id| Val::Num(id.into())));
    Ok(1)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn set_shortcut(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::methods::borrow_state_mut;
    use crate::lua_bridge::FromStack;
    let id = u32::from_stack(state, 1)?;
    let shortcut = String::from_stack(state, 2)?;
    if id == 0 {
        return Err(rilua::runtime_error(
            "expected a positive server channel ID",
        ));
    }
    borrow_state_mut(state)?
        .chat_channel_observations
        .shortcuts
        .insert(id, shortcut);
    Ok(0)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn set_general_channel_id(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::methods::borrow_state_mut;
    use crate::lua_bridge::FromStack;
    let id = Option::<u32>::from_stack(state, 1)?;
    if id == Some(0) {
        return Err(rilua::runtime_error(
            "expected a positive server channel ID",
        ));
    }
    borrow_state_mut(state)?
        .chat_channel_observations
        .general_channel_id = id;
    Ok(0)
}
