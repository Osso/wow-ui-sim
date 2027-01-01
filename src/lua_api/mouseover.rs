use crate::lua_api::env::WowLuaEnv;
use rilua::LuaApiMut;
pub(crate) use sim_system::lua_api::mouseover::scan;
pub(crate) use sim_system::lua_api::mouseover::tick;

impl WowLuaEnv {
    /// Scan after a pointer movement. Call it after `OnLeave` and `OnEnter`.
    pub fn update_mouseover_unit(&self) -> crate::Result<()> {
        scan(self.rilua_mut().state_mut())?;
        Ok(())
    }
}
