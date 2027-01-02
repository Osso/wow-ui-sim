//! Retail native mixin globals.

use crate::client_profile::ACTIVE;
use crate::lua_api::globals::security::register_native_function_with_flags;
use rilua::LuaResult;
use sim_system::lua_api::globals::real::mixins::LEGACY_RETAIL_MIXIN_FLAGS;
use sim_system::lua_api::globals::real::mixins::create_from_mixins;
use sim_system::lua_api::globals::real::mixins::mixin;

/// Register the verified Retail native entries. Bootstrap fallbacks stay ordinary-only. Evidence: pr46-49-decomp-answers.md, sections R88g.2.
pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    if !ACTIVE.uses_retail_model() {
        return Ok(());
    }
    if crate::client_profile::has_secure_publication_table() {
        crate::c_api::register_global_function_from_r88y(lua, "Mixin", mixin)?;
        crate::c_api::register_global_function_from_r88y(
            lua,
            "CreateFromMixins",
            create_from_mixins,
        )?;
    } else {
        register_native_function_with_flags(lua, "Mixin", mixin, LEGACY_RETAIL_MIXIN_FLAGS)?;
        register_native_function_with_flags(
            lua,
            "CreateFromMixins",
            create_from_mixins,
            LEGACY_RETAIL_MIXIN_FLAGS,
        )?;
    }
    Ok(())
}
