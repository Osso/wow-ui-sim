//! INFERRED: local community ticket management and supplied remote service replies.
use super::club_members::{
    authorize_mutation, build_member_info, fire_club_event, read_club, string_arg,
};
use super::club_model::{Club, Member};
use super::club_self_invitations::{InvitedClub, build_invited_club};
use super::helpers::set_table_array;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set,
};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};
use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Debug)]
struct Ticket {
    id: String,
    club_id: String,
    creator: Member,
    club_type: u8,
    allowed: u32,
    redeemed: u32,
    created: u64,
    expires: u64,
    stream: Option<u64>,
    cross_faction: Option<bool>,
}

#[derive(Clone, Debug)]
struct Reply {
    error: i32,
    club: Option<InvitedClub>,
    show_error: bool,
    cross_faction: Option<bool>,
}

#[derive(Clone, Debug, Default)]
pub(super) struct TicketState {
    tickets: Vec<Ticket>,
    permissions: BTreeMap<String, [bool; 3]>,
    offers: BTreeMap<String, Reply>,
    replies: BTreeMap<String, Reply>,
    /// Outbound service commands; remote membership is not fabricated.
    pub(super) requested: Vec<String>,
    pub(super) redeemed: Vec<String>,
}

impl TicketState {
    pub(super) fn privilege(&self, club: &str, field: &str) -> Option<bool> {
        let index = match field {
            "canGetTicket" => 0,
            "canCreateTicket" => 1,
            "canDestroyTicket" => 2,
            _ => return None,
        };
        Some(self.permissions.get(club).is_some_and(|flags| flags[index]))
    }

    pub(super) fn remove_club(&mut self, id: &str) {
        self.tickets.retain(|row| row.club_id != id);
        self.permissions.remove(id);
    }
}

pub(super) fn register(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    for (name, function) in [
        (
            "CreateTicket",
            create_ticket as fn(&mut LuaState) -> LuaResult<u32>,
        ),
        ("DestroyTicket", destroy_ticket),
        ("GetTickets", get_tickets),
        ("RequestTickets", request_tickets),
        ("RequestTicket", request_ticket),
        ("GetLastTicketResponse", get_response),
        ("RedeemTicket", redeem_ticket),
    ] {
        table_set_rust_fn_static(state, table, name, function)?;
    }
    Ok(())
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetClubTicketPrivileges", set_privileges)?
        .set_function("SetClubTicketOffer", set_offer)?
        .set_function("GetClubTicketRequests", get_requests)
}

fn set_privileges(state: &mut LuaState) -> LuaResult<u32> {
    let club = string_arg(state, 1)?;
    let flags = [
        bool::from_stack(state, 2)?,
        bool::from_stack(state, 3)?,
        bool::from_stack(state, 4)?,
    ];
    if read_club(state)?.is_none() {
        return Err(runtime_error("unknown club for ticket privileges"));
    }
    borrow_state_mut(state)?
        .clubs
        .tickets
        .permissions
        .insert(club, flags);
    Ok(0)
}

fn set_offer(state: &mut LuaState) -> LuaResult<u32> {
    let ticket = string_arg(state, 1)?;
    let error = i32::from_stack(state, 2)?;
    let show_error = bool::from_stack(state, 3)?;
    let club = read_offer_club(state)?;
    if error == 0 && club.is_none() {
        return Err(runtime_error(
            "successful ticket offer requires club information",
        ));
    }
    borrow_state_mut(state)?.clubs.tickets.offers.insert(
        ticket,
        Reply {
            error,
            club,
            show_error,
            cross_faction: None,
        },
    );
    Ok(0)
}

fn read_offer_club(state: &mut LuaState) -> LuaResult<Option<InvitedClub>> {
    let Some(id) = Option::<String>::from_stack(state, 4)? else {
        return Ok(None);
    };
    Ok(Some(InvitedClub {
        id,
        name: String::from_stack(state, 5)?,
        description: String::from_stack(state, 6)?,
        club_type: u8::try_from(u32::from_stack(state, 7)?)
            .map_err(|_| runtime_error("invalid club type"))?,
        avatar_id: u32::from_stack(state, 8)?,
        broadcast: String::from_stack(state, 9)?,
    }))
}

fn get_requests(state: &mut LuaState) -> LuaResult<u32> {
    let redemption = bool::from_stack(state, 1)?;
    let ids = {
        let sim = borrow_state(state)?;
        let tickets = &sim.clubs.tickets;
        if redemption {
            tickets.redeemed.clone()
        } else {
            tickets.requested.clone()
        }
    };
    let result = create_table(state);
    for (index, id) in ids.iter().enumerate() {
        let value = create_string(state, id);
        set_table_array(state, result, index as i64 + 1, value);
    }
    state.push(result);
    Ok(1)
}

fn ticket_club(state: &mut LuaState, privilege: &str) -> LuaResult<Option<Club>> {
    let club = read_club(state)?;
    let sim = borrow_state(state)?;
    Ok(club.filter(|club| sim.clubs.tickets.privilege(&club.id, privilege) == Some(true)))
}

fn unix_micros() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_micros() as u64
}

fn read_ticket(state: &mut LuaState, club: &Club) -> LuaResult<Option<Ticket>> {
    let Some(creator) = club.self_member().cloned() else {
        return Ok(None);
    };
    let allowed = Option::<u32>::from_stack(state, 2)?.unwrap_or(0);
    let duration = Option::<u32>::from_stack(state, 3)?;
    let stream = Option::<i64>::from_stack(state, 4)?
        .map(u64::try_from)
        .transpose()
        .map_err(|_| runtime_error("invalid stream ID"))?;
    let cross_faction = Option::<bool>::from_stack(state, 5)?;
    if stream.is_some_and(|id| !club.streams.iter().any(|row| row.id == id)) {
        return Ok(None);
    }
    let created = unix_micros();
    let expires = duration.map_or(0, |seconds| created + u64::from(seconds) * 1_000_000);
    Ok(Some(Ticket {
        id: borrow_state_mut(state)?.clubs.allocate_id("ticket"),
        club_id: club.id.clone(),
        creator,
        club_type: club.club_type,
        allowed,
        redeemed: 0,
        created,
        expires,
        stream,
        cross_faction,
    }))
}

fn create_ticket(state: &mut LuaState) -> LuaResult<u32> {
    if !authorize_mutation(state)? {
        return Ok(0);
    }
    let Some(club) = ticket_club(state, "canCreateTicket")? else {
        return Ok(0);
    };
    let Some(ticket) = read_ticket(state, &club)? else {
        return Ok(0);
    };
    borrow_state_mut(state)?
        .clubs
        .tickets
        .tickets
        .push(ticket.clone());
    let club_id = create_string(state, &club.id);
    let row = project_ticket(state, &ticket);
    fire_named_event_state(state, "CLUB_TICKET_CREATED", &[club_id, row]);
    Ok(0)
}

fn project_ticket(state: &mut LuaState, ticket: &Ticket) -> Val {
    let table = create_table(state);
    let id = create_string(state, &ticket.id);
    table_set(state, table, "ticketId", id);
    for (field, value) in [
        ("allowedRedeemCount", u64::from(ticket.allowed)),
        ("currentRedeemCount", u64::from(ticket.redeemed)),
        ("creationTime", ticket.created),
        ("expirationTime", ticket.expires),
    ] {
        table_set(state, table, field, Val::Num(value as f64));
    }
    if let Some(stream) = ticket.stream {
        table_set(state, table, "defaultStreamId", Val::Num(stream as f64));
    }
    let creator = build_member_info(state, &ticket.creator, ticket.club_type);
    table_set(state, table, "creator", creator);
    table
}

fn destroy_ticket(state: &mut LuaState) -> LuaResult<u32> {
    if !authorize_mutation(state)? {
        return Ok(0);
    }
    let id = string_arg(state, 2)?;
    if let Some(club) = ticket_club(state, "canDestroyTicket")? {
        let mut sim = borrow_state_mut(state)?;
        sim.clubs
            .tickets
            .tickets
            .retain(|ticket| ticket.club_id != club.id || ticket.id != id);
    }
    Ok(0)
}

fn ticket_active(ticket: &Ticket) -> bool {
    (ticket.expires == 0 || ticket.expires >= unix_micros())
        && (ticket.allowed == 0 || ticket.redeemed < ticket.allowed)
}

fn get_tickets(state: &mut LuaState) -> LuaResult<u32> {
    let club = string_arg(state, 1)?;
    let rows = {
        let sim = borrow_state(state)?;
        sim.clubs
            .tickets
            .tickets
            .iter()
            .filter(|row| sim.clubs.initialized && row.club_id == club && ticket_active(row))
            .cloned()
            .collect::<Vec<_>>()
    };
    let table = create_table(state);
    for (index, ticket) in rows.iter().enumerate() {
        let row = project_ticket(state, ticket);
        set_table_array(state, table, index as i64 + 1, row);
    }
    state.push(table);
    Ok(1)
}

fn request_tickets(state: &mut LuaState) -> LuaResult<u32> {
    if let Some(club) = ticket_club(state, "canGetTicket")? {
        fire_club_event(state, "CLUB_TICKETS_RECEIVED", &club.id);
    }
    Ok(0)
}

fn local_offer(clubs: &super::club_model::ClubState, id: &str) -> Option<Reply> {
    let ticket = clubs
        .tickets
        .tickets
        .iter()
        .find(|row| row.id == id && ticket_active(row))?;
    let club = clubs.clubs.get(&ticket.club_id)?;
    let broadcast = clubs
        .metadata
        .get(&club.id)
        .map(|meta| meta.broadcast.clone())
        .unwrap_or_default();
    Some(Reply {
        error: 0,
        show_error: false,
        cross_faction: ticket.cross_faction,
        club: Some(InvitedClub {
            id: club.id.clone(),
            name: club.name.clone(),
            description: club.description.clone(),
            broadcast,
            club_type: club.club_type,
            avatar_id: club.avatar_id,
        }),
    })
}

fn request_ticket(state: &mut LuaState) -> LuaResult<u32> {
    let id = string_arg(state, 1)?;
    let replied = {
        let mut sim = borrow_state_mut(state)?;
        if !sim.clubs.initialized {
            return Ok(0);
        }
        let local = local_offer(&sim.clubs, &id);
        let tickets = &mut sim.clubs.tickets;
        tickets.requested.push(id.clone());
        if let Some(reply) = tickets.offers.get(&id).cloned().or(local) {
            tickets.replies.insert(id.clone(), reply);
            true
        } else {
            false
        }
    };
    if replied {
        fire_club_event(state, "CLUB_TICKET_RECEIVED", &id);
    }
    Ok(0)
}

fn get_response(state: &mut LuaState) -> LuaResult<u32> {
    let id = string_arg(state, 1)?;
    let reply = {
        let sim = borrow_state(state)?;
        let tickets = &sim.clubs.tickets;
        sim.clubs
            .can_mutate()
            .then(|| tickets.replies.get(&id).cloned())
            .flatten()
    };
    let Some(reply) = reply else {
        return Ok(0);
    };
    let club = reply
        .club
        .as_ref()
        .map_or(Val::Nil, |club| build_invited_club(state, club));
    if let Some(cross_faction) = reply.cross_faction {
        if !matches!(club, Val::Nil) {
            table_set(state, club, "crossFaction", Val::Bool(cross_faction));
        }
    }
    state.push(Val::Num(f64::from(reply.error)));
    state.push(club);
    state.push(Val::Bool(reply.show_error));
    Ok(3)
}

fn redeem_ticket(state: &mut LuaState) -> LuaResult<u32> {
    if !authorize_mutation(state)? {
        return Ok(0);
    }
    let id = string_arg(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    let tickets = &mut sim.clubs.tickets;
    tickets.redeemed.push(id.clone());
    if let Some(row) = tickets
        .tickets
        .iter_mut()
        .find(|row| row.id == id && ticket_active(row))
    {
        row.redeemed += 1;
    }
    Ok(0)
}
