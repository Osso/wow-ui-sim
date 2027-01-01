//! C_ToyBox namespace.

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_api::methods::borrow_state;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::{FromStack, IntoStack, TableBuilder};
use rilua::LuaApiMut;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
#[cfg(any(
    any(feature = "retail-12-1-5", feature = "client-wowforever"),
    not(feature = "retail-12-1-5")
))]
use sim_frames::lua_api::globals::font_strings_collection::toy_box::owned_toy_is_usable;
use sim_frames::lua_api::globals::font_strings_collection::toy_box::player_has_toy;
use sim_frames::lua_api::globals::font_strings_collection::toy_box::register_toy_favorites;
use sim_frames::lua_api::globals::font_strings_collection::toy_box::register_toy_queries;
#[cfg(not(collections_api))]
use sim_frames::lua_api::globals::font_strings_collection::toy_box::register_toy_type_filter_stubs;
#[cfg(not(collections_api))]
use sim_frames::lua_api::globals::font_strings_collection::toy_box::register_toy_visibility_filter_stubs;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use sim_frames::lua_api::globals::font_strings_collection::toy_box::resolve_toy_name;

use super::set_global_val;

/// Retail and PTR give no result.
fn use_toy(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = i32::from_stack(state, 1)? as u32;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    use_owned_toy(state, item_id)?;
    #[cfg(feature = "retail-12-1-5")]
    {
        Ok(0)
    }
    #[cfg(not(feature = "retail-12-1-5"))]
    owned_toy_is_usable(state, item_id)?.into_stack(state)
}

/// Send the request, and cast the use spell of a toy that the player has. INFERRED: the cast is the
/// cast of an item that is in no bag.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn use_owned_toy(state: &mut LuaState, item_id: u32) -> LuaResult<()> {
    if owned_toy_is_usable(state, item_id)? && borrow_state(state)?.player.present {
        borrow_state_mut(state)?.world.last_toy_use_request = Some(item_id);
        crate::c_api::item_spell::item_cast::cast_toy(state, item_id)?;
    }
    Ok(())
}

/// Retail and PTR also send the request of a toy that the player cannot use.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn use_toy_by_name(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let id = resolve_toy_name(state, &name)?;
    #[cfg(feature = "retail-12-1-5")]
    {
        borrow_state_mut(state)?.world.last_toy_use_request = Some(id);
    }
    use_owned_toy(state, id)?;
    Ok(0)
}

fn register_toy_filters(b: TableBuilder) -> LuaResult<TableBuilder> {
    #[cfg(collections_api)]
    return crate::c_api::c_toy_box_filters::register(b);
    #[cfg(not(collections_api))]
    register_toy_type_filter_stubs(register_toy_visibility_filter_stubs(b)?)
}

fn register_toy_box_info(lua: &mut rilua::Lua) -> LuaResult<()> {
    let table = TableBuilder::new(lua.state_mut()).set_function("IsToySourceValid", |state| {
        let source_index = i32::from_stack(state, 1)?;
        (source_index > 0).into_stack(state)
    })?;
    #[cfg(collections_api)]
    let table = crate::c_api::c_toy_box_filters::register_info(table)?;
    #[cfg(not(collections_api))]
    let table = table
        .set_function("IsUsingDefaultFilters", |state| true.into_stack(state))?
        .set_function("SetDefaultFilters", |_state| Ok(0))?;
    let table = crate::c_api::c_toy_box_info::register_fanfare(table)?;
    let table = crate::c_api::journal_collected::register_has_any_toy(table)?;
    let table = table.build();
    set_global_val(lua.state_mut(), "C_ToyBoxInfo", table);
    Ok(())
}

pub fn register_rilua_toy_box(lua: &mut rilua::Lua) -> LuaResult<()> {
    let b = TableBuilder::new(lua.state_mut());
    let b = register_toy_queries(b)?;
    let b = register_toy_favorites(b)?;
    let t = register_toy_filters(b)?.build();
    set_global_val(lua.state_mut(), "C_ToyBox", t);
    register_toy_box_info(lua)?;
    LuaApiMut::register_function(lua, "PlayerHasToy", player_has_toy)?;
    LuaApiMut::register_function(lua, "UseToy", use_toy)?;
    // Forever Mainline/SlashCommandsOverrides.lua:28–33 calls this legacy global.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    LuaApiMut::register_function(lua, "UseToyByName", use_toy_by_name)?;
    Ok(())
}
