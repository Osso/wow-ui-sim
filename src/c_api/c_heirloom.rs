use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use sim_housing::c_api::c_heirloom::get_class_and_spec_filters;
use sim_housing::c_api::c_heirloom::is_item_heirloom;
use sim_housing::c_api::c_heirloom::set_class_and_spec_filters;

pub(crate) fn register(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        table,
        "GetClassAndSpecFilters",
        get_class_and_spec_filters,
    )?;
    table_set_rust_fn_static(
        state,
        table,
        "SetClassAndSpecFilters",
        set_class_and_spec_filters,
    )?;
    table_set_rust_fn_static(state, table, "IsItemHeirloom", is_item_heirloom)?;
    if filters::applies() {
        list::register(state, table)?;
    }
    upgrades::register(state, table)
}

pub(crate) mod filters;
mod list;
pub(crate) mod upgrades;
