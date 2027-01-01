//! Numeric script-object update modes from SimpleFrameScriptObjectConstants.

#[cfg(feature = "on-update-modes")]
use rilua::Val;
#[cfg(feature = "on-update-modes")]
pub(crate) use sim_base::c_api::on_update_modes::OnUpdateMode;

#[cfg(feature = "on-update-modes")]
pub fn register(state: &mut rilua::vm::state::LuaState) {
    let enums = super::helpers::ensure_enum_table(state);
    let modes = super::helpers::ensure_paired_table_field(state, enums, "OnUpdateMode")
        .expect("Enum group must have a secure registration peer");
    for (name, mode) in [
        ("Disabled", OnUpdateMode::Disabled),
        ("RunWhenVisible", OnUpdateMode::RunWhenVisible),
        ("RunWhenVisibleOnce", OnUpdateMode::RunWhenVisibleOnce),
        ("RunOnce", OnUpdateMode::RunOnce),
        ("RunAlways", OnUpdateMode::RunAlways),
    ] {
        super::helpers::set_namespace_member(state, modes, name, mode.value())
            .expect("Enum group must have a secure registration peer");
    }
    let metadata = super::helpers::ensure_paired_table_field(state, enums, "OnUpdateModeMeta")
        .expect("Enum metadata must have a secure registration peer");
    for (name, value) in [("MinValue", 0), ("MaxValue", 4), ("NumValues", 5)] {
        super::helpers::set_namespace_member(state, metadata, name, Val::Num(f64::from(value)))
            .expect("Enum metadata must have a secure registration peer");
    }
}
