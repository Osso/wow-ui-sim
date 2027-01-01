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

/// The record count of `ManifestInterfaceActionIcon`: no item icons, no loose files and no
/// question mark. VERIFIED source on Mists (clean room answer 160), INFERRED on Era and
/// Anniversary.
fn get_num_icons(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.macro_icons.spells.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}
