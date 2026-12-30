//! Setters of the auction, guild bank, currency, glyph, upgrade and mastery rows for
//! the clients without Retail tooltip data. Each client gets the setters that a
//! selected stock file of it calls.

use super::content::{
    apply_tooltip_lines, glyph_name_by_id, plain_tooltip_line, run_script_then_show, spell_lines,
};
use super::merchant_loot::{row_argument, show_currency, show_item};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::real::legacy_auction::listed_item_id;
use crate::lua_api::methods::{borrow_state, frame_id_from_stack};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, RustFn, Val};

const AUCTION_METHODS: &[(&str, RustFn)] = &[
    ("SetAuctionItem", set_auction_item),
    ("SetAuctionSellItem", set_auction_sell_item),
];

const MISTS_METHODS: &[(&str, RustFn)] = &[
    ("AddSpellByID", add_spell_by_id),
    ("SetGlyphByID", set_glyph_by_id),
    ("SetUpgradeItem", set_upgrade_item),
];

pub(super) fn register(state: &mut LuaState, metatable: GcRef<Table>) -> LuaResult<()> {
    for (name, func) in AUCTION_METHODS {
        table_set_rust_fn(state, metatable, name, *func)?;
    }
    if !ACTIVE.is_vanilla_client() {
        table_set_rust_fn(state, metatable, "SetGuildBankItem", set_guild_bank_item)?;
    }
    if ACTIVE != ClientProfile::Wrath {
        table_set_rust_fn(state, metatable, "SetCurrencyByID", set_currency_by_id)?;
    }
    if ACTIVE == ClientProfile::Mists {
        for (name, func) in MISTS_METHODS {
            table_set_rust_fn(state, metatable, name, *func)?;
        }
    }
    Ok(())
}

fn set_auction_item(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let list = String::from_stack(state, 2)?;
    let index = row_argument(state, 3)?;
    let item_id = listed_item_id(&*borrow_state(state)?, &list, index);
    if let Some(item_id) = item_id {
        show_item(state, tooltip_id, item_id)?;
    }
    Ok(0)
}

fn set_auction_sell_item(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let item = borrow_state(state)?.auction_sell_item.clone();
    if let Some(item) = item {
        show_item(state, tooltip_id, item.item_id)?;
    }
    Ok(0)
}

fn set_guild_bank_item(state: &mut LuaState) -> LuaResult<u32> {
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

fn set_currency_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let currency_id = row_argument(state, 2)?;
    let quantity = match stack_val(state, 3) {
        Val::Nil => None,
        _ => Some(row_argument(state, 3)? as i32),
    };
    show_currency(state, tooltip_id, currency_id as f64, quantity)?;
    Ok(0)
}

/// The name row only; the native description rows are not modelled.
fn set_glyph_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let glyph_id = row_argument(state, 2)?;
    let Ok(glyph_id) = u32::try_from(glyph_id) else {
        return Ok(0);
    };
    if let Some(name) = glyph_name_by_id(state, glyph_id)? {
        let lines = vec![plain_tooltip_line(name)];
        apply_tooltip_lines(state, tooltip_id, lines, None, true)?;
        run_script_then_show(state, tooltip_id, None)?;
    }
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
