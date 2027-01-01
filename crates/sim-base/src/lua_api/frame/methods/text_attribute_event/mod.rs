pub mod events;
pub(crate) use events::client_has_script;
pub mod script_input;
pub mod text;
pub(super) use text::MeasurementInputChange;
pub(super) use text::refresh_after_measurement_input_change;
pub(super) use text::refresh_text_measurements;
pub mod unit_event;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;

/// A FontString's own line limit. The message-frame methods of the same names
/// replace these in the shared method index.
pub fn register_font_string_line_limit(state: &mut LuaState, index: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, index, "SetMaxLines", text::set_max_lines)?;
    table_set_rust_fn_static(state, index, "GetMaxLines", text::get_max_lines)
}
