//! INFERRED: active NPC dialog counts and per-dialog presentation.
//! GossipInfoDocumentation.lua:15,42,51 and the quest counts at :91,100 (Retail,
//! PTR, Forever) or :89,98 (Mists, Era, Anniversary). Wrath has its own globals.

use super::helpers::ensure_namespace;
use crate::client_profile::ACTIVE;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

mod option_actions;
#[cfg(feature = "client-wrath")]
pub(crate) use option_actions::submit_selection;
pub use option_actions::{GossipOptionActions, GossipOptionConfirmation, GossipOptionRequest};

#[derive(Debug, Clone, Default)]
pub struct GossipPresentation {
    pub force: bool,
    pub custom_description: Option<String>,
    pub completed_description: Option<String>,
}

const ENABLED: bool = ACTIVE.ships_api_documentation();

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !ENABLED {
        return Ok(());
    }
    let ns = ensure_namespace(state, "C_GossipInfo")?;
    table_set_rust_fn_static(state, ns, "ForceGossip", force_gossip)?;
    table_set_rust_fn_static(
        state,
        ns,
        "GetCustomGossipDescriptionString",
        custom_description,
    )?;
    table_set_rust_fn_static(
        state,
        ns,
        "GetCompletedOptionDescriptionString",
        completed_description,
    )?;
    table_set_rust_fn_static(state, ns, "GetNumActiveQuests", active_count)?;
    table_set_rust_fn_static(state, ns, "GetNumAvailableQuests", available_count)?;
    option_actions::register(state, ns)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    if !ENABLED {
        return Ok(builder);
    }
    builder.set_function("SetGossipDialogPresentation", set_presentation)
}

fn set_presentation(state: &mut LuaState) -> LuaResult<u32> {
    let presentation = GossipPresentation {
        force: bool::from_stack(state, 1)?,
        custom_description: Option::<String>::from_stack(state, 2)?,
        completed_description: Option::<String>::from_stack(state, 3)?,
    };
    borrow_state_mut(state)?.gossip.presentation = presentation;
    Ok(0)
}

fn force_gossip(state: &mut LuaState) -> LuaResult<u32> {
    let force = borrow_state(state)?.gossip.presentation.force;
    state.push(Val::Bool(force));
    Ok(1)
}

fn custom_description(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?
        .gossip
        .presentation
        .custom_description
        .clone();
    push_description(state, value)
}

fn completed_description(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?
        .gossip
        .presentation
        .completed_description
        .clone();
    push_description(state, value)
}

fn push_description(state: &mut LuaState, description: Option<String>) -> LuaResult<u32> {
    let value = description.map_or(Val::Nil, |text| create_string(state, &text));
    state.push(value);
    Ok(1)
}

fn active_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.gossip.active_quests.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn available_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.gossip.available_quests.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}
