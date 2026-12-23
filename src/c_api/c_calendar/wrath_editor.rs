//! The Wrath `Calendar*` event editor, served by the `C_Calendar` draft model.
//!
//! Wrath type and status indices are one higher than the `C_Calendar` enums
//! (`FrameXML/Constants.lua:376-397`).

use super::{CalendarInviteRecord, civil::numeric_argument, editable_reads::read_invite_index};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, table_get};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

type Function = fn(&mut LuaState) -> LuaResult<u32>;

/// `Calendar*` names that take and return what the `C_Calendar` member does.
const SHARED_MEMBERS: [(&str, &str); 28] = [
    ("CalendarNewEvent", "CreatePlayerEvent"),
    ("CalendarNewGuildEvent", "CreateGuildSignUpEvent"),
    (
        "CalendarNewGuildAnnouncement",
        "CreateGuildAnnouncementEvent",
    ),
    ("CalendarEventSetTitle", "EventSetTitle"),
    ("CalendarEventSetDescription", "EventSetDescription"),
    ("CalendarEventSetDate", "EventSetDate"),
    ("CalendarEventSetTime", "EventSetTime"),
    ("CalendarEventSetTextureID", "EventSetTextureID"),
    ("CalendarEventSetAutoApprove", "EventSetAutoApprove"),
    ("CalendarEventClearAutoApprove", "EventClearAutoApprove"),
    ("CalendarEventSetLocked", "EventSetLocked"),
    ("CalendarEventClearLocked", "EventClearLocked"),
    ("CalendarEventSetModerator", "EventSetModerator"),
    ("CalendarEventClearModerator", "EventClearModerator"),
    ("CalendarEventRemoveInvite", "EventRemoveInvite"),
    ("CalendarEventSelectInvite", "EventSelectInvite"),
    ("CalendarEventSortInvites", "EventSortInvites"),
    ("CalendarEventInvite", "EventInvite"),
    ("CalendarEventCanEdit", "EventCanEdit"),
    ("CalendarEventGetCalendarType", "EventGetCalendarType"),
    ("CalendarEventGetNumInvites", "GetNumInvites"),
    (
        "CalendarEventGetInviteSortCriterion",
        "EventGetInviteSortCriterion",
    ),
    (
        "CalendarEventHaveSettingsChanged",
        "EventHaveSettingsChanged",
    ),
    ("CalendarAddEvent", "AddEvent"),
    ("CalendarUpdateEvent", "UpdateEvent"),
    ("CalendarCanAddEvent", "CanAddEvent"),
    ("CalendarIsActionPending", "IsActionPending"),
    ("CalendarMassInviteGuild", "MassInviteGuild"),
];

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

fn set_type(state: &mut LuaState) -> LuaResult<u32> {
    let kind = numeric_argument(state, 1)?
        .filter(|kind| (1.0..=5.0).contains(kind))
        .ok_or_else(|| runtime_error("Usage: CalendarEventSetType(eventType)"))?;
    super::editable_type::change_type(state, kind as u8 - 1)
}

fn set_status(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: CalendarEventSetStatus(inviteIndex, status)";
    let index = read_invite_index(state, usage)?;
    let status = numeric_argument(state, 2)?.ok_or_else(|| runtime_error(usage))?;
    super::invite_actions::change_status(state, index, status as i32 - 1)
}

/// name, level, className, classFilename, inviteStatus, modStatus, inviteIsMine,
/// inviteType. Nothing for a row that does not exist.
fn invite(state: &mut LuaState) -> LuaResult<u32> {
    let index = read_invite_index(state, "Usage: CalendarEventGetInvite(inviteIndex)")?;
    let record = {
        let host = borrow_state(state)?;
        index
            .and_then(|index| {
                let event = host.calendar_context_policy.editable.as_ref()?;
                event.invites.get(index)
            })
            .cloned()
    };
    let Some(record) = record else {
        return Ok(0);
    };
    push_invite(state, &record);
    Ok(8)
}

fn push_text(state: &mut LuaState, text: Option<&str>) {
    let value = create_string(state, text.unwrap_or_default());
    state.push(value);
}

fn push_invite(state: &mut LuaState, record: &CalendarInviteRecord) {
    push_text(state, record.name.as_deref());
    state.push(Val::Num(record.level));
    push_text(state, record.class_name.as_deref());
    push_text(state, record.class_filename.as_deref());
    let status = record.invite_status.unwrap_or(0) + 1;
    state.push(Val::Num(status.into()));
    push_text(state, record.mod_status.as_deref());
    state.push(Val::Bool(record.invite_is_mine));
    state.push(Val::Num((record.invite_type + 1).into()));
}

/// One-based row of the selected invite, or 0.
fn selected_invite(state: &mut LuaState) -> LuaResult<u32> {
    let row = {
        let host = borrow_state(state)?;
        host.calendar_context_policy
            .editable
            .as_ref()
            .and_then(|event| {
                let selected = event.selected_invite_id.as_ref()?;
                event
                    .invites
                    .iter()
                    .position(|invite| &invite.invite_id == selected)
            })
            .map_or(0, |index| index + 1)
    };
    state.push(Val::Num(row as f64));
    Ok(1)
}

/// title, texture, expansionLevel, difficultyName for each raid or dungeon.
fn textures(state: &mut LuaState) -> LuaResult<u32> {
    let list = match stack_val(state, 1) {
        Val::Num(kind) if kind == 1.0 => Some(0),
        Val::Num(kind) if kind == 2.0 => Some(1),
        _ => None,
    };
    let rows = match list {
        Some(list) => borrow_state(state)?.calendar_texture_lists[list].clone(),
        None => Vec::new(),
    };
    for row in &rows {
        push_text(state, Some(&row.title));
        state.push(Val::Num(row.icon_texture.into()));
        state.push(Val::Num(row.expansion_level.into()));
        push_text(state, None);
    }
    Ok(rows.len() as u32 * 4)
}

fn set_repeat_option(state: &mut LuaState) -> LuaResult<u32> {
    let option = numeric_argument(state, 1)?
        .filter(|option| (1.0..=4.0).contains(option))
        .ok_or_else(|| runtime_error("Usage: CalendarEventSetRepeatOption(option)"))?;
    borrow_state_mut(state)?.wrath_legacy.calendar.repeat_option = option as u8;
    Ok(0)
}

fn is_in_arena_team(state: &mut LuaState) -> LuaResult<u32> {
    let member = borrow_state(state)?.wrath_legacy.calendar.in_arena_team;
    state.push(Val::Bool(member));
    Ok(1)
}
