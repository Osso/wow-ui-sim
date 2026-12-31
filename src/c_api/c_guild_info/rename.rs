use super::GuildRenameStatus;
use crate::c_api::global_val;
use crate::lua_api::globals::guild_probes::player_leads_guild;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, table_get_static};
use crate::lua_api::state::SimState;
use crate::lua_api::timer_layout::defer_rust_event;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    // GuildInfoDocumentation.lua: Retail 277/293, Forever 301/326.
    table_set_rust_fn_static(state, namespace, "RequestRenameNameCheck", check_name)?;
    table_set_rust_fn_static(state, namespace, "RequestGuildRename", submit_rename)?;
    // Forever GuildInfoDocumentation.lua:312; Retail declaration also present.
    table_set_rust_fn_static(state, namespace, "RequestGuildRenameRefund", refund_rename)?;
    let global = state.global;
    table_set_rust_fn_static(state, global, "GetGuildRenameRequired", rename_required)?;
    table_set_rust_fn_static(
        state,
        global,
        "SubmitRequiredGuildRename",
        submit_required_rename,
    )
}

/// VERIFIED (R88h151): the client holds one bit for it, which starts clear.
fn rename_required(state: &mut LuaState) -> LuaResult<u32> {
    let required = borrow_state(state)?.world.guild_rename_required;
    state.push(Val::Bool(required));
    Ok(1)
}

pub(crate) fn admin_set_rename_required(state: &mut LuaState) -> LuaResult<u32> {
    let required = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.world.guild_rename_required = required;
    dispatch_event_now(state, "GUILD_RENAME_REQUIRED", &[Val::Bool(required)])?;
    Ok(0)
}

/// `SubmitRequiredGuildRename(name)`: the guild master gives a guild with a refused name a new one.
/// INFERRED: the server takes a valid name, clears the requirement and answers after the call; a
/// call without the requirement or by another member does nothing.
fn submit_required_rename(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let leads = player_leads_guild(state)?;
    let renamed = {
        let mut sim = borrow_state_mut(state)?;
        if !leads || !sim.world.guild_rename_required {
            return Ok(0);
        }
        let valid = check_candidate(&sim, &name).is_ok();
        if valid {
            sim.world.guild_name = Some(name);
            sim.world.guild_rename_required = false;
        }
        valid
    };
    defer_rust_event(
        state,
        if renamed {
            announce_new_name
        } else {
            refuse_new_name
        },
        "REQUIRED_GUILD_RENAME_RESULT",
    )?;
    Ok(0)
}

fn announce_new_name(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_event_now(state, "REQUIRED_GUILD_RENAME_RESULT", &[Val::Bool(true)])?;
    Ok(0)
}

fn refuse_new_name(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_event_now(state, "REQUIRED_GUILD_RENAME_RESULT", &[Val::Bool(false)])?;
    Ok(0)
}

fn check_name(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let outcome = {
        let mut sim = borrow_state_mut(state)?;
        let result = check_candidate(&sim, &name);
        sim.guild_rename_checked_name = result.is_ok().then(|| name.clone());
        result
    };
    notify_rename(state, "GUILD_RENAME_NAME_CHECK", &name, outcome)
}

fn submit_rename(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let outcome = settle_rename(&mut *borrow_state_mut(state)?, &name);
    notify_rename(state, "REQUESTED_GUILD_RENAME_RESULT", &name, outcome)
}

fn check_candidate(sim: &SimState, name: &str) -> Result<(), &'static str> {
    let current_name = sim.world.guild_name.as_deref().ok_or("NotInGuild")?;
    if name.trim().is_empty() || name.chars().any(char::is_control) || name.contains('|') {
        return Err("NameInvalid");
    }
    if current_name.eq_ignore_ascii_case(name) {
        return Err("NameAlreadyExists");
    }
    Ok(())
}

fn authorize_purchase(status: &GuildRenameStatus, now: f64) -> Result<(), &'static str> {
    if !status.is_name_change_enabled
        || !status.rename_price.is_finite()
        || status.rename_price < 0.0
    {
        return Err("UnknownError");
    }
    if !status.is_player_guild_master {
        return Err("NoPermisson");
    }
    if status.next_rename_time > now {
        return Err("InCooldown");
    }
    if !status.current_guild_money.is_finite() || status.current_guild_money < status.rename_price {
        return Err("NotEnoughMoney");
    }
    Ok(())
}

fn settle_rename(sim: &mut SimState, name: &str) -> Result<(), &'static str> {
    check_candidate(sim, name)?;
    if sim.guild_rename_checked_name.as_deref() != Some(name) {
        return Err("NameInvalid");
    }
    let now = sim.clock_elapsed().as_secs_f64();
    let status = sim.guild_rename_status.as_mut().ok_or("UnknownError")?;
    authorize_purchase(status, now)?;
    status.current_guild_money -= status.rename_price;
    sim.guild_rename_checked_name = None;
    sim.world.guild_name = Some(name.to_owned());
    Ok(())
}

fn notify_rename(
    state: &mut LuaState,
    event: &'static str,
    name: &str,
    outcome: Result<(), &'static str>,
) -> LuaResult<u32> {
    let enums = global_val(state, "Enum");
    let status_enum = table_get_static(state, enums, "GuildErrorType");
    let code = table_get_static(state, status_enum, outcome.err().unwrap_or("Success"));
    if !matches!(code, Val::Num(_)) {
        return Err(runtime_error(
            "Guild rename requires the documented GuildErrorType enum",
        ));
    }
    let name = create_string(state, name);
    state.push(name);
    let dispatched = dispatch_event_now(state, event, &[name, code]);
    state.pop();
    dispatched?;
    Ok(0)
}

fn refund_rename(state: &mut LuaState) -> LuaResult<u32> {
    let (name, outcome) = {
        let mut sim = borrow_state_mut(state)?;
        let outcome = settle_refund(&mut sim);
        (sim.world.guild_name.clone().unwrap_or_default(), outcome)
    };
    notify_rename(state, "GUILD_RENAME_REFUND_RESULT", &name, outcome)
}

// INFERRED: supplied refund window, previous name and refund amount authorize one reversal.
fn settle_refund(sim: &mut SimState) -> Result<(), &'static str> {
    if sim.world.guild_name.is_none() {
        return Err("NotInGuild");
    }
    let now = sim.clock_elapsed().as_secs_f64();
    let status = sim.guild_rename_status.as_mut().ok_or("UnknownError")?;
    if !status.is_player_guild_master {
        return Err("NoPermisson");
    }
    if status.refund_eligible_end_time <= now || status.old_guild_name.is_empty() {
        return Err("UnknownError");
    }
    let balance = status.current_guild_money + status.refund_amount;
    if !balance.is_finite() || status.refund_amount < 0.0 {
        return Err("UnknownError");
    }
    sim.world.guild_name = Some(std::mem::take(&mut status.old_guild_name));
    status.current_guild_money = balance;
    status.refund_eligible_end_time = 0.0;
    status.refund_amount = 0.0;
    sim.guild_rename_checked_name = None;
    Ok(())
}
