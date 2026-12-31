//! Subclass and inventory slot filters of the classic `TradeSkillFrame`.
//!
//! Before a window was opened, Wrath keeps the native empty-catalog answers of
//! `wrath_trade_skill_filters`.

use super::classic_profession_values::{Global, int_arg, push_checked, push_text};
use super::classic_trade_skill::update_window;
use crate::c_api::classic_professions::list;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) const GLOBALS: &[Global] = &[
    ("GetTradeSkillSubClasses", get_sub_classes),
    ("GetTradeSkillInvSlots", get_inv_slots),
    ("GetTradeSkillSubClassFilter", get_sub_class_filter),
    ("GetTradeSkillInvSlotFilter", get_inv_slot_filter),
    ("SetTradeSkillSubClassFilter", set_sub_class_filter),
    ("SetTradeSkillInvSlotFilter", set_inv_slot_filter),
];

fn open_line(state: &LuaState) -> LuaResult<Option<u32>> {
    Ok(borrow_state(state)?.classic_professions.trade_line)
}

/// Answers before a window was opened.
#[cfg(feature = "client-wrath")]
use crate::lua_api::workarounds::wrath_trade_skill_filters as before_window;

#[cfg(not(feature = "client-wrath"))]
mod before_window {
    use rilua::LuaResult;
    use rilua::vm::state::LuaState;

    pub(super) fn nothing(_state: &mut LuaState) -> LuaResult<u32> {
        Ok(0)
    }

    pub(super) use {
        nothing as empty_catalog, nothing as inventory_filter, nothing as reset_inventory,
        nothing as reset_subclass, nothing as subclass_filter,
    };
}

fn push_names(state: &mut LuaState, names: &[&str]) -> LuaResult<u32> {
    for name in names {
        push_text(state, name);
    }
    Ok(names.len() as u32)
}

fn get_sub_classes(state: &mut LuaState) -> LuaResult<u32> {
    let Some(line) = open_line(state)? else {
        return before_window::empty_catalog(state);
    };
    let names = list::subclass_names(&borrow_state(state)?.classic_professions, line);
    push_names(state, &names)
}

fn get_inv_slots(state: &mut LuaState) -> LuaResult<u32> {
    let Some(line) = open_line(state)? else {
        return before_window::empty_catalog(state);
    };
    let names = list::slot_names(&borrow_state(state)?.classic_professions, line);
    push_names(state, &names)
}

/// Index zero asks whether everything shows. Then each entry of the older menus is on too: they
/// guard against it (`Vanilla/Blizzard_TradeSkillUI.lua:43`). INFERRED: on Mists no entry is on, as
/// its menu has no such guard and a click on an entry that is on clears the filter.
fn push_filter(state: &mut LuaState, selected: usize) -> LuaResult<u32> {
    let index = int_arg(state, 1).max(0) as usize;
    let all_are_on = selected == 0 && cfg!(not(feature = "client-mists"));
    push_checked(state, all_are_on || selected == index);
    Ok(1)
}

fn get_sub_class_filter(state: &mut LuaState) -> LuaResult<u32> {
    if open_line(state)?.is_none() {
        return before_window::subclass_filter(state);
    }
    let selected = borrow_state(state)?.classic_professions.trade.subclass;
    push_filter(state, selected)
}

fn get_inv_slot_filter(state: &mut LuaState) -> LuaResult<u32> {
    if open_line(state)?.is_none() {
        return before_window::inventory_filter(state);
    }
    let selected = borrow_state(state)?.classic_professions.trade.slot;
    push_filter(state, selected)
}

/// `(index, on, exclusive)`: the menus always select one entry or all. The menu of Mists turns the
/// selected entry off with zero, which shows all.
fn chosen(state: &LuaState) -> usize {
    let is_off = matches!(stack_val(state, 2), Val::Num(0.0));
    if is_off {
        0
    } else {
        int_arg(state, 1).max(0) as usize
    }
}

fn set_sub_class_filter(state: &mut LuaState) -> LuaResult<u32> {
    if open_line(state)?.is_none() {
        return before_window::reset_subclass(state);
    }
    let selected = chosen(state);
    update_window(state, |window| window.subclass = selected)?;
    Ok(0)
}

fn set_inv_slot_filter(state: &mut LuaState) -> LuaResult<u32> {
    if open_line(state)?.is_none() {
        return before_window::reset_inventory(state);
    }
    let selected = chosen(state);
    update_window(state, |window| window.slot = selected)?;
    Ok(0)
}
