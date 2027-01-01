pub mod auction_house;
pub mod encoding_util;
pub mod encounter_journal;
mod item_spell;
pub mod professions;
pub mod tooltip_info;
pub mod traits;
use crate::lua_api::methods::create_string;
use crate::lua_bridge::FromStack;

use rilua::LuaResult;
use rilua::Val;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;

pub const TOOLTIP_TYPE_ITEM: f64 = 0.0;
pub const TOOLTIP_TYPE_SPELL: f64 = 1.0;
pub const TOOLTIP_TYPE_UNIT: f64 = 2.0;
pub const TOOLTIP_TYPE_CURRENCY: f64 = 5.0;
pub const TOOLTIP_TYPE_COMPANION_PET: f64 = 9.0;
pub const TOOLTIP_TYPE_MINIMAP_MOUSEOVER: f64 = 21.0;

pub const LINE_TYPE_UNIT_NAME: f64 = 2.0;
pub const LINE_TYPE_SPELL_NAME: f64 = 13.0;
pub const LINE_TYPE_ITEM_BINDING: f64 = 20.0;
pub const LINE_TYPE_EQUIP_SLOT: f64 = 21.0;
pub const LINE_TYPE_ITEM_NAME: f64 = 22.0;
pub const LINE_TYPE_ITEM_LEVEL: f64 = 31.0;
pub const LINE_TYPE_SPELL_PASSIVE: f64 = 33.0;
pub const LINE_TYPE_SPELL_DESCRIPTION: f64 = 34.0;

pub fn get_spell_link_global(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = u32::from_stack(state, 1)?;
    match item_spell::spell_link_for_id(spell_id) {
        Some(link) => {
            let link = create_string(state, &link);
            state.push(link);
        }
        None => return push_missing_spell_link(state),
    }
    Ok(1)
}

/// VERIFIED for Mists: the first value is an empty text (clean-room answer 294); INFERRED for
/// Era, Anniversary and Wrath. The native clients with the Retail 12 API have no such global.
fn push_missing_spell_link(state: &mut LuaState) -> LuaResult<u32> {
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        return Ok(0);
    }
    let empty = create_string(state, "");
    state.push(empty);
    Ok(1)
}

/// VERIFIED (clean-room answer 651l): no argument gives an empty text, one argument comes back as it
/// is, and more are joined as the `..` operator does. INFERRED on the Classic clients.
pub fn strconcat(state: &mut LuaState) -> LuaResult<u32> {
    state.api_concat(state.top - state.base)?;
    Ok(1)
}

/// `name` must be a `&'static str` (typically a literal like `"C_Container"`)
/// so the pointer-keyed static intern cache short-circuits on repeat calls.
/// Every current caller passes a compile-time literal; `resolve_global_path`
/// exists as a separate entry point for the parse-time / addon-author case.
pub fn ensure_namespace(state: &mut LuaState, name: &'static str) -> LuaResult<GcRef<Table>> {
    let key_ref = state.gc.intern_string_static(name.as_bytes());
    let current = state
        .gc
        .tables
        .get(state.global)
        .map(|globals| globals.get_str(key_ref, &state.gc.string_arena))
        .unwrap_or(Val::Nil);
    let table_ref = match current {
        Val::Table(table_ref) => table_ref,
        _ => {
            let table_ref = state.gc.alloc_table(Table::new());
            let global = state.global;
            if let Some(globals) = state.gc.tables.get_mut(global) {
                let _ = globals.raw_set(
                    Val::Str(key_ref),
                    Val::Table(table_ref),
                    &state.gc.string_arena,
                );
            }
            state.gc.barrier_back(global);
            table_ref
        }
    };
    Ok(table_ref)
}

pub fn set_table_array(state: &mut LuaState, table: Val, index: i64, value: Val) {
    let Val::Table(table_ref) = table else { return };
    if let Some(table) = state.gc.tables.get_mut(table_ref) {
        let _ = table.raw_set(Val::Num(index as f64), value, &state.gc.string_arena);
    }
    state.gc.barrier_back(table_ref);
}
