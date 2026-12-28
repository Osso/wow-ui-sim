//! Ammo of PTR and Forever: `C_PaperDollInfo.AmmoNeeded` and inventory slot 0.
//! See `docs/specs/ammo-slot.md`.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::SimState;
use crate::lua_api::methods::borrow_state;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const AMMO_SLOT: i32 = 0;

/// The item that the player uses as ammo, with the number of pieces that the player carries.
#[derive(Clone, Copy)]
pub(crate) struct Ammo {
    pub item_id: u32,
    pub count: i64,
}

/// How an inventory item query sees slot 0 of the player.
pub(crate) enum AmmoQuery {
    /// Without rule 177 the client rejects the slot, and the query returns no values.
    Rejected,
    Accepted(Option<Ammo>),
}

/// Slot 0 on the clients that keep ammo outside the worn items. The others store it with the worn items.
pub(crate) fn is_ammo_slot(slot: i32) -> bool {
    slot == AMMO_SLOT && matches!(ACTIVE, ClientProfile::Ptr | ClientProfile::WowForever)
}

fn is_enabled(sim: &SimState) -> bool {
    sim.game_rules.fixed_rule_value(177, "EnableAmmoSystem") != 0
}

/// `None` leaves the query to the other slots and units, and to the clients without rule 177.
pub(crate) fn query(sim: &SimState, unit: &str, slot: i32) -> Option<AmmoQuery> {
    if !is_ammo_slot(slot) {
        return None;
    }
    if !is_enabled(sim) {
        return Some(AmmoQuery::Rejected);
    }
    let ammo = sim.player.ammo_item_id.map(|item_id| Ammo {
        item_id,
        count: super::item_count::carried_count(sim, item_id),
    });
    (unit == "player").then_some(AmmoQuery::Accepted(ammo))
}

/// The ammo item that slot 0 shows as texture and tooltip.
pub(crate) fn shown_item(sim: &SimState, unit: &str, slot: i32) -> Option<u32> {
    match query(sim, unit, slot)? {
        AmmoQuery::Accepted(Some(ammo)) if ammo.count != 0 => Some(ammo.item_id),
        _ => None,
    }
}

pub(super) fn ammo_needed(state: &mut LuaState) -> LuaResult<u32> {
    let needed = is_enabled(&*borrow_state(state)?);
    state.push(Val::Bool(needed));
    Ok(1)
}
