use rilua::LuaResult;
use sim_system::c_api::c_game_rules::register::install_on_c_game_rules;
use sim_system::c_api::c_game_rules::register::register_current_game_mode_record_id;

pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    use rilua::LuaApiMut;
    install_on_c_game_rules(lua.state_mut())?;
    register_current_game_mode_record_id(lua.state_mut())?;
    crate::c_api::experience_preset::register(lua.state_mut())?;
    crate::c_api::ptr_i4_game_rules::register(lua.state_mut())
}
