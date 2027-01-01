use super::*;

pub type LuaTableRef = rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>;
pub type RustLuaFn = rilua::vm::closure::RustFn;

pub fn register_method_group(
    state: &mut LuaState,
    t: LuaTableRef,
    methods: &[(&'static str, RustLuaFn)],
) -> LuaResult<()> {
    for (name, rust_fn) in methods {
        table_set_rust_fn_static(state, t, name, *rust_fn)?;
    }
    Ok(())
}
