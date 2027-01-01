#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub(crate) use sim_base::c_api::c_creature_info::creature_id_from_guid;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub(crate) fn get_creature_id(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<u32> {
    use crate::lua_bridge::FromStack;

    let guid = String::from_stack(state, 1)?;
    let result =
        creature_id_from_guid(&guid).map_or(rilua::Val::Nil, |id| rilua::Val::Num(f64::from(id)));
    state.push(result);
    Ok(1)
}
