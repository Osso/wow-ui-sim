use crate::lua_api::methods::create_table;
use crate::lua_api::methods::table_set_num;
use rilua::Val;
use rilua::vm::state::LuaState;

pub fn build_sequence<T, F>(state: &mut LuaState, items: &[T], mut to_val: F) -> Val
where
    F: FnMut(&mut LuaState, &T) -> Val,
{
    let sequence = create_table(state);
    let Val::Table(sequence_ref) = sequence else {
        unreachable!("create_table must return a table");
    };
    for (index, item) in items.iter().enumerate() {
        let val = to_val(state, item);
        table_set_num(state, sequence_ref, (index + 1) as f64, val);
    }
    sequence
}

pub fn create_color_mixin(state: &mut LuaState, r: f64, g: f64, b: f64) -> Val {
    super::c_ui_color::new_color(state, [r, g, b, 1.0])
}
