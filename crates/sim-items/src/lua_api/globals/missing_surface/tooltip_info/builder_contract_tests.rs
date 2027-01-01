use super::create_identified_tooltip;
use super::stamp_data_instance;
use crate::lua_api::methods::table_get;
use rilua::{Lua, LuaApiMut, Val};

#[test]
fn tooltip_builder_creates_fresh_tables_and_incrementing_instances() {
    let mut lua = Lua::new().unwrap();
    let state = lua.state_mut();
    let first = create_identified_tooltip(state, 1.0, 42);
    state.push(first);
    stamp_data_instance(state, first);
    let second = create_identified_tooltip(state, 1.0, 42);
    state.push(second);
    stamp_data_instance(state, second);
    let first_lines = table_get(state, first, "lines");
    let second_lines = table_get(state, second, "lines");
    assert_ne!(first, second);
    assert_ne!(first_lines, second_lines);
    let Val::Num(first_id) = table_get(state, first, "dataInstanceID") else {
        panic!("first tooltip has no dataInstanceID");
    };
    let Val::Num(second_id) = table_get(state, second, "dataInstanceID") else {
        panic!("second tooltip has no dataInstanceID");
    };
    assert_eq!(second_id, first_id + 1.0);
    // Miss shape is unchanged: WM82 leaves miss publication UNKNOWN.
    let miss = create_identified_tooltip(state, 1.0, 0);
    assert_eq!(table_get(state, miss, "id"), Val::Num(0.0));
    assert_eq!(table_get(state, miss, "dataInstanceID"), Val::Nil);
}
