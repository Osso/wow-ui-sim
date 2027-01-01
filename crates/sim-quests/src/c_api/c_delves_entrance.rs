//! Host-owned tiered entrance state: optional title, affix tree and entrance type.

use crate::lua_api::methods::borrow_state;
#[cfg(feature = "retail-12-0-7")]
use crate::lua_api::methods::create_string;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// INFERRED: the result is public and extra arguments are ignored unread.
#[cfg(feature = "retail-12-0-7")]
pub(crate) fn get_title(state: &mut LuaState) -> LuaResult<u32> {
    let title = borrow_state(state)?.delve_entrance_title.clone();
    match title {
        Some(title) => {
            let title = create_string(state, &title);
            state.push(title);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

#[cfg(feature = "client-wowforever")]
pub fn register_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    builder.set_function("SetTieredEntranceType", set_tiered_entrance_type)
}

#[cfg(feature = "client-wowforever")]
fn set_tiered_entrance_type(state: &mut LuaState) -> LuaResult<u32> {
    // Forever 70707 DelvesConstantsDocumentation.lua: TieredEntranceType (0..6).
    let Val::Num(value) = crate::lua_bridge::stack_val(state, 1) else {
        return Err(rilua::runtime_error(
            "SetTieredEntranceType: expected enum number",
        ));
    };
    if !(0.0..=6.0).contains(&value) || value.fract() != 0.0 {
        return Err(rilua::runtime_error(
            "SetTieredEntranceType: invalid enum value",
        ));
    }
    crate::lua_api::methods::borrow_state_mut(state)?.tiered_entrance_type = value as i32;
    Ok(0)
}

#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub(crate) fn get_tiered_entrance_type(state: &mut LuaState) -> LuaResult<u32> {
    let entrance_type = borrow_state(state)?.tiered_entrance_type;
    state.push(Val::Num(f64::from(entrance_type)));
    Ok(1)
}

// INFERRED: no host-supplied tree means the entrance has no known optional
// affixes. Retail/Forever DelvesUIDocumentation.lua:306; PTR :316.
pub(crate) fn get_affix_tree(state: &mut LuaState) -> LuaResult<u32> {
    let tree = borrow_state(state)?.tiered_entrance_affix_tree_id;
    state.push(tree.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}
