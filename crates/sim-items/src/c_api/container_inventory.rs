use crate::c_api::cursor_hold;
use crate::c_api::item_location::{ItemSlot, location_number};
use crate::lua_api::globals::combat_verbs::targeting_cursor;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
pub(crate) use sim_base::c_api::container_inventory::equipped_cursor_payload;

// Simulator-authored validation: finite integer arguments only; no coercion.
fn read_integer_argument(state: &LuaState, index: i32) -> Option<i32> {
    match stack_val(state, index) {
        Val::Num(value) => {
            let in_range = value >= i32::MIN as f64 && value <= i32::MAX as f64;
            (in_range && value.fract() == 0.0).then_some(value as i32)
        }
        _ => None,
    }
}

pub fn split_container_item(state: &mut LuaState) -> LuaResult<u32> {
    let (Some(bag), Some(slot), Some(amount)) = (
        read_integer_argument(state, 1),
        read_integer_argument(state, 2),
        read_integer_argument(state, 3),
    ) else {
        return Ok(0);
    };
    // VERIFIED (clean room 172): the amount is 1 to the full count, which is a normal pickup.
    let accepted = {
        let sim = borrow_state(state)?;
        sim.cursor_item.is_none()
            && sim
                .bag_items
                .get(&(bag, slot))
                .is_some_and(|item| (1..=item.stack_count).contains(&amount))
    };
    if accepted {
        cursor_hold::pick_up(state, ItemSlot::Bag(bag, slot), Some(amount))?;
    }
    Ok(0)
}

/// `/use 13` and `/use 0 3` give their numbers as text: Wrath `FrameXML/ChatFrame.lua:987-1007`,
/// other clients `Blizzard_ChatFrameBase/Shared/ChatFrameUtil.lua`.
pub fn read_use_argument(state: &LuaState, index: i32) -> Option<i32> {
    let number = location_number(state, stack_val(state, index))?;
    let in_range = number >= f64::from(i32::MIN) && number <= f64::from(i32::MAX);
    (in_range && number.fract() == 0.0).then_some(number as i32)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub fn try_bank_or_letter_use(state: &mut LuaState, slot: (i32, i32)) -> LuaResult<bool> {
    let bank = read_integer_argument(state, 4);
    if super::forever_startup::bank_access::use_container_slot(state, slot, bank)? {
        return Ok(true);
    }
    crate::lua_api::globals::real::interaction_dialogs::open_copied_letter(state, slot)
}

pub fn read_slot_argument(state: &LuaState, index: i32) -> Option<i32> {
    match stack_val(state, index) {
        Val::Num(value) => Some(value as i32),
        _ => None,
    }
}

/// VERIFIED on Retail, PTR, Forever and Mists (clean room 539): the pickup of a bag item first cancels the
/// spell that waits for its target, also if the item is locked. The stock bag gives the item to a spell that
/// waits for one with `UseContainerItem`. The use of an item also cancels a spell that takes no item (VERIFIED,
/// clean room 657: a worn item on Retail and Forever, a bag item on Retail). INFERRED: the use then goes on.
pub fn end_spell_targeting(state: &mut LuaState) -> LuaResult<()> {
    if targeting_cursor::waiting_spell(state)?.is_some() {
        targeting_cursor::cancel(state)?;
    }
    Ok(())
}

/// The slots that the combat lockdown closes for add-on code (VERIFIED, clean room 554).
pub const WORN_SLOTS: std::ops::RangeInclusive<i32> = 0..=18;
