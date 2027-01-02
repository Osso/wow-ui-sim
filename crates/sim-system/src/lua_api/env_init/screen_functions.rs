//! The functions that the client registers only on the login and character screens, or only in the
//! game (`docs/specs/native-name-gate.md`).

use crate::lua_api::methods::{registry_table_or_create, table_get_static, table_set_static};
use crate::screen::ScreenKind;
use rilua::Val;
use rilua::vm::state::LuaState;
use sim_data_profile::native_registration::single_screen_names;

/// The functions of the other kind of screen, by full name.
const ABSENT_FUNCTIONS: &str = "__wow_other_screen_functions";

/// Take the functions of the other kind of screen away, and give back those of `screen`.
pub fn select_screen_functions(state: &mut LuaState, screen: ScreenKind) {
    let absent = registry_table_or_create(state, ABSENT_FUNCTIONS);
    for (name, is_glue) in single_screen_names() {
        let (owner, member) = match name.split_once('.') {
            Some((namespace, member)) => {
                let global = Val::Table(state.global);
                (table_get_static(state, global, namespace), member)
            }
            None => (Val::Table(state.global), name),
        };
        let present = is_glue == screen.is_glue();
        let (from, from_key, to, to_key) = if present {
            (absent, name, owner, member)
        } else {
            (owner, member, absent, name)
        };
        let function = table_get_static(state, from, from_key);
        if matches!(to, Val::Table(_)) && !matches!(function, Val::Nil) {
            table_set_static(state, from, from_key, Val::Nil);
            table_set_static(state, to, to_key, function);
        }
    }
}
