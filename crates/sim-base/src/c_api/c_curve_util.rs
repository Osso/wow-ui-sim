pub fn evaluate_curve_value(
    state: &mut rilua::vm::state::LuaState,
    curve: rilua::Val,
    value: f64,
) -> rilua::LuaResult<rilua::Val> {
    use crate::lua_api::methods::{call_function_state, create_string};
    let is_curve = is_curve_object(state, curve, "LuaCurveObject")
        || is_curve_object(state, curve, "LuaColorCurveObject");
    if !is_curve {
        return Err(rilua::runtime_error("expected LuaCurveObjectBase"));
    }
    let key = create_string(state, "Evaluate");
    let evaluate = state.gettable(curve, key)?;
    call_function_state(state, evaluate, &[curve, rilua::Val::Num(value)])
}

pub fn is_curve_object(
    state: &mut rilua::vm::state::LuaState,
    value: rilua::Val,
    kind: &str,
) -> bool {
    use crate::lua_api::methods::{create_string, registry_get, table_get};
    let rilua::Val::Userdata(_) = value else {
        return false;
    };
    let rilua::Val::Table(objects) = registry_get(state, "__wow_curve_objects") else {
        return false;
    };
    let entry = state
        .gc
        .tables
        .get(objects)
        .map(|table| table.get(value, &state.gc.string_arena));
    let Some(entry) = entry else { return false };
    table_get(state, entry, "kind") == create_string(state, kind)
}
