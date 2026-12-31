//! Subclass and inventory slot filters of the classic `TradeSkillFrame`.
//!
//! Before a window was opened, Wrath keeps the native empty-catalog answers of
//! `wrath_trade_skill_filters`.

use super::classic_profession_values::{Global, int_arg, push_checked, push_text};
use super::classic_trade_skill::update_window;
use crate::c_api::classic_professions::{EntryMask, list};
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

fn index_arg(state: &LuaState) -> usize {
    int_arg(state, 1).max(0) as usize
}

/// VERIFIED on Mists (clean room request 635): with item subclasses each entry is on while all
/// show, with categories none is. INFERRED: the older clients use the item subclass rule.
fn get_sub_class_filter(state: &mut LuaState) -> LuaResult<u32> {
    if open_line(state)?.is_none() {
        return before_window::subclass_filter(state);
    }
    let mask = borrow_state(state)?.classic_professions.trade.subclasses;
    let all_are_on = mask.is_all() && cfg!(not(feature = "client-mists"));
    push_checked(state, all_are_on || mask.is_chosen(index_arg(state)));
    Ok(1)
}

fn get_inv_slot_filter(state: &mut LuaState) -> LuaResult<u32> {
    if open_line(state)?.is_none() {
        return before_window::inventory_filter(state);
    }
    let mask = borrow_state(state)?.classic_professions.trade.slots;
    push_checked(state, mask.is_chosen(index_arg(state)));
    Ok(1)
}

/// `mask` after a setter with the arguments `(index, on, exclusive)`.
fn changed(state: &LuaState, mask: EntryMask) -> EntryMask {
    let is_zero = |position| matches!(stack_val(state, position), Val::Num(0.0));
    mask.with(index_arg(state), !is_zero(2), !is_zero(3))
}

fn set_sub_class_filter(state: &mut LuaState) -> LuaResult<u32> {
    if open_line(state)?.is_none() {
        return before_window::reset_subclass(state);
    }
    let (mask, index) = {
        let trade = &borrow_state(state)?.classic_professions.trade;
        (trade.subclasses, trade.subclass_index)
    };
    let wanted = (changed(state, mask), index_arg(state));
    if wanted != (mask, index) {
        update_window(state, |window| {
            (window.subclasses, window.subclass_index) = wanted;
        })?;
    }
    Ok(0)
}

fn set_inv_slot_filter(state: &mut LuaState) -> LuaResult<u32> {
    if open_line(state)?.is_none() {
        return before_window::reset_inventory(state);
    }
    let mask = borrow_state(state)?.classic_professions.trade.slots;
    let wanted = changed(state, mask);
    if wanted != mask {
        update_window(state, |window| window.slots = wanted)?;
    }
    Ok(0)
}
