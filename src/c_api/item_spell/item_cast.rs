use super::item_effects::selected_item_spell;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use super::item_effects::selected_use_effect;
use super::item_equip::ensure_identity;
use super::item_equip::missing_requirement;
use crate::c_api::item_location::ItemSlot;
use crate::lua_api::game_data::CastItem;
use crate::lua_api::globals::combat_verbs::cast_item_spell;
use crate::lua_api::globals::state_backed_queries::dispatch_named_game_error;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use rilua::LuaResult;
use rilua::vm::state::LuaState;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use sim_base::c_api::item_spell::item_cast::spell_of;
use sim_items::c_api::item_spell::item_cast::refuse_without_charge;

/// Cast the use spell of the item at the slot. Returns whether the item reached the cast or
/// started the targeting cursor. An item without a use spell ends silently (VERIFIED on Mists, INFERRED
/// on the other clients).
pub(crate) fn submit_item_use(
    state: &mut LuaState,
    slot: ItemSlot,
    unit: Option<&str>,
) -> LuaResult<bool> {
    let Some(item_id) = slot.item_id(&*borrow_state(state)?) else {
        return Ok(false);
    };
    let Some((spell_id, _)) = selected_item_spell(state, item_id)? else {
        return Ok(false);
    };
    let missing = missing_requirement(&*borrow_state(state)?, item_id);
    if let Some(error) = missing {
        // VERIFIED on Retail and Mists (clean room answer 306, A): no cast event.
        dispatch_named_game_error(
            state,
            &format!("LE_GAME_ERR_{error}"),
            &format!("ERR_{error}"),
        )?;
        return Ok(false);
    }
    if refuse_without_charge(state, item_id, slot)? {
        return Ok(false);
    }
    let identity = ensure_identity(&mut *borrow_state_mut(state)?, slot);
    cast_item_spell(state, spell_id, CastItem { item_id, identity }, unit)?;
    Ok(true)
}

/// Cast the use spell of a toy. A toy is in no bag, so the use takes no item.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn cast_toy(state: &mut LuaState, item_id: u32) -> LuaResult<()> {
    let Some(spell_id) = selected_use_effect(item_id).map(spell_of) else {
        return Ok(());
    };
    let item = CastItem {
        item_id,
        identity: None,
    };
    cast_item_spell(state, spell_id, item, None)
}
