//! `C_Reincarnation` modeled state (Retail + Forever).
//!
//! VERIFIED (R88ef, Retail 70688 / Forever 70707): `StartReincarnation`
//! requires `(guid, name, className, level)` and copies the fields into
//! client state; `GetReincarnatingCharacter` publishes those four fields.
//! Forever glue consumers unpack `(guid, charName)` and
//! `(guid, name, className, level)` in that order. INFERRED: a second
//! start while active keeps the first character; `StopReincarnation`
//! publishes whether it cleared state; the inactive getter publishes
//! four nils. Native evidence for those three points is pending.

use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

#[derive(Default)]
pub(crate) struct ReincarnationState {
    active: bool,
    character: Option<ReincarnatingCharacter>,
}

struct ReincarnatingCharacter {
    guid: String,
    name: String,
    class_name: String,
    level: u32,
}

impl ReincarnationState {
    fn start(&mut self, character: ReincarnatingCharacter) -> bool {
        if self.active {
            return false;
        }
        self.active = true;
        self.character = Some(character);
        true
    }

    fn stop(&mut self) -> bool {
        let was_active = self.active;
        self.active = false;
        self.character = None;
        was_active
    }
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = super::ensure_namespace(state, "C_Reincarnation")?;
    table_set_rust_fn_static(state, namespace, "StartReincarnation", start_reincarnation)?;
    table_set_rust_fn_static(state, namespace, "GetReincarnatingCharacter", get_character)?;
    table_set_rust_fn_static(state, namespace, "StopReincarnation", stop_reincarnation)?;
    table_set_rust_fn_static(state, namespace, "IsReincarnating", is_reincarnating)
}

fn start_reincarnation(state: &mut LuaState) -> LuaResult<u32> {
    let character = read_character(state)?;
    let started = borrow_state_mut(state)?.reincarnation.start(character);
    state.push(Val::Bool(started));
    Ok(1)
}

fn stop_reincarnation(state: &mut LuaState) -> LuaResult<u32> {
    let stopped = borrow_state_mut(state)?.reincarnation.stop();
    state.push(Val::Bool(stopped));
    Ok(1)
}

fn read_character(state: &LuaState) -> LuaResult<ReincarnatingCharacter> {
    Ok(ReincarnatingCharacter {
        guid: String::from_stack(state, 1)?,
        name: String::from_stack(state, 2)?,
        class_name: String::from_stack(state, 3)?,
        level: u32::from_stack(state, 4)?,
    })
}

fn get_character(state: &mut LuaState) -> LuaResult<u32> {
    let character = borrow_state(state)?
        .reincarnation
        .character
        .as_ref()
        .map(|c| {
            (
                c.guid.clone(),
                c.name.clone(),
                c.class_name.clone(),
                c.level,
            )
        });
    let Some((guid, name, class_name, level)) = character else {
        for _ in 0..4 {
            state.push(Val::Nil);
        }
        return Ok(4);
    };
    let guid = create_string(state, &guid);
    state.push(guid);
    let name = create_string(state, &name);
    state.push(name);
    let class_name = create_string(state, &class_name);
    state.push(class_name);
    state.push(Val::Num(f64::from(level)));
    Ok(4)
}

fn is_reincarnating(state: &mut LuaState) -> LuaResult<u32> {
    let active = borrow_state(state)?.reincarnation.active;
    state.push(Val::Bool(active));
    Ok(1)
}
