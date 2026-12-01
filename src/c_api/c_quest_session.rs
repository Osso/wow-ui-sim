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

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct QuestSession {
    phase: Phase,
    pending: Command,
}

impl QuestSession {
    fn exists(self) -> bool {
        matches!(self.phase, Phase::Waiting | Phase::Member | Phase::Owner)
    }

    fn joined(self) -> bool {
        matches!(self.phase, Phase::Member | Phase::Owner)
    }

    fn can_start(self) -> bool {
        self.phase == Phase::Eligible && self.pending == Command::None
    }

    fn can_stop(self) -> bool {
        self.phase == Phase::Owner && self.pending == Command::None
    }

    // INFERRED (R88h144): the native offer tests Start, then Stop, then joined.
    fn available(self) -> Command {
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
pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let ns = super::ensure_namespace(state, "C_QuestSession")?;
    let queries: [(&str, rilua::RustFn); 7] = [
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
    for (name, query) in queries {
        table_set_rust_fn_static(state, ns, name, query)?;
    }
    Ok(())
}

fn push_read(state: &mut LuaState, read: fn(QuestSession) -> Val) -> LuaResult<u32> {
    let session = borrow_state(state)?.quest_session;
    state.push(read(session));
    Ok(1)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetQuestSession", set_session)
}

fn set_session(state: &mut LuaState) -> LuaResult<u32> {
    let phase = match String::from_stack(state, 1)?.as_str() {
        "none" => Phase::None,
        "eligible" => Phase::Eligible,
        "waiting" => Phase::Waiting,
        "member" => Phase::Member,
        "owner" => Phase::Owner,
        _ => return Err(runtime_error("SetQuestSession: unknown phase")),
    };
    let pending = match Option::<i32>::from_stack(state, 2)?.unwrap_or_default() {
        0 => Command::None,
        1 => Command::Start,
        2 => Command::Stop,
        _ => {
            return Err(runtime_error(
                "SetQuestSession: expected None, Start, or Stop",
            ));
        }
    };
    borrow_state_mut(state)?.quest_session = QuestSession { phase, pending };
    Ok(0)
}
