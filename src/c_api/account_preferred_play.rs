//! The preferred language and data center of the account (clean-room 548, read on Forever).

use super::helpers::register_methods;
use crate::c_api::number_argument::{NumberKind, checked_number};
use crate::client_profile::ACTIVE;
use crate::lua_api::globals::real::stdlib_arguments::usage_error;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const SET_USAGE: &str = "Usage: local startedSuccessfully = C_AccountServices.SetPreferredPlaySettings([preferredLocaleID, preferredDatacenterLocalityID])";

#[derive(Debug, Default)]
pub struct AccountPreferredPlay {
    /// The client can send requests. Without it the calls answer `false`.
    pub ready: bool,
    settings: Settings,
    /// Language and data center ids of the sent changes.
    pub sent_changes: Vec<(u32, u32)>,
}

/// The cached reply of the server.
#[derive(Debug, Default, Clone, Copy)]
struct Settings {
    loaded: bool,
    locale: u32,
    datacenter: u32,
    locale_changed: f64,
    datacenter_changed: f64,
    cooldown_days: u32,
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !ACTIVE.shares_retail_12_api() {
        return Ok(());
    }
    register_methods(
        state,
        "C_AccountServices",
        &[
            ("GetPreferredPlaySettings", read),
            ("RequestPreferredPlaySettings", request),
            ("SetPreferredPlaySettings", send_change),
        ],
    )
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetPreferredPlayReady", supply_ready)?
        .set_function("ReceivePreferredPlaySettings", receive)
}

fn supply_ready(state: &mut LuaState) -> LuaResult<u32> {
    let ready = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.account_preferred_play.ready = ready;
    Ok(0)
}

/// The server reply: `(success, locale, datacenter, localeChanged, datacenterChanged, cooldownDays)`.
/// A reply without success keeps an earlier success in the cache, but the event tells the reply.
fn receive(state: &mut LuaState) -> LuaResult<u32> {
    let success = bool::from_stack(state, 1)?;
    let reply = Settings {
        loaded: success || borrow_state(state)?.account_preferred_play.settings.loaded,
        locale: u32::from_stack(state, 2)?,
        datacenter: u32::from_stack(state, 3)?,
        locale_changed: f64::from_stack(state, 4)?,
        datacenter_changed: f64::from_stack(state, 5)?,
        cooldown_days: u32::from_stack(state, 6)?,
    };
    borrow_state_mut(state)?.account_preferred_play.settings = reply;
    let payload = [
        Val::Bool(success),
        Val::Num(reply.locale.into()),
        Val::Num(reply.datacenter.into()),
        Val::Num(reply.locale_changed),
        Val::Num(reply.datacenter_changed),
    ];
    dispatch_event_now(state, "PREFERRED_PLAY_SETTINGS_UPDATED", &payload)?;
    Ok(0)
}

fn read(state: &mut LuaState) -> LuaResult<u32> {
    let settings = borrow_state(state)?.account_preferred_play.settings;
    state.push(Val::Bool(settings.loaded));
    state.push(Val::Num(settings.locale.into()));
    state.push(Val::Num(settings.datacenter.into()));
    state.push(Val::Num(settings.locale_changed));
    state.push(Val::Num(settings.datacenter_changed));
    state.push(Val::Num(settings.cooldown_days.into()));
    Ok(6)
}

fn request(state: &mut LuaState) -> LuaResult<u32> {
    let ready = borrow_state(state)?.account_preferred_play.ready;
    state.push(Val::Bool(ready));
    Ok(1)
}

/// Only asks the server; the settings change with its reply.
fn send_change(state: &mut LuaState) -> LuaResult<u32> {
    let change = (optional_id(state, 1)?, optional_id(state, 2)?);
    let ready = {
        let mut sim = borrow_state_mut(state)?;
        let account = &mut sim.account_preferred_play;
        if account.ready {
            account.sent_changes.push(change);
        }
        account.ready
    };
    state.push(Val::Bool(ready));
    Ok(1)
}

fn optional_id(state: &LuaState, index: i32) -> LuaResult<u32> {
    let value = stack_val(state, index);
    if value.is_nil() {
        return Ok(0);
    }
    checked_number(state, value, NumberKind::Uint32, SET_USAGE)
        .map(|number| number as u32)
        .map_err(|reason| usage_error(state, index, &reason))
}
