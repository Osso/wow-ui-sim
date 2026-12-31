//! Debug queries of the house editor. VERIFIED (clean-room answer 575): the public client gives
//! one nil, also with a target or a valid GUID.
use crate::c_api::helpers::{ensure_namespace, push_nil};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let functions: [(&str, &str, RustFn); 4] = [
        ("C_HousingDecor", "GetHoveredDecorDebugInfo", push_nil::<()>),
        (
            "C_HouseExterior",
            "GetHoveredFixtureDebugInfo",
            push_nil::<()>,
        ),
        (
            "C_HouseExterior",
            "GetSelectedFixtureDebugInfo",
            push_nil::<()>,
        ),
        (
            "C_HouseExterior",
            "GetFixtureDebugInfoForGUID",
            push_nil::<String>,
        ),
    ];
    for (namespace, name, function) in functions {
        let namespace = ensure_namespace(state, namespace)?;
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}
