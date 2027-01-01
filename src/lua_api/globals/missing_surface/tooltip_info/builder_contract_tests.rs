use super::empty_tooltip;
use super::push_tooltip_line;
use super::table_get_int;
use crate::lua_api::methods::table_get;
use rilua::LuaApiMut;
use rilua::Val;
use rilua::vm::state::LuaState;

/// The comparison words are the client's `ERROR_COLOR` and `DISABLED_FONT_COLOR`
/// GlobalColor rows (answer 177: native code does not read the Lua globals).
/// Wrath has no rows, so there the globals supply them.
#[test]
fn tooltip_builder_remaps_error_and_disabled_line_types() {
    let env = crate::lua_api::WowLuaEnv::new().unwrap();
    env.exec("ERROR_COLOR = {r=0, g=0, b=1}; DISABLED_FONT_COLOR = {r=0, g=1, b=1}")
        .unwrap();
    let wrath = cfg!(feature = "client-wrath");
    let (error, disabled, error_global_type) = if wrath {
        ((0.0, 0.0, 1.0), (0.0, 1.0, 1.0), 41.0)
    } else {
        let gray = 128.0 / 255.0;
        ((1.0, 32.0 / 255.0, 32.0 / 255.0), (gray, gray, gray), 0.0)
    };
    let mut lua = env.rilua_mut();
    assert_line_types(
        lua.state_mut(),
        &[
            (error, 41.0),
            (disabled, 42.0),
            ((0.0, 1.0, 0.0), 0.0),
            ((0.0, 0.0, 1.0), error_global_type),
        ],
    );
}

fn assert_line_types(state: &mut LuaState, cases: &[((f64, f64, f64), f64)]) {
    let tooltip = empty_tooltip(state, 1.0);
    state.push(tooltip);
    let lines = table_get(state, tooltip, "lines");
    for (index, &(color, expected)) in (1..).zip(cases) {
        push_tooltip_line(state, lines, index, 0.0, "text", Some(color), false);
        let line = table_get_int(state, lines, index as i32);
        assert_eq!(table_get(state, line, "type"), Val::Num(expected));
    }
}
