//! `GetBuildInfo` for every client profile, from `client_profile`.

use crate::client_profile::ACTIVE;
use crate::client_profile::CLIENT_INTERFACE;
use crate::lua_api::globals::strings::build_info_string;
use crate::lua_api::methods::{borrow_state, create_string};
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;

/// Localized version and build type, then the interface again on Classic.
/// VERIFIED (clean-room request 147): `VERSION`, then `RELEASE_BUILD`, one space
/// and `X64_BUILD`. INFERRED: a string outside the screen's flags is empty.
pub fn push_extra_returns(state: &mut LuaState) -> LuaResult<u32> {
    let screen_kind = borrow_state(state)?.screen_kind;
    let text = |name| build_info_string(name, screen_kind);
    let build_type = format!("{} {}", text("RELEASE_BUILD"), text("X64_BUILD"));
    let version = create_string(state, text("VERSION"));
    let build_type = create_string(state, &build_type);
    state.push(version);
    state.push(build_type);
    if ACTIVE.shares_retail_12_api() {
        return Ok(2);
    }
    state.push(Val::Num(f64::from(CLIENT_INTERFACE)));
    Ok(3)
}
