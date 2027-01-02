//! `C_UIColor.GetColors` backed by the generated GlobalColor DB2 rows of the client.

use crate::c_api::helpers::register_namespace_function_with_flags;
use crate::client_profile::{ACTIVE, ClientProfile};
use rilua::LuaApiMut;
use rilua::LuaResult;
use sim_system::c_api::c_ui_color::get_colors;
#[cfg(feature = "client-wowforever")]
use sim_system::c_api::c_ui_color::get_forever_colors;

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    #[cfg(feature = "client-wowforever")]
    if ACTIVE == ClientProfile::WowForever {
        return register_namespace_function_with_flags(
            lua.state_mut(),
            "C_UIColor",
            "GetColors",
            get_forever_colors,
            3,
        );
    }
    // UIColorDocumentation.lua declares GetColors identically on Retail, PTR, Mists, Era
    // and Anniversary. Wrath 3.3.5a has no such namespace.
    if ACTIVE == ClientProfile::Wrath {
        return Ok(());
    }

    if crate::client_profile::has_secure_publication_table() {
        return crate::c_api::register_namespace_function_from_r88y(
            lua.state_mut(),
            "C_UIColor",
            "GetColors",
            get_colors,
        );
    }

    register_namespace_function_with_flags(lua.state_mut(), "C_UIColor", "GetColors", get_colors, 3)
}
