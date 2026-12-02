//! LFG role check in progress (`GetLFGRoleUpdate`, Retail secure publication
//! `data/secure-publication/retail-12-1-5-70688.csv`).
//!
//! Returns `inProgress, slots, members, category, lfgID, isBattleground`, the
//! order read by `LFGUtilShared.lua` `GetLFGMode` and `QueueStatusFrame.lua`.
//! `A_Admin.SetLFGRoleCheck(info)` starts a role check and
//! `A_Admin.ClearLFGRoleCheck()` ends it. INFERRED R88g9 (native evidence
//! pending): without a role check the result is `false, 0, 0, 0, 0, false`,
//! the tuple the simulator reported before this model.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LfgRoleCheck {
    pub slots: i32,
    pub members: i32,
    pub category: i32,
    pub lfg_id: i32,
    pub is_battleground: bool,
    pub activity_id: Option<u32>,
    pub max_level: Option<u32>,
    pub is_level_reduced: bool,
    pub available_roles: u8,
    pub alert_roles: u8,
    pub slot_dungeons: Vec<[u32; 3]>,
}

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::Ptr) {
        LuaApiMut::register_function(lua, "GetLFGRoleUpdate", get_lfg_role_update)?;
    }
    if ACTIVE == ClientProfile::Retail {
        LuaApiMut::register_function(
            lua,
            "GetLFGInviteRoleAvailability",
            invite_role_availability,
        )?;
        LuaApiMut::register_function(lua, "GetLFGRoleUpdateSlot", get_role_update_slot)?;
        LuaApiMut::register_function(lua, "CompleteLFGRoleCheck", complete_lfg_role_check)?;
        #[cfg(feature = "client-retail")]
        super::lfg_ready_check::register(lua)?;
    }
    crate::c_api::lfg_role_check::register(lua.state_mut())
}

// INFERRED (R88h147): the local reply consumes an active check once. It does
// not create a queue result or imply that the server accepted the selected roles.
fn complete_lfg_role_check(state: &mut LuaState) -> LuaResult<u32> {
    let accepted = bool::from_stack(state, 1)?;
    let completed = {
        let mut sim = borrow_state_mut(state)?;
        let active = sim.lfg_role_check.take().is_some();
        if active {
            sim.lfg_role_check_response = Some(accepted);
        }
        active
    };
    state.push(Val::Bool(completed));
    Ok(1)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    #[cfg(feature = "client-retail")]
    let builder = super::lfg_ready_check::register_admin(builder)?;
    builder
        .set_function("SetLFGRoleCheck", set_lfg_role_check)?
        .set_function("SetLFGRoleCheckAvailability", set_role_availability)?
        .set_function("SetLFGRoleCheckSlots", set_role_check_slots)?
        .set_function("ClearLFGRoleCheck", |state| {
            borrow_state_mut(state)?.lfg_role_check = None;
            Ok(0)
        })
}

fn invite_role_availability(state: &mut LuaState) -> LuaResult<u32> {
    // INFERRED: LFDFrame.xml:44,57,69 uses one-based role IDs; the consumer
    // uses separate unlocked and warning results (LFDFrame.lua:743–754).
    let id = u32::from_stack(state, 1)?;
    let bit = 1u8.checked_shl(id.saturating_sub(1)).unwrap_or(0);
    let (unlocked, alert) = borrow_state(state)?
        .lfg_role_check
        .as_ref()
        .map(|check| {
            (
                id > 0 && check.available_roles & bit != 0,
                check.alert_roles & bit != 0,
            )
        })
        .unwrap_or_default();
    state.push(Val::Bool(unlocked));
    state.push(Val::Bool(alert));
    Ok(2)
}

fn set_role_availability(state: &mut LuaState) -> LuaResult<u32> {
    let available = u8::try_from(u32::from_stack(state, 1)?)
        .map_err(|_| runtime_error("invalid available role mask"))?;
    let alerts = u8::try_from(u32::from_stack(state, 2)?)
        .map_err(|_| runtime_error("invalid warning role mask"))?;
    let mut sim = borrow_state_mut(state)?;
    let check = sim
        .lfg_role_check
        .as_mut()
        .ok_or_else(|| runtime_error("no active role check"))?;
    check.available_roles = available;
    check.alert_roles = alerts;
    Ok(0)
}

fn get_role_update_slot(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)?;
    let slots = {
        let sim = borrow_state(state)?;
        sim.lfg_role_check.as_ref().and_then(|check| {
            let offset = usize::try_from(index.checked_sub(1)?).ok()?;
            check.slot_dungeons.get(offset).copied()
        })
    };
    // INFERRED: unsupplied slot identity is unknown. Zero does not name a
    // dungeon in the modeled restrictions catalogue.
    for value in slots.unwrap_or_default() {
        state.push(Val::Num(f64::from(value)));
    }
    Ok(3)
}

fn set_role_check_slots(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let rows: Vec<[u32; 3]> = serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("invalid role-check slot list: {error}")))?;
    let mut sim = borrow_state_mut(state)?;
    let check = sim
        .lfg_role_check
        .as_mut()
        .ok_or_else(|| runtime_error("no active role check"))?;
    if rows.len() != check.slots as usize {
        return Err(runtime_error(
            "role-check slot list length must match slots",
        ));
    }
    check.slot_dungeons = rows;
    Ok(0)
}

fn get_lfg_role_update(state: &mut LuaState) -> LuaResult<u32> {
    let check = borrow_state(state)?.lfg_role_check.clone();
    let in_progress = check.is_some();
    let check = check.unwrap_or_default();
    state.push(Val::Bool(in_progress));
    for value in [check.slots, check.members, check.category, check.lfg_id] {
        state.push(Val::Num(f64::from(value)));
    }
    state.push(Val::Bool(check.is_battleground));
    Ok(6)
}

fn set_lfg_role_check(state: &mut LuaState) -> LuaResult<u32> {
    let category = i32::from_stack(state, 1)?;
    let lfg_id = i32::from_stack(state, 2)?;
    let slots = i32::from_stack(state, 3)?;
    let members = i32::from_stack(state, 4)?;
    let is_battleground = bool::from_stack(state, 5)?;
    let activity_id = Option::<u32>::from_stack(state, 6)?;
    let max_level = Option::<u32>::from_stack(state, 7)?;
    let is_level_reduced = Option::<bool>::from_stack(state, 8)?.unwrap_or(false);
    if category < 1 || lfg_id < 0 || slots < 0 || members < 0 {
        return Err(runtime_error(
            "A_Admin.SetLFGRoleCheck: expected category >= 1 and non-negative lfgID, slots, members",
        ));
    }
    borrow_state_mut(state)?.lfg_role_check = Some(LfgRoleCheck {
        slots,
        members,
        category,
        lfg_id,
        is_battleground,
        activity_id,
        max_level,
        is_level_reduced,
        available_roles: 0b111,
        ..LfgRoleCheck::default()
    });
    Ok(0)
}
