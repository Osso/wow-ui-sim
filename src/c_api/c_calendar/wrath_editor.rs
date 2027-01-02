//! The Wrath `Calendar*` event editor, served by the `C_Calendar` draft model.
//!
//! Wrath type and status indices are one higher than the `C_Calendar` enums
//! (`FrameXML/Constants.lua:376-397`).

use super::civil::numeric_argument;
use super::editable_reads::read_invite_index;
use crate::lua_api::methods::table_get;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;
use sim_social::c_api::c_calendar::wrath_editor::Function;
use sim_social::c_api::c_calendar::wrath_editor::SHARED_MEMBERS;
use sim_social::c_api::c_calendar::wrath_editor::invite;
use sim_social::c_api::c_calendar::wrath_editor::is_in_arena_team;
use sim_social::c_api::c_calendar::wrath_editor::selected_invite;
use sim_social::c_api::c_calendar::wrath_editor::set_repeat_option;
use sim_social::c_api::c_calendar::wrath_editor::set_type;
use sim_social::c_api::c_calendar::wrath_editor::textures;

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    register_shared_members(lua.state_mut())?;
    let adapters: [(&str, Function); 6] = [
        ("CalendarEventSetType", set_type),
        ("CalendarEventSetStatus", set_status),
        ("CalendarEventGetInvite", invite),
        ("CalendarEventGetSelectedInvite", selected_invite),
        ("CalendarEventGetTextures", textures),
        ("CalendarEventSetRepeatOption", set_repeat_option),
    ];
    for (name, function) in adapters {
        LuaApiMut::register_function(lua, name, function)?;
    }
    LuaApiMut::register_function(lua, "IsInArenaTeam", is_in_arena_team)
}

/// Build the draft members in a private table and publish them as globals.
/// `C_Calendar` itself does not gain them: the Wrath client has no such members.
fn register_shared_members(state: &mut LuaState) -> LuaResult<()> {
    let members = state.gc.alloc_table(rilua::vm::table::Table::new());
    state.push(Val::Table(members));
    super::create_event::register(state, members)?;
    super::register_editable_surface(state, members)?;
    super::event_submission::register(state, members)?;
    super::invite_directory::register(state, members)?;
    for (global, member) in SHARED_MEMBERS {
        let function = table_get(state, Val::Table(members), member);
        let globals = Val::Table(state.global);
        crate::lua_api::methods::table_set_static(state, globals, global, function);
    }
    state.pop();
    Ok(())
}

fn set_status(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: CalendarEventSetStatus(inviteIndex, status)";
    let index = read_invite_index(state, usage)?;
    let status = numeric_argument(state, 2)?.ok_or_else(|| plain_usage_error(state, usage))?;
    super::invite_actions::change_status(state, index, status as i32 - 1)
}
