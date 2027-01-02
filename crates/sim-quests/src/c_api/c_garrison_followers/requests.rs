//! Requests that change a follower. The simulated server answers at once.
//!
//! The rate limits of the native requests are not modeled: their values are unknown.

use super::identity::{id_argument, id_text, owned, read_id_text};
use super::model::{FollowerRow, OwnedFollower};
use super::reads::{ACTIVATION_COST, activations_left, building_ability, text_or_number, today};
use crate::c_api::garrison_values::pay;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val};
use sim_base::lua_api::globals::real::usage_errors::usage_error;

pub(super) const CALLS: &[(&str, RustFn)] = &[
    ("AssignFollowerToBuilding", assign_to_building),
    ("RemoveFollowerFromBuilding", remove_from_building),
    ("RenameFollower", rename),
    ("RemoveFollower", remove),
    ("SetFollowerFavorite", set_favorite),
    ("SetFollowerInactive", set_inactive),
];

pub(in crate::c_api) fn list_changed(state: &mut LuaState, follower_type: u32) -> LuaResult<()> {
    let args = [Val::Num(f64::from(follower_type))];
    dispatch_event_now(state, "GARRISON_FOLLOWER_LIST_UPDATE", &args)
}

/// Tells the player about a new follower.
pub(super) fn announce_new(
    state: &mut LuaState,
    of: FollowerRow,
    follower: &OwnedFollower,
) -> LuaResult<()> {
    let follower_type = of.row.follower_type;
    let class = of.class_name().unwrap_or_default();
    let args = [
        create_string(state, &id_text(follower.db_id)),
        create_string(state, &follower.name(of)),
        create_string(state, class),
        Val::Num(f64::from(follower.level)),
        Val::Num(f64::from(follower.quality)),
        Val::Bool(false),
        create_string(state, &of.side.texture_kit),
        Val::Num(f64::from(follower_type)),
    ];
    dispatch_event_now(state, "GARRISON_FOLLOWER_ADDED", &args)?;
    list_changed(state, follower_type)
}

pub(in crate::c_api) fn change(
    state: &LuaState,
    db_id: u64,
    change: impl FnOnce(&mut OwnedFollower),
) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    if let Some(follower) = sim.garrison_followers.find_mut(db_id) {
        change(follower);
    }
    Ok(())
}

pub(in crate::c_api) fn give_xp(
    state: &mut LuaState,
    of: FollowerRow,
    follower: &OwnedFollower,
    xp: u32,
) -> LuaResult<()> {
    change(state, follower.db_id, |own| own.gain_xp(of, xp))?;
    let number = |value: u32| Val::Num(f64::from(value));
    let args = [
        number(of.row.follower_type),
        create_string(state, &id_text(follower.db_id)),
        number(xp),
        number(follower.xp),
        number(follower.level),
        number(follower.quality),
    ];
    dispatch_event_now(state, "GARRISON_FOLLOWER_XP_CHANGED", &args)
}

pub(in crate::c_api) fn set_durability(
    state: &mut LuaState,
    of: FollowerRow,
    follower: &OwnedFollower,
    durability: u32,
) -> LuaResult<()> {
    change(state, follower.db_id, |own| own.durability = durability)?;
    let args = [
        Val::Num(f64::from(of.row.follower_type)),
        create_string(state, &id_text(follower.db_id)),
        Val::Num(f64::from(durability)),
    ];
    dispatch_event_now(state, "GARRISON_FOLLOWER_DURABILITY_CHANGED", &args)
}

/// INFERRED: the follower must have the ability of the building and nothing else to do; it takes
/// the place of the one that works there.
fn assign_to_building(state: &mut LuaState) -> LuaResult<u32> {
    let plot = u32::from_stack(state, 1)?;
    let Some((of, follower)) = owned(state, id_argument(state, 2)?)? else {
        return Ok(0);
    };
    let is_free = !follower.is_inactive && follower.mission.is_none();
    let ability = building_ability(state, plot)?;
    if !is_free || !ability.is_some_and(|id| follower.abilities.contains(&id)) {
        return Ok(0);
    }
    clear_plot(state, plot)?;
    change(state, follower.db_id, |own| own.plot_id = Some(plot))?;
    building_changed(state, plot, of.row.follower_type)
}

fn clear_plot(state: &LuaState, plot: u32) -> LuaResult<bool> {
    let mut sim = borrow_state_mut(state)?;
    let mut owned = sim.garrison_followers.owned.iter_mut();
    let worker = owned.find(|follower| follower.plot_id == Some(plot));
    Ok(worker.is_some_and(|follower| follower.plot_id.take().is_some()))
}

fn remove_from_building(state: &mut LuaState) -> LuaResult<u32> {
    const GARRISON_FOLLOWER: u32 = 1;
    let plot = u32::from_stack(state, 1)?;
    if clear_plot(state, plot)? {
        return building_changed(state, plot, GARRISON_FOLLOWER);
    }
    Ok(0)
}

fn building_changed(state: &mut LuaState, plot: u32, follower_type: u32) -> LuaResult<u32> {
    let building = borrow_state(state)?
        .garrison_landing_page
        .building_on_plot(plot);
    if let Some(building) = building {
        let args = [building, plot].map(|id| Val::Num(f64::from(id)));
        dispatch_event_now(state, "GARRISON_BUILDING_UPDATE", &args)?;
    }
    list_changed(state, follower_type)?;
    Ok(0)
}

/// An empty name gives the first name back.
fn rename(state: &mut LuaState) -> LuaResult<u32> {
    let id = id_argument(state, 1)?;
    let name = text_or_number(state, 2)?;
    let Some((of, _)) = owned(state, id)? else {
        return Ok(0);
    };
    let name = Some(name).filter(|name| !name.is_empty());
    change(state, id, |own| own.custom_name = name)?;
    list_changed(state, of.row.follower_type)?;
    Ok(0)
}

/// The stock shipyard gives the ID text, which Lua converts to the same number.
fn numeric_id(state: &LuaState) -> LuaResult<u64> {
    match stack_val(state, 1) {
        Val::Num(number) => Ok(number as u64),
        _ => String::from_stack(state, 1).map(|text| read_id_text(&text)),
    }
}

/// INFERRED: a follower on a mission stays.
fn remove(state: &mut LuaState) -> LuaResult<u32> {
    let id = numeric_id(state)?;
    let Some((of, follower)) = owned(state, id)? else {
        return Ok(0);
    };
    if follower.mission.is_some() {
        return Ok(0);
    }
    borrow_state_mut(state)?.garrison_followers.remove(id);
    let follower_type = of.row.follower_type;
    let args = [Val::Num(f64::from(follower_type))];
    dispatch_event_now(state, "GARRISON_FOLLOWER_REMOVED", &args)?;
    list_changed(state, follower_type)?;
    Ok(0)
}

/// VERIFIED (answer 523-A): the client refuses each valid ID text and finds no follower for any
/// other text, so this call never changes a follower.
fn set_favorite(state: &mut LuaState) -> LuaResult<u32> {
    if id_argument(state, 1)? != 0 {
        let usage = "Usage: C_Garrison.SetFollowerFavorite(followerID, favorite)";
        return Err(usage_error(state, 1, usage));
    }
    Ok(0)
}

fn set_inactive(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: C_Garrison.SetFollowerInactive(followerID, inactive)";
    let id = id_argument(state, 1)?;
    if id == 0 {
        return Err(usage_error(state, 1, usage));
    }
    let Some((of, follower)) = owned(state, id)? else {
        return Ok(0);
    };
    let Val::Bool(inactive) = stack_val(state, 2) else {
        return Err(usage_error(state, 2, usage));
    };
    let is_busy = follower.mission.is_some() || follower.plot_id.is_some();
    if inactive == follower.is_inactive || is_busy {
        return Ok(0);
    }
    if !inactive && !pay_activation(state, of.row.garrison_type)? {
        return Ok(0);
    }
    change(state, id, |own| own.is_inactive = inactive)?;
    list_changed(state, of.row.follower_type)?;
    Ok(0)
}

/// INFERRED: an activation needs a use of the day and the price; putting a follower aside is free.
fn pay_activation(state: &mut LuaState, garrison_type: u32) -> LuaResult<bool> {
    if activations_left(state, garrison_type)? == 0 {
        return Ok(false);
    }
    if !pay(state, ACTIVATION_COST, &[])? {
        return Ok(false);
    }
    let mut sim = borrow_state_mut(state)?;
    let days = &mut sim.garrison_followers.activation_days;
    days.insert(garrison_type, today());
    Ok(true)
}
