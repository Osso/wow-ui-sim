//! Selection of a game mode record: Retail, PTR and Forever `GameRulesDocumentation.lua`.
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::FromStack;
#[cfg(any(feature = "client-wowforever", feature = "retail-12-1-5"))]
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const FUNCTIONS: &[(&str, rilua::RustFn)] = &[
    ("AutoConnectToGameModeRealm", select_mode_realm),
    ("GetGameModePromoGlobalString", promo_global_string),
];

/// Retail and PTR have both functions on each screen.
#[cfg(feature = "retail-12-1-5")]
pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = crate::c_api::ensure_namespace(state, "C_GameRules")?;
    for &(name, handler) in FUNCTIONS {
        table_set_rust_fn_static(state, namespace, name, handler)?;
    }
    Ok(())
}

/// Forever has them on the login and character screens only.
#[cfg(feature = "client-wowforever")]
pub fn update_screen_registration(state: &mut LuaState) -> LuaResult<()> {
    let glue = borrow_state(state)?.screen_kind.is_glue();
    let namespace = crate::c_api::ensure_namespace(state, "C_GameRules")?;
    for &(name, handler) in FUNCTIONS {
        if glue {
            table_set_rust_fn_static(state, namespace, name, handler)?;
        } else {
            crate::lua_api::methods::table_set(state, Val::Table(namespace), name, Val::Nil);
        }
    }
    Ok(())
}

// INFERRED from the same override boundary observed in Mists R88ak. This
// represents the host's selected display record, not a real connection.
fn select_mode_realm(state: &mut LuaState) -> LuaResult<u32> {
    let record = i32::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .game_rules
        .display
        .set_temporary_override(record);
    Ok(0)
}

fn promo_global_string(state: &mut LuaState) -> LuaResult<u32> {
    let record = i32::from_stack(state, 1)?;
    // VERIFIED R88h217: the zero or missing record has no promo key.
    let key = if record == 0 {
        None
    } else {
        borrow_state(state)?
            .game_rules
            .display
            .promo_global_strings
            .get(&record)
            .cloned()
    };
    let value = key.map_or(Val::Nil, |key| create_string(state, &key));
    state.push(value);
    Ok(1)
}
