use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::{LuaApiMut, LuaResult, Val, runtime_error, vm::state::LuaState};
pub use sim_base::lua_api::globals::real::guild_tabard::TabardDesign;

pub fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    if cfg!(feature = "client-wrath") {
        // Stock `Blizzard_GuildBankUI.lua:677` of 3.3.5.
        return LuaApiMut::register_function(lua, "GetGuildTabardFileNames", get_file_names);
    }
    LuaApiMut::register_function(lua, "GetGuildTabardFiles", get_files)
}

/// INFERRED: a guild without a design gives no value. The stock bank then shows its own background.
fn get_files(state: &mut LuaState) -> LuaResult<u32> {
    let Some(files) = current_design(state)?.and_then(TabardDesign::files) else {
        return Ok(0);
    };
    for file in files.into_iter().flatten() {
        state.push(Val::Num(f64::from(file)));
    }
    Ok(6)
}

fn get_file_names(state: &mut LuaState) -> LuaResult<u32> {
    let Some(design) = current_design(state)? else {
        return Ok(0);
    };
    for name in design.file_names() {
        let name = create_string(state, &name);
        state.push(name);
    }
    Ok(6)
}

fn current_design(state: &LuaState) -> LuaResult<Option<TabardDesign>> {
    Ok(borrow_state(state)?.world.guild_logo.design)
}

pub fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetGuildTabardDesign", set_design)
}

/// `A_Admin.SetGuildTabardDesign(emblem, emblemColor, border, borderColor, backgroundColor)`.
fn set_design(state: &mut LuaState) -> LuaResult<u32> {
    let design = TabardDesign {
        emblem: u32::from_stack(state, 1)?,
        emblem_color: u32::from_stack(state, 2)?,
        border: u32::from_stack(state, 3)?,
        border_color: u32::from_stack(state, 4)?,
        background_color: u32::from_stack(state, 5)?,
    };
    let logo = design
        .logo()
        .ok_or_else(|| runtime_error("SetGuildTabardDesign: the client has no such tabard"))?;
    borrow_state_mut(state)?.world.guild_logo = logo;
    Ok(0)
}
