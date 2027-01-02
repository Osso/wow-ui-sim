//! Ammo of PTR and Forever: `C_PaperDollInfo.AmmoNeeded` and inventory slot 0.
//! See `docs/specs/ammo-slot.md`.

use super::cursor_hold::held_item;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::SimState;
use crate::lua_api::globals::real::cursor_model::{self, MODE_AMMO};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::CursorInfo;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

const AMMO_SLOT: i32 = 0;
const PROJECTILE_CLASS: u8 = 6;

/// The item that the player uses as ammo, with the number of pieces that the player carries.
#[derive(Clone, Copy)]
pub struct Ammo {
    pub item_id: u32,
    pub count: i64,
}

/// How an inventory item query sees slot 0 of the player.
pub enum AmmoQuery {
    /// Without rule 177 the client rejects the slot, and the query returns no values.
    Rejected,
    Accepted(Option<Ammo>),
}

/// Slot 0 on the clients that keep ammo outside the worn items. The others store it with the worn items.
pub fn is_ammo_slot(slot: i32) -> bool {
    slot == AMMO_SLOT && matches!(ACTIVE, ClientProfile::Ptr | ClientProfile::WowForever)
}

pub fn is_enabled(sim: &SimState) -> bool {
    sim.game_rules.fixed_rule_value(177, "EnableAmmoSystem") != 0
}

/// `None` leaves the query to the other slots and units, and to the clients without rule 177.
pub fn query(sim: &SimState, unit: &str, slot: i32) -> Option<AmmoQuery> {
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
pub fn shown_item(sim: &SimState, unit: &str, slot: i32) -> Option<u32> {
    match query(sim, unit, slot)? {
        AmmoQuery::Accepted(Some(ammo)) if ammo.count != 0 => Some(ammo.item_id),
        _ => None,
    }
}

/// Whether the item can be the ammo of slot 0. Always false without rule 177.
pub fn takes(sim: &SimState, item_id: u32) -> bool {
    is_ammo_slot(AMMO_SLOT)
        && is_enabled(sim)
        && sim
            .item_kind(item_id)
            .is_some_and(|kind| kind.class == PROJECTILE_CLASS)
}

/// The item that the cursor can give to slot 0: a projectile of the player, or the ammo that was picked up there.
pub fn cursor_ammo(sim: &SimState) -> Option<u32> {
    match sim.cursor_item.as_ref()? {
        CursorInfo::VirtualItem { item_id, mode } if *mode == MODE_AMMO => Some(*item_id),
        _ => held_item(sim)
            .map(|item| item.item_id)
            .filter(|&item_id| takes(sim, item_id)),
    }
}

/// Simulator policy: the server accepts the selection at once.
pub fn select(state: &mut LuaState, item_id: Option<u32>) -> LuaResult<()> {
    borrow_state_mut(state)?.player.ammo_item_id = item_id;
    let unit = create_string(state, "player");
    dispatch_event_now(state, "UNIT_INVENTORY_CHANGED", &[unit])
}

/// Select the projectile that the cursor holds. Its stack stays in the bag.
pub fn select_from_cursor(state: &mut LuaState) -> LuaResult<()> {
    let ammo = cursor_ammo(&*borrow_state(state)?);
    if ammo.is_some() {
        cursor_model::clear_and_announce(state)?;
        select(state, ammo)?;
    }
    Ok(())
}

/// `PickupInventoryItem(0)`.
pub fn click(state: &mut LuaState) -> LuaResult<()> {
    let (enabled, cursor_empty, shown) = {
        let sim = borrow_state(state)?;
        let shown = shown_item(&sim, "player", AMMO_SLOT);
        (is_enabled(&sim), sim.cursor_item.is_none(), shown)
    };
    if !enabled {
        return Ok(());
    }
    if !cursor_empty {
        return select_from_cursor(state);
    }
    let Some(item_id) = shown else {
        return Ok(());
    };
    let mode = MODE_AMMO;
    cursor_model::place(state, CursorInfo::VirtualItem { item_id, mode })?;
    cursor_model::legacy_changed(state);
    select(state, None)
}
