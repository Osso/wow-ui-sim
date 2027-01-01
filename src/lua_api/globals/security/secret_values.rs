use rilua::LuaResult;
use sim_combat::lua_api::globals::security::secret_values::pass_through;
use sim_combat::lua_api::globals::security::secret_values::scrub;
use sim_combat::lua_api::globals::security::secret_values::scrub_secret_values;
pub(super) use sim_combat::lua_api::globals::security::secret_values::table_is_secret;

use super::register_if_missing;

pub(super) fn register_scrub_fallbacks(lua: &mut rilua::Lua) -> LuaResult<()> {
    register_if_missing(lua, "scrub", scrub)?;
    register_if_missing(lua, "scrubsecretvalues", scrub_secret_values)?;
    register_if_missing(lua, "secretwrap", pass_through)?;
    register_if_missing(lua, "secretunwrap", pass_through)?;
    Ok(())
}
