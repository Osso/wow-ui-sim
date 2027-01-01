use crate::lua_api::globals::missing_surface::tooltip_info::{
    SpellQueryOptions, tooltip_for_spell_identifier_options,
};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::LuaResult;
use rilua::table_security::is_secret_value;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use sim_housing::c_api::c_tooltip_info_spell_mount::read_spell_selector;
use sim_housing::c_api::c_tooltip_info_spell_mount::reject_secret_options;
use sim_housing::c_api::c_tooltip_info_spell_mount::wrap_tooltip_identity;

/// Publish only after the caller has installed the namespace in globals.
pub(crate) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "GetMountBySpellID", get_mount_by_spell_id)?;
    table_set_rust_fn_static(state, namespace, "GetSpellByID", get_spell_by_id)?;
    Ok(())
}

fn get_mount_by_spell_id(state: &mut LuaState) -> LuaResult<u32> {
    push_tooltip(state, "C_TooltipInfo.GetMountBySpellID", 2, true)
}

fn get_spell_by_id(state: &mut LuaState) -> LuaResult<u32> {
    push_tooltip(state, "C_TooltipInfo.GetSpellByID", 6, false)
}

fn push_tooltip(
    state: &mut LuaState,
    api_name: &str,
    last_optional: i32,
    is_mount: bool,
) -> LuaResult<u32> {
    reject_secret_options(state, api_name, last_optional)?;
    let secret_selector = is_secret_value(state, stack_val(state, 1));
    let spell_id = read_spell_selector(state, api_name)?;
    // R81 Q1: dontOverride controls effective selection; isLink reaches cast context.
    let options = (!is_mount).then(|| SpellQueryOptions::from_arguments(state));
    let Some(tooltip) = tooltip_for_spell_identifier_options(state, spell_id, options) else {
        return Ok(0);
    };
    // Root the DTO before identity wrappers allocate.
    state.push(tooltip);
    if secret_selector {
        wrap_tooltip_identity(state, tooltip);
    }
    Ok(1)
}
