//! Supplied web-ticket state read by `GetWebTicket`.
//!
//! VERIFIED consumer: `Blizzard_HelpFrame` (Retail and Forever TOC
//! `## AllowLoad: Game`) polls `GetWebTicket()` in
//! `HelpOpenWebTicketButton_OnUpdate` (HelpFrame.lua:177-186), discards
//! every return value, and reacts to the `UPDATE_WEB_TICKET` event payload
//! in `HelpOpenWebTicketButton_OnEvent`. Registration on Retail is
//! VERIFIED (secure-publication CSV 12.1.5.70688 `_G.GetWebTicket`, Game
//! context). With no supplied ticket the getter publishes one nil,
//! preserving the base contract asserted by
//! `tests/admin_pvp_guild_api.rs::test_get_web_ticket_returns_nil`.
//! Native return shape beyond the consumer's discard is UNKNOWN; the
//! supplied fields mirror the consumer's event payload names in order
//! (INFERRED source identity).

use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

#[derive(Debug, Default, Clone)]
pub(crate) struct WebTicketState {
    pub has_ticket: bool,
    pub num_tickets: i32,
    pub ticket_status: i32,
    pub case_index: i32,
    pub wait_time: i32,
    pub wait_msg: String,
    pub title: String,
    pub description: String,
}

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetWebTicket", get_web_ticket)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetWebTicketState", set_web_ticket_state)
}

fn get_web_ticket(state: &mut LuaState) -> LuaResult<u32> {
    let ticket = borrow_state(state)?.web_ticket.clone();
    if !ticket.has_ticket {
        state.push(Val::Nil);
        return Ok(1);
    }
    push_ticket_fields(state, &ticket);
    Ok(8)
}

fn push_ticket_fields(state: &mut LuaState, ticket: &WebTicketState) {
    state.push(Val::Bool(true));
    state.push(Val::Num(f64::from(ticket.num_tickets)));
    state.push(Val::Num(f64::from(ticket.ticket_status)));
    state.push(Val::Num(f64::from(ticket.case_index)));
    state.push(Val::Num(f64::from(ticket.wait_time)));
    let wait_msg = create_string(state, &ticket.wait_msg);
    state.push(wait_msg);
    let title = create_string(state, &ticket.title);
    state.push(title);
    let description = create_string(state, &ticket.description);
    state.push(description);
}

fn set_web_ticket_state(state: &mut LuaState) -> LuaResult<u32> {
    let has_ticket = bool::from_stack(state, 1)?;
    let num_tickets = integer_argument(state, 2, "numTickets")?;
    let ticket_status = integer_argument(state, 3, "ticketStatus")?;
    let case_index = integer_argument(state, 4, "caseIndex")?;
    let wait_time = integer_argument(state, 5, "waitTime")?;
    let wait_msg = string_argument(state, 6, "waitMsg")?;
    let title = string_argument(state, 7, "title")?;
    let description = string_argument(state, 8, "description")?;
    borrow_state_mut(state)?.web_ticket = WebTicketState {
        has_ticket,
        num_tickets,
        ticket_status,
        case_index,
        wait_time,
        wait_msg,
        title,
        description,
    };
    Ok(0)
}

fn integer_argument(state: &mut LuaState, index: i32, name: &str) -> LuaResult<i32> {
    let value = stack_val(state, index);
    let Val::Num(number) = rilua::table_security::unwrap_secret(state, value)? else {
        return Err(runtime_error(format!(
            "A_Admin.SetWebTicketState: {name} must be an integer"
        )));
    };
    if !number.is_finite()
        || number.fract() != 0.0
        || number < f64::from(i32::MIN)
        || number > f64::from(i32::MAX)
    {
        return Err(runtime_error(format!(
            "A_Admin.SetWebTicketState: {name} must be an integer"
        )));
    }
    Ok(number as i32)
}

fn string_argument(state: &mut LuaState, index: i32, name: &str) -> LuaResult<String> {
    let value = stack_val(state, index);
    let Val::Str(text) = rilua::table_security::unwrap_secret(state, value)? else {
        return Err(runtime_error(format!(
            "A_Admin.SetWebTicketState: {name} must be a string"
        )));
    };
    let bytes = state
        .gc
        .string_arena
        .get(text)
        .map(|entry| entry.data().to_vec())
        .unwrap_or_default();
    String::from_utf8(bytes)
        .map_err(|_| runtime_error(format!("A_Admin.SetWebTicketState: {name} must be UTF-8")))
}
