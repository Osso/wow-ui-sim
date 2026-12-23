//! INFERRED local invitation edits on the calendar draft.
use super::{CalendarInviteRecord, editable_access::can_edit, editable_reads::read_invite_index};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub(super) fn register(
    state: &mut LuaState,
    ns: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(state, ns, "EventCanEdit", event_can_edit)?;
    table_set_rust_fn_static(state, ns, "IsActionPending", action_pending)?;
    table_set_rust_fn_static(state, ns, "EventSelectInvite", select_invite)?;
    table_set_rust_fn_static(state, ns, "EventSortInvites", sort_invites)?;
    table_set_rust_fn_static(state, ns, "EventSetModerator", set_moderator)?;
    table_set_rust_fn_static(state, ns, "EventClearModerator", clear_moderator)?;
    table_set_rust_fn_static(state, ns, "EventSetInviteStatus", set_status)?;
    table_set_rust_fn_static(state, ns, "EventRemoveInvite", remove_invite)?;
    table_set_rust_fn_static(state, ns, "EventRemoveInviteByGuid", remove_by_guid)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
        builder
            .set_function("SetCalendarEventInvites", supply_invites)?
            .set_function("SetCalendarActionPending", supply_pending)?
            .set_function("SetCalendarDayEventRows", super::attendance::supply_rows)?
            .set_function(
                "SetCalendarInviteDirectory",
                super::invite_directory::supply_directory,
            )?
            .set_function(
                "SetCalendarEventDetails",
                super::supplemental_reads::supply_details,
            )
    } else {
        Ok(builder)
    }
}

fn supply_invites(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let invites: Vec<CalendarInviteRecord> = serde_json::from_str(&json)
        .map_err(|e| runtime_error(format!("SetCalendarEventInvites: {e}")))?;
    let mut host = borrow_state_mut(state)?;
    let event = host
        .calendar_context_policy
        .editable
        .as_mut()
        .ok_or_else(|| runtime_error("SetCalendarEventInvites requires an editable event"))?;
    event.invites = invites;
    event.selected_invite_id = None;
    Ok(0)
}

fn event_can_edit(state: &mut LuaState) -> LuaResult<u32> {
    let allowed = can_edit(&*borrow_state(state)?);
    state.push(Val::Bool(allowed));
    Ok(1)
}

fn action_pending(state: &mut LuaState) -> LuaResult<u32> {
    let pending = borrow_state(state)?.calendar_context_policy.action_pending;
    state.push(Val::Bool(pending));
    Ok(1)
}

fn supply_pending(state: &mut LuaState) -> LuaResult<u32> {
    let pending = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .calendar_context_policy
        .action_pending = pending;
    dispatch_event_now(state, "CALENDAR_ACTION_PENDING", &[Val::Bool(pending)])?;
    Ok(0)
}

fn select_invite(state: &mut LuaState) -> LuaResult<u32> {
    let index = read_invite_index(state, "EventSelectInvite(inviteIndex)")?;
    if let Some(event) = borrow_state_mut(state)?
        .calendar_context_policy
        .editable
        .as_mut()
    {
        event.selected_invite_id = index
            .and_then(|i| event.invites.get(i))
            .map(|row| row.invite_id.clone());
    }
    Ok(0)
}

fn sort_invites(state: &mut LuaState) -> LuaResult<u32> {
    let criterion = String::from_stack(state, 1)?;
    let reverse = bool::from_stack(state, 2)?;
    if !matches!(criterion.as_str(), "name" | "class" | "status") {
        return Err(runtime_error("EventSortInvites: invalid criterion"));
    }
    {
        let mut host = borrow_state_mut(state)?;
        let Some(event) = host.calendar_context_policy.editable.as_mut() else {
            return Ok(0);
        };
        let previous_direction = event.sort_criterion == criterion && event.sort_reverse;
        let descending = previous_direction ^ reverse;
        event
            .invites
            .sort_by(|a, b| compare_invites(a, b, &criterion, descending));
        event.sort_criterion = criterion;
        event.sort_reverse = descending;
    }
    publish_invite_change(state)
}

fn compare_invites(
    a: &CalendarInviteRecord,
    b: &CalendarInviteRecord,
    criterion: &str,
    reverse: bool,
) -> std::cmp::Ordering {
    let order = match criterion {
        "class" => a.class_name.cmp(&b.class_name),
        "status" => a.invite_status.cmp(&b.invite_status),
        _ => a.name.cmp(&b.name),
    };
    if reverse { order.reverse() } else { order }
}

fn set_moderator(state: &mut LuaState) -> LuaResult<u32> {
    change_moderator(state, "MODERATOR")
}

fn clear_moderator(state: &mut LuaState) -> LuaResult<u32> {
    change_moderator(state, "")
}

fn change_moderator(state: &mut LuaState, status: &str) -> LuaResult<u32> {
    let index = read_invite_index(state, "EventSet/ClearModerator(inviteIndex)")?;
    edit_invite(state, index, |row| row.mod_status = Some(status.into()))
}

fn set_status(state: &mut LuaState) -> LuaResult<u32> {
    let index = read_invite_index(state, "EventSetInviteStatus(eventIndex, status)")?;
    let status = i32::from_stack(state, 2)?;
    if !matches!(status, 1..=5 | 8) {
        return Err(runtime_error(
            "EventSetInviteStatus: unsupported invite status",
        ));
    }
    change_status(state, index, status)
}

/// Set the zero-based status of an invite that is not the creator.
pub(super) fn change_status(
    state: &mut LuaState,
    index: Option<usize>,
    status: i32,
) -> LuaResult<u32> {
    edit_invite(state, index, |row| row.invite_status = Some(status))
}

fn edit_invite(
    state: &mut LuaState,
    index: Option<usize>,
    edit: impl FnOnce(&mut CalendarInviteRecord),
) -> LuaResult<u32> {
    {
        let mut host = borrow_state_mut(state)?;
        if !can_edit(&host) {
            return Ok(0);
        }
        let event = host
            .calendar_context_policy
            .editable
            .as_mut()
            .expect("checked edit authority");
        let Some(row) = index.and_then(|i| event.invites.get_mut(i)) else {
            return Ok(0);
        };
        if row.mod_status.as_deref() == Some("CREATOR") {
            return Ok(0);
        }
        edit(row);
        event.dirty = true;
    }
    publish_invite_change(state)
}

fn remove_invite(state: &mut LuaState) -> LuaResult<u32> {
    let index = read_invite_index(state, "EventRemoveInvite(inviteIndex)")?;
    remove_matching(state, |i, _| Some(i) == index)
}

fn remove_by_guid(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    remove_matching(state, |_, row| row.guid == guid)
}

fn remove_matching(
    state: &mut LuaState,
    matches: impl Fn(usize, &CalendarInviteRecord) -> bool,
) -> LuaResult<u32> {
    {
        let mut host = borrow_state_mut(state)?;
        if !can_edit(&host) {
            return Ok(0);
        }
        let event = host
            .calendar_context_policy
            .editable
            .as_mut()
            .expect("checked edit authority");
        if !remove_invite_row(event, matches) {
            return Ok(0);
        }
    }
    publish_invite_change(state)
}

fn remove_invite_row(
    event: &mut super::CalendarEditableAccess,
    matches: impl Fn(usize, &CalendarInviteRecord) -> bool,
) -> bool {
    let Some(index) = event
        .invites
        .iter()
        .enumerate()
        .position(|(i, row)| matches(i, row))
    else {
        return false;
    };
    if event.invites[index].mod_status.as_deref() == Some("CREATOR") {
        return false;
    }
    let removed = event.invites.remove(index);
    if event.selected_invite_id.as_deref() == Some(removed.invite_id.as_str()) {
        event.selected_invite_id = None;
    }
    event.dirty = true;
    true
}

fn publish_invite_change(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_event_now(state, "CALENDAR_UPDATE_INVITE_LIST", &[Val::Bool(true)])?;
    Ok(0)
}

#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
#[test]
fn calendar_invite_edits_follow_selected_rows() {
    let env = crate::lua_api::WowLuaEnv::new().unwrap();
    env.exec(r#"
        assert(not C_Calendar.EventCanEdit())
        C_Calendar.CreatePlayerEvent()
        assert(C_Calendar.EventCanEdit())
        A_Admin.SetCalendarEventInvites('[{"inviteId":"a","name":"Zora","guid":"Player-1-00000001","inviteStatus":0,"modStatus":""},{"inviteId":"b","name":"Aria","guid":"Player-1-00000002","inviteStatus":0,"modStatus":""}]')
        C_Calendar.EventSelectInvite(1)
        assert(C_Calendar.EventGetSelectedInvite() == 1)
        C_Calendar.EventSortInvites('name', false)
        assert(C_Calendar.EventGetInvite(1).name == 'Aria' and C_Calendar.EventGetSelectedInvite() == 2)
        C_Calendar.EventSortInvites('name', true)
        assert(C_Calendar.EventGetInvite(1).name == 'Zora' and C_Calendar.EventGetSelectedInvite() == 1)
        C_Calendar.EventSetModerator(1)
        C_Calendar.EventSetModerator(2)
        C_Calendar.EventClearModerator(1)
        assert(C_Calendar.EventGetInvite(1).modStatus == '' and C_Calendar.EventGetInvite(2).modStatus == 'MODERATOR')
        C_Calendar.EventSetInviteStatus(1, 3)
        C_Calendar.EventSetInviteStatus(2, 8)
        assert(C_Calendar.EventGetInvite(1).inviteStatus == 3 and C_Calendar.EventGetInvite(2).inviteStatus == 8)
        C_Calendar.EventRemoveInviteByGuid('Player-1-00000002')
        assert(C_Calendar.GetNumInvites() == 1 and C_Calendar.EventGetInvite(1).name == 'Zora')
        C_Calendar.EventRemoveInvite(1)
        assert(C_Calendar.GetNumInvites() == 0)
    "#).unwrap();
}

#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
#[test]
fn calendar_pending_reflects_server_observation() {
    let env = crate::lua_api::WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(not C_Calendar.IsActionPending())
        A_Admin.SetCalendarActionPending(true)
        assert(C_Calendar.IsActionPending())
        A_Admin.SetCalendarActionPending(false)
        assert(not C_Calendar.IsActionPending())
    "#,
    )
    .unwrap();
}
