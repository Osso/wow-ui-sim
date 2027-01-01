use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
pub(crate) use sim_base::lua_api::globals::missing_surface::professions::concentration::CURRENCIES;
pub(crate) use sim_base::lua_api::globals::missing_surface::professions::concentration::HAS_ROWS;

pub fn currency_id(state: &mut LuaState) -> LuaResult<u32> {
    let line = i32::from_stack(state, 1)?;
    let row = CURRENCIES
        .iter()
        .find(|(skill_line, _)| HAS_ROWS && *skill_line == line);
    let currency = row.map_or(0, |(_, currency)| *currency);
    state.push(Val::Num(f64::from(currency)));
    Ok(1)
}
