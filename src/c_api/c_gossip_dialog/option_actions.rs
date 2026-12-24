//! Requests against the active gossip option list and host-supplied refresh replies.

use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state_mut, create_string};
use crate::lua_api::sim_substates::GossipOption;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};
use std::collections::HashMap;

#[derive(Debug, Default, Clone)]
pub struct GossipOptionActions {
    pub refresh_reply: Option<Vec<GossipOption>>,
    pub confirmations: HashMap<u32, GossipOptionConfirmation>,
    pub requests: Vec<GossipOptionRequest>,
}

impl GossipOptionActions {
    pub(crate) fn reset_dialog(&mut self) {
        self.refresh_reply = None;
        self.confirmations.clear();
    }
}

#[derive(Debug, Clone)]
pub struct GossipOptionConfirmation {
    pub text: String,
    pub cost: u32,
}

#[derive(Debug, Clone)]
pub enum GossipOptionRequest {
    Refresh,
    Select {
        option_id: u32,
        text: Option<String>,
        confirmed: Option<bool>,
    },
}

pub(super) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    // GossipInfoDocumentation.lua declares it on Retail, PTR and Forever only.
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        table_set_rust_fn_static(state, ns, "RefreshOptions", refresh_options)?;
    }
    table_set_rust_fn_static(state, ns, "SelectOption", select_option_by_id)?;
    table_set_rust_fn_static(state, ns, "SelectOptionByIndex", select_option_by_order)
}

fn refresh_options(state: &mut LuaState) -> LuaResult<u32> {
    let refreshed = {
        let mut sim = borrow_state_mut(state)?;
        let dialog = &mut sim.gossip;
        if !dialog.active {
            return Ok(0);
        }
        dialog
            .option_actions
            .requests
            .push(GossipOptionRequest::Refresh);
        if let Some(reply) = dialog.option_actions.refresh_reply.take() {
            dialog.num_options = reply.len() as i32;
            dialog.options = reply;
            true
        } else {
            false
        }
    };
    if refreshed {
        dispatch_event_now(state, "GOSSIP_OPTIONS_REFRESHED", &[])?;
    }
    Ok(0)
}

fn select_option_by_id(state: &mut LuaState) -> LuaResult<u32> {
    select_option(state, |option| option.gossip_option_id)
}

fn select_option_by_order(state: &mut LuaState) -> LuaResult<u32> {
    select_option(state, |option| option.order_index)
}

fn select_option(state: &mut LuaState, key: fn(&GossipOption) -> u32) -> LuaResult<u32> {
    let input = u32::from_stack(state, 1)?;
    let text = Option::<String>::from_stack(state, 2)?;
    let confirmed = Option::<bool>::from_stack(state, 3)?;
    if let Some((id, prompt)) = submit_selection(state, input, key, text, confirmed)? {
        let text = create_string(state, &prompt.text);
        dispatch_event_now(
            state,
            "GOSSIP_CONFIRM",
            &[
                Val::Num(f64::from(id)),
                text,
                Val::Num(f64::from(prompt.cost)),
            ],
        )?;
    }
    Ok(0)
}

/// Record a selection, or give the confirmation the option still needs.
pub(crate) fn submit_selection(
    state: &LuaState,
    input: u32,
    key: fn(&GossipOption) -> u32,
    text: Option<String>,
    confirmed: Option<bool>,
) -> LuaResult<Option<(u32, GossipOptionConfirmation)>> {
    let mut sim = borrow_state_mut(state)?;
    let dialog = &mut sim.gossip;
    if !dialog.active {
        return Ok(None);
    }
    let Some(option) = dialog.options.iter().find(|option| key(option) == input) else {
        return Ok(None);
    };
    let option_id = option.gossip_option_id;
    let actions = &mut dialog.option_actions;
    if confirmed != Some(true)
        && let Some(prompt) = actions.confirmations.get(&option_id)
    {
        return Ok(Some((option_id, prompt.clone())));
    }
    actions.requests.push(GossipOptionRequest::Select {
        option_id,
        text,
        confirmed,
    });
    Ok(None)
}
