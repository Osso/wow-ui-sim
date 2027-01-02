use rilua::LuaResult;
pub use sim_base::lua_api::globals::real::glue_state::GlueAudioHandle;
pub use sim_base::lua_api::globals::real::glue_state::GlueAudioRequest;
pub use sim_base::lua_api::globals::real::glue_state::GlueAudioState;
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;

mod account;
mod audio;
mod background;
mod server;
#[cfg(not(feature = "client-wrath"))]
pub mod undelete;

/// Mists, and INFERRED the other Classic clients, have their own usage texts.
const CLASSIC: bool = !cfg!(modern_retail_api);

/// The Classic clients raise the plain usage text, without the argument number (VERIFIED Mists,
/// answers 424 and 433).
fn in_client_form<T>(
    state: &rilua::vm::state::LuaState,
    result: LuaResult<T>,
    usage: &str,
) -> LuaResult<T> {
    if CLASSIC {
        result.map_err(|_| plain_usage_error(state, usage))
    } else {
        result
    }
}

pub fn register(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<()> {
    account::register(state)?;
    server::register(state)?;
    background::register(state)?;
    audio::register(state)
}

#[cfg(not(feature = "client-wrath"))]
pub fn register_undelete(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<()> {
    undelete::register(state)
}
