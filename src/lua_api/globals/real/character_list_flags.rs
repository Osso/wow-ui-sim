//! The two flags that the character list message of the server gives to the Classic login screen.
//! VERIFIED on Mists (answer 656, Q13); UNKNOWN on Era and Anniversary.

use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, IntoStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult};

#[derive(Clone, Copy, Debug)]
pub struct CharacterListFlags {
    nav_bar: bool,
    token_limited_mode: bool,
}

impl Default for CharacterListFlags {
    /// VERIFIED on Mists: the values before the message.
    fn default() -> Self {
        Self {
            nav_bar: true,
            token_limited_mode: false,
        }
    }
}

pub(crate) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    if crate::client_profile::ACTIVE.has_classic_glue() {
        LuaApiMut::register_function(lua, "IsNavBarEnabled", is_nav_bar_enabled)?;
        LuaApiMut::register_function(lua, "IsWowTokenLimitedModeEnabled", is_token_limited)?;
    }
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetCharacterListFlags", set_flags)
}

fn is_nav_bar_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.glue_login.character_list_flags.nav_bar;
    enabled.into_stack(state)
}

fn is_token_limited(state: &mut LuaState) -> LuaResult<u32> {
    let flags = borrow_state(state)?.glue_login.character_list_flags;
    flags.token_limited_mode.into_stack(state)
}

/// `A_Admin.SetCharacterListFlags(navBar, tokenLimitedMode)`.
fn set_flags(state: &mut LuaState) -> LuaResult<u32> {
    let flags = CharacterListFlags {
        nav_bar: bool::from_stack(state, 1)?,
        token_limited_mode: bool::from_stack(state, 2)?,
    };
    borrow_state_mut(state)?.glue_login.character_list_flags = flags;
    Ok(0)
}
