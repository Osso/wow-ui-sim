//! Roster actions of the neighborhood bulletin board.
//!
//! Evidence: clean-room answer 577. The calls read their arguments, need the open board and
//! only send a request; the reply changes the roster.

use super::service_requests::{HousingRequest, Reply, interaction_is_open, request_reply, send};
use crate::c_api::c_player_interaction_manager::clear_interaction_type;
use crate::c_api::helpers::ensure_namespace;
use crate::c_api::scenario_observations::bulletin::RESIDENT_MANAGER;
use crate::c_api::scenario_observations::bulletin::RESIDENT_OWNER;
use crate::c_api::scenario_observations::bulletin::RESIDENT_PLAIN;
use crate::lua_api::globals::unit_misc::existing_guid_for_unit;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn};
pub(super) use sim_base::c_api::c_housing::neighborhood_roster::RosterChange;

/// `Enum.PlayerInteractionType.HousingBulletinBoard`.
const BULLETIN_BOARD: i32 = 72;

pub fn register(state: &mut LuaState) -> LuaResult<()> {
    let functions: &[(&str, RustFn)] = &[
        ("TryEvictPlayer", evict),
        ("PromoteToManager", promote),
        ("DemoteToResident", demote),
        ("TransferNeighborhoodOwnership", transfer_ownership),
        ("OnBulletinBoardClosed", close_board),
    ];
    let namespace = ensure_namespace(state, "C_HousingNeighborhood")?;
    for &(name, function) in functions {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

fn submit(state: &mut LuaState, request: HousingRequest, change: RosterChange) -> LuaResult<u32> {
    if !interaction_is_open(state, BULLETIN_BOARD)? {
        return Ok(0);
    }
    send(state, request)?;
    request_reply(state, Reply::Roster(change))
}

/// VERIFIED: a GUID of another kind becomes an empty one, without an error.
fn player_argument(state: &LuaState) -> LuaResult<String> {
    let guid = String::from_stack(state, 1)?;
    Ok(if guid.starts_with("Player-") {
        guid
    } else {
        String::new()
    })
}

fn evict(state: &mut LuaState) -> LuaResult<u32> {
    let plot = i32::from_stack(state, 1)?;
    submit(
        state,
        HousingRequest::EvictPlayer(plot),
        RosterChange::Evict(plot),
    )
}

fn promote(state: &mut LuaState) -> LuaResult<u32> {
    let player = player_argument(state)?;
    let change = RosterChange::SetType(player.clone(), RESIDENT_MANAGER);
    submit(state, HousingRequest::PromoteToManager(player), change)
}

fn demote(state: &mut LuaState) -> LuaResult<u32> {
    let player = player_argument(state)?;
    let change = RosterChange::SetType(player.clone(), RESIDENT_PLAIN);
    submit(state, HousingRequest::DemoteToResident(player), change)
}

fn transfer_ownership(state: &mut LuaState) -> LuaResult<u32> {
    let player = player_argument(state)?;
    let change = RosterChange::TransferOwnership(player.clone());
    submit(state, HousingRequest::TransferOwnership(player), change)
}

fn close_board(state: &mut LuaState) -> LuaResult<u32> {
    clear_interaction_type(state, BULLETIN_BOARD)?;
    Ok(0)
}

/// Keeps the authority of the current player equal to the type of its own roster row.
pub fn follow_own_type(state: &mut LuaState, player: &str, resident_type: i32) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    if existing_guid_for_unit(&sim, "player").as_deref() != Some(player) {
        return Ok(());
    }
    sim.housing.neighborhood_manager = resident_type == RESIDENT_MANAGER;
    sim.housing
        .neighborhood
        .set_owner(resident_type == RESIDENT_OWNER);
    Ok(())
}
