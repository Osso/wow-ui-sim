//! Retail `C_Item.UseItemByName` ordinary path (WM34-B, WM68); the other
//! clients register the same path (INFERRED). `/use <name>` reaches it through
//! the vendor `SecureCmdUseItem`.
//!
//! It never equips a carried item (clean room answer 169). The special-item and early `END_BOUND_TRADEABLE` paths
//! have UNKNOWN conditions.

use super::item_effects::selected_use_spell;
use super::item_equip::find_carried_item;
use super::item_equip::find_root_item;
use crate::c_api::item_location::ItemSlot;
use crate::client_profile::ACTIVE;
use crate::lua_api::globals::state_backed_queries::dispatch_named_game_error;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::SimState;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// A carried item that must be worn: without a use effect nothing happens, and the
/// Classic clients refuse one with a use effect. Returns whether the call ends here.
pub fn ends_carried_use(state: &mut LuaState, item_id: u32) -> LuaResult<bool> {
    let kind = borrow_state(state)?.item_kind(item_id);
    if kind.is_none_or(|kind| kind.inventory_type == 0) {
        return Ok(false);
    }
    if selected_use_spell(item_id).is_none() {
        return Ok(true);
    }
    // Retail skips the check for a trinket. Its conditions for other types are
    // UNKNOWN, so they also go on to the use (INFERRED).
    if ACTIVE.shares_retail_12_api() {
        return Ok(false);
    }
    dispatch_named_game_error(state, "LE_GAME_ERR_MUST_EQUIP_ITEM", "ERR_MUST_EQUIP_ITEM")?;
    Ok(true)
}

/// Player, nonzero ID and metadata gates, then player-root slots before
/// carried bags; the first match wins (WM68).
pub fn find_usable_copy(sim: &SimState, item_id: u32) -> Option<ItemSlot> {
    // The client's own record: the specialization table holds Retail items only.
    let has_metadata = sim.item_kind(item_id).is_some();
    if !sim.player.present || item_id == 0 || !has_metadata {
        return None;
    }
    find_root_item(sim, item_id).or_else(|| find_carried_item(sim, item_id))
}
