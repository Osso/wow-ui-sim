//! The Wrath `Calendar*` event editor, served by the `C_Calendar` draft model.
//!
//! Wrath type and status indices are one higher than the `C_Calendar` enums
//! (`FrameXML/Constants.lua:376-397`).

use super::{CalendarInviteRecord, civil::numeric_argument, editable_reads::read_invite_index};
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::create_string;
use crate::lua_bridge::stack_val;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;

pub type Function = fn(&mut LuaState) -> LuaResult<u32>;

/// `Calendar*` names that take and return what the `C_Calendar` member does.
pub const SHARED_MEMBERS: [(&str, &str); 28] = [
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

pub fn set_type(state: &mut LuaState) -> LuaResult<u32> {
    let kind = numeric_argument(state, 1)?
        .filter(|kind| (1.0..=5.0).contains(kind))
        .ok_or_else(|| plain_usage_error(state, "Usage: CalendarEventSetType(eventType)"))?;
    super::editable_type::change_type(state, kind as u8 - 1)
}

/// name, level, className, classFilename, inviteStatus, modStatus, inviteIsMine,
/// inviteType. Nothing for a row that does not exist.
pub fn invite(state: &mut LuaState) -> LuaResult<u32> {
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
pub fn selected_invite(state: &mut LuaState) -> LuaResult<u32> {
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
pub fn textures(state: &mut LuaState) -> LuaResult<u32> {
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

pub fn set_repeat_option(state: &mut LuaState) -> LuaResult<u32> {
    let option = numeric_argument(state, 1)?
        .filter(|option| (1.0..=4.0).contains(option))
        .ok_or_else(|| plain_usage_error(state, "Usage: CalendarEventSetRepeatOption(option)"))?;
    borrow_state_mut(state)?.wrath_legacy.calendar.repeat_option = option as u8;
    Ok(0)
}

pub fn is_in_arena_team(state: &mut LuaState) -> LuaResult<u32> {
    let member = borrow_state(state)?.wrath_legacy.arena_teams.any();
    state.push(Val::Bool(member));
    Ok(1)
}
