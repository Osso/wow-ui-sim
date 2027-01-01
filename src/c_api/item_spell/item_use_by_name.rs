//! Retail `C_Item.UseItemByName` ordinary path (WM34-B, WM68); the other
//! clients register the same path (INFERRED). `/use <name>` reaches it through
//! the vendor `SecureCmdUseItem`.
//!
//! It never equips a carried item (clean room answer 169). The special-item and early `END_BOUND_TRADEABLE` paths
//! have UNKNOWN conditions.

use super::item_effects::selected_use_spell;
use super::item_equip::{find_carried_item, find_root_item, is_locked_at};
use super::item_name_lookup::owned_item_with_name_part;
use super::item_use_confirm::{refuse_item_use, use_item_at};
use crate::c_api::item_location::ItemSlot;
use crate::client_profile::ACTIVE;
use crate::lua_api::globals::combat_verbs::read_unit_argument;
use crate::lua_api::globals::state_backed_queries::dispatch_named_game_error;
use crate::lua_api::methods::{borrow_state, val_to_string};
use crate::lua_api::state::SimState;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn use_item_by_name(state: &mut LuaState) -> LuaResult<u32> {
    let value = crate::lua_bridge::stack_val(state, 1);
    let item = rilua::table_security::unwrap_secret(state, value)?;
    let item_id = super::parse_item_id_key(state, item)
        .ok_or_else(|| rilua::runtime_error("C_Item.UseItemByName: expected itemInfo"))?;
    let unit = read_unit_argument(state, 2);
    use_item_by_id(state, item_id, unit.as_deref())?;
    Ok(0)
}

/// Use the first copy that the player wears or carries.
pub(crate) fn use_item_by_id(
    state: &mut LuaState,
    item_id: u32,
    unit: Option<&str>,
) -> LuaResult<()> {
    // VERIFIED (answer 260, Retail and Mists): the search does not read the lock. A locked first
    // match ends the call before the must-equip check, and no other copy is tried.
    let slot = {
        let sim = borrow_state(state)?;
        find_usable_copy(&sim, item_id).filter(|&slot| !is_locked_at(&sim, slot))
    };
    let Some(slot) = slot else {
        return Ok(());
    };
    if matches!(slot, ItemSlot::Bag(..)) && ends_carried_use(state, item_id)? {
        return Ok(());
    }
    if refuse_item_use(state, slot, "C_Item.UseItemByName")? {
        return Ok(());
    }
    use_item_at(state, slot, unit)
}

/// A carried item that must be worn: without a use effect nothing happens, and the
/// Classic clients refuse one with a use effect. Returns whether the call ends here.
fn ends_carried_use(state: &mut LuaState, item_id: u32) -> LuaResult<bool> {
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

/// The item that `SpellTargetItem` means: an item ID, a link or a part of the name of an item that the player
/// wears or carries (VERIFIED, clean room 541, 8; INFERRED: a worn item counts too). The outer value is `None` for
/// an argument of the wrong kind.
#[cfg(modern_retail_api)]
pub(crate) fn spell_target_item_id(state: &LuaState, value: Val) -> LuaResult<Option<Option<u32>>> {
    let sim = borrow_state(state)?;
    let has = |id: u32| find_usable_copy(&sim, id).is_some();
    let text = match value {
        Val::Num(number) => return Ok(Some(Some(number as i64 as u32).filter(|&id| has(id)))),
        Val::Str(_) => val_to_string(state, value).unwrap_or_default(),
        _ => return Ok(None),
    };
    let id = if text.contains("item:") {
        super::parse_prefixed_id(&text, "item")
    } else if let Ok(number) = text.trim().parse::<f64>() {
        Some(number as i64 as u32)
    } else {
        owned_item_with_name_part(&sim, &text, has)
    };
    Ok(Some(id.filter(|&id| has(id))))
}

/// Player, nonzero ID and metadata gates, then player-root slots before
/// carried bags; the first match wins (WM68).
fn find_usable_copy(sim: &SimState, item_id: u32) -> Option<ItemSlot> {
    // The client's own record: the specialization table holds Retail items only.
    let has_metadata = sim.item_kind(item_id).is_some();
    if !sim.player.present || item_id == 0 || !has_metadata {
        return None;
    }
    find_root_item(sim, item_id).or_else(|| find_carried_item(sim, item_id))
}
