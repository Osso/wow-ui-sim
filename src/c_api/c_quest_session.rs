//! Host-observed Quest Session eligibility, lifecycle, and pending commands.

use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

// Retail 70783 and Forever 70707 QuestSessionConstantsDocumentation.lua:13–16.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Command {
    #[default]
    None = 0,
    Start = 1,
    Stop = 2,
    Active = 3,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Phase {
    #[default]
    None,
    Eligible,
    Waiting,
    Member,
    Owner,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct QuestSession {
    phase: Phase,
    pending: Command,
    enabled: bool,
    begin_details: Option<BeginDetails>,
    begin_response: Option<bool>,
}

#[derive(Clone, Debug)]
struct BeginDetails {
    name: String,
    guid: String,
}

impl QuestSession {
    fn exists(&self) -> bool {
        matches!(self.phase, Phase::Waiting | Phase::Member | Phase::Owner)
    }

    fn joined(&self) -> bool {
        matches!(self.phase, Phase::Member | Phase::Owner)
    }

    fn can_start(&self) -> bool {
        self.enabled && self.phase == Phase::Eligible && self.pending == Command::None
    }

    fn can_stop(&self) -> bool {
        self.enabled && self.phase == Phase::Owner && self.pending == Command::None
    }

    // INFERRED (R88h144): the native offer tests Start, then Stop, then joined.
    fn available(&self) -> Command {
        if !self.enabled {
            return Command::None;
        }
        if self.can_start() {
            Command::Start
        } else if self.can_stop() {
            Command::Stop
        } else if self.joined() {
            Command::Active
        } else {
            Command::None
        }
    }
}

// QuestSessionDocumentation.lua:10–100, Retail 70783 and Forever 70707.
const QUERIES: [(&str, rilua::RustFn); 7] = [
    ("CanStart", |s| push_read(s, |q| Val::Bool(q.can_start()))),
    ("CanStop", |s| push_read(s, |q| Val::Bool(q.can_stop()))),
    ("Exists", |s| push_read(s, |q| Val::Bool(q.exists()))),
    ("HasJoined", |s| push_read(s, |q| Val::Bool(q.joined()))),
    ("HasPendingCommand", |s| {
        push_read(s, |q| Val::Bool(q.pending != Command::None))
    }),
    ("GetPendingCommand", |s| {
        push_read(s, |q| Val::Num(q.pending as u8 as f64))
    }),
    ("GetAvailableSessionCommand", |s| {
        push_read(s, |q| Val::Num(q.available() as u8 as f64))
    }),
];

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let ns = super::ensure_namespace(state, "C_QuestSession")?;
    for (name, query) in QUERIES {
        table_set_rust_fn_static(state, ns, name, query)?;
    }
    table_set_rust_fn_static(state, ns, "GetProposedMaxLevelForSession", proposed_level)?;
    table_set_rust_fn_static(state, ns, "GetSessionBeginDetails", begin_details)?;
    table_set_rust_fn_static(state, ns, "RequestSessionStart", request_start)?;
    table_set_rust_fn_static(state, ns, "RequestSessionStop", request_stop)?;
    table_set_rust_fn_static(state, ns, "SendSessionBeginResponse", send_begin_response)?;
    table_set_rust_fn_static(
        state,
        ns,
        "SetQuestIsSuperTracked",
        super::c_super_track::set_quest_is_super_tracked,
    )?;
    // INFERRED: the setter above and this query use the one super-tracked quest.
    table_set_rust_fn_static(
        state,
        ns,
        "GetSuperTrackedQuest",
        super::c_super_track::quest_id,
    )
}

// INFERRED simulator policy: use the lowest modeled party level. R88h147
// verifies that the native 70688 query also uses tuning inputs we do not model.
fn proposed_level(state: &mut LuaState) -> LuaResult<u32> {
    let level = {
        let sim = borrow_state(state)?;
        let player = sim.player.level;
        if sim.party_group_active {
            sim.party_members
                .iter()
                .map(|member| member.level)
                .fold(player, i32::min)
        } else {
            player
        }
    };
    state.push(Val::Num(f64::from(level)));
    Ok(1)
}

// INFERRED (R88h144): an eligible request records Start, not a created session.
// The host still supplies session lifecycle changes and events separately.
fn request_start(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let session = &mut sim.quest_session;
    if session.can_start() {
        session.pending = Command::Start;
    }
    Ok(0)
}

// INFERRED: stopping, like starting, waits for a host lifecycle response.
fn request_stop(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let session = &mut sim.quest_session;
    if session.can_stop() {
        session.pending = Command::Stop;
    }
    Ok(0)
}

fn push_read(state: &mut LuaState, read: fn(&QuestSession) -> Val) -> LuaResult<u32> {
    let value = read(&borrow_state(state)?.quest_session);
    state.push(value);
    Ok(1)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetQuestSession", set_session)?
        .set_function("SetQuestSessionBeginDetails", set_begin_details)?
        .set_function("GetQuestSessionBeginResponse", get_begin_response)
}

fn set_session(state: &mut LuaState) -> LuaResult<u32> {
    let phase = input_phase(state)?;
    let pending = input_pending(state)?;
    let enabled = Option::<bool>::from_stack(state, 3)?.unwrap_or(true);
    let mut sim = borrow_state_mut(state)?;
    let session = &mut sim.quest_session;
    session.phase = phase;
    session.pending = pending;
    session.enabled = enabled;
    if phase == Phase::None {
        session.begin_details = None;
    }
    Ok(0)
}

fn input_phase(state: &mut LuaState) -> LuaResult<Phase> {
    Ok(match String::from_stack(state, 1)?.as_str() {
        "none" => Phase::None,
        "eligible" => Phase::Eligible,
        "waiting" => Phase::Waiting,
        "member" => Phase::Member,
        "owner" => Phase::Owner,
        _ => return Err(runtime_error("SetQuestSession: unknown phase")),
    })
}

fn input_pending(state: &mut LuaState) -> LuaResult<Command> {
    Ok(
        match Option::<i32>::from_stack(state, 2)?.unwrap_or_default() {
            0 => Command::None,
            1 => Command::Start,
            2 => Command::Stop,
            _ => {
                return Err(runtime_error(
                    "SetQuestSession: expected None, Start, or Stop",
                ));
            }
        },
    )
}

fn begin_details(state: &mut LuaState) -> LuaResult<u32> {
    let details = borrow_state(state)?.quest_session.begin_details.clone();
    let value = match details {
        Some(details) => TableBuilder::new(state)
            .set("name", details.name)?
            .set("guid", details.guid)?
            .build(),
        None => Val::Nil,
    };
    state.push(value);
    Ok(1)
}

fn set_begin_details(state: &mut LuaState) -> LuaResult<u32> {
    let details = match Option::<String>::from_stack(state, 1)? {
        Some(name) => Some(BeginDetails {
            name,
            guid: String::from_stack(state, 2)?,
        }),
        None => None,
    };
    let mut sim = borrow_state_mut(state)?;
    sim.quest_session.begin_details = details;
    sim.quest_session.begin_response = None;
    Ok(0)
}

// Retail/Forever/PTR QuestSessionDocumentation.lua:109.
fn send_begin_response(state: &mut LuaState) -> LuaResult<u32> {
    let response = bool::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if sim.quest_session.begin_details.is_some() {
        sim.quest_session.begin_response = Some(response);
    }
    Ok(0)
}

fn get_begin_response(state: &mut LuaState) -> LuaResult<u32> {
    push_read(state, |q| q.begin_response.map_or(Val::Nil, Val::Bool))
}
