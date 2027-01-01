//! The `C_Flyout` namespace of PTR and Forever: structured views of the shared spell flyout catalog.

use super::{flyout_id, num_flyouts};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_combat::c_api::c_flyout::structured::flyout_info;
use sim_combat::c_api::c_flyout::structured::flyout_slot_info;
use sim_combat::c_api::c_flyout::structured::flyout_texture;

// Forever 70707 FlyoutDocumentation.lua:10, :27, :43, :59, :92.
pub(in crate::c_api) fn register(state: &mut LuaState) -> LuaResult<()> {
    let table = crate::c_api::ensure_namespace(state, "C_Flyout")?;
    table_set_rust_fn_static(
        state,
        table,
        "FlyoutHasSpell",
        crate::c_api::c_spell_book::flyout_has_spell,
    )?;
    table_set_rust_fn_static(state, table, "GetFlyoutID", flyout_id)?;
    table_set_rust_fn_static(state, table, "GetFlyoutInfo", flyout_info)?;
    table_set_rust_fn_static(state, table, "GetFlyoutSlotInfo", flyout_slot_info)?;
    // VERIFIED: Forever FlyoutDocumentation.lua:77–89.
    table_set_rust_fn_static(state, table, "GetFlyoutTexture", flyout_texture)?;
    table_set_rust_fn_static(state, table, "GetNumFlyouts", num_flyouts)
}
