//! Setters of the auction, guild bank, currency, upgrade and mastery rows for
//! the clients without Retail tooltip data. Each client gets the setters that a
//! selected stock file of it calls.

use super::content::spell_lines;
use super::merchant_loot::{row_argument, show_currency, show_item};
use crate::lua_api::methods::{borrow_state, frame_id_from_stack};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val};

pub const MISTS_METHODS: &[(&str, RustFn)] = &[
    ("AddSpellByID", add_spell_by_id),
    ("SetUpgradeItem", set_upgrade_item),
];

pub fn set_auction_sell_item(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let item = borrow_state(state)?.auction_sell_item.clone();
    if let Some(item) = item {
        show_item(state, tooltip_id, item.item_id)?;
    }
    Ok(0)
}

pub fn set_guild_bank_item(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let tab = row_argument(state, 2)? as i32;
    let slot = row_argument(state, 3)? as i32;
    let item_id = borrow_state(state)?
        .guild_bank_items
        .get(&(tab, slot))
        .map(|item| item.item_id);
    if let Some(item_id) = item_id {
        show_item(state, tooltip_id, item_id)?;
    }
    Ok(0)
}

pub fn set_currency_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let currency_id = row_argument(state, 2)?;
    let quantity = match stack_val(state, 3) {
        Val::Nil => None,
        _ => Some(row_argument(state, 3)? as i32),
    };
    show_currency(state, tooltip_id, currency_id as f64, quantity)?;
    Ok(0)
}

/// INFERRED: the rows of the item as it is now, without the upgraded values.
fn set_upgrade_item(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let item_id = {
        let sim = borrow_state(state)?;
        crate::c_api::item_upgrade_preview::selected_slot(&sim).and_then(|slot| slot.item_id(&sim))
    };
    if let Some(item_id) = item_id {
        show_item(state, tooltip_id, item_id)?;
    }
    Ok(0)
}

/// Appends the spell rows below the present rows; the caller shows the tooltip.
fn add_spell_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let spell_id = row_argument(state, 2)?;
    let Ok(spell_id) = u32::try_from(spell_id) else {
        return Ok(0);
    };
    let lines = spell_lines(state, spell_id)?;
    super::line_data::append_rows(state, tooltip_id, lines)?;
    Ok(0)
}
