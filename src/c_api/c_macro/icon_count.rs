//! `C_Macro.GetNumIcons`, which `UIMacrosDocumentation.lua` of Mists, Era and
//! Anniversary declares.

use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "GetNumIcons", get_num_icons)
}

/// The entries of the four icon getters that fill the macro window. The question
/// mark that `IconDataProvider.lua` adds is not one of them (INFERRED).
fn get_num_icons(state: &mut LuaState) -> LuaResult<u32> {
    let count = {
        let sim = borrow_state(state)?;
        let icons = &sim.macro_icons;
        let loose = icons.loose_spells.iter().chain(&icons.loose_items);
        loose.flatten().count() + icons.spells.len() + icons.items.len()
    };
    state.push(Val::Num(count as f64));
    Ok(1)
}
