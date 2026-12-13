//! `C_Reincarnation` modeled state (all profiles).
//!
//! VERIFIED (R88ef, Retail 70688 / Forever 70707): `StartReincarnation`
//! requires `(guid, name, className, level)` and copies the fields into
//! client state; `GetReincarnatingCharacter` publishes those four fields.
//! VERIFIED (pinned Blizzard caches): Forever and PTR glue consumers unpack
//! `(guid, charName)` and `(guid, name, className, level)`; Mists, Era and
//! Anniversary select the same Classic consumers
//! (`Classic/GlueParent.lua:125-135` reads `IsReincarnating()`,
//! `Classic/HardcoreFrames.lua:88` unpacks four scalars,
//! `Classic/GameDialogDefs.lua:1094` and `Classic/CharacterSelect.lua:3788`
//! pass four scalars to Start, `Vanilla/CharacterCreate.lua:250` discards
//! the Stop result). No retail/Pin consumer reads Stop's return value.
//!
//! INFERRED (consumer-evidence policy, see docs/specs/reincarnation.md):
//! the base Lua workaround and base Forever Rust differed on second-start
//! and Start arity. Consumer evidence favors the scalar shape on every
//! profile. Forever keeps its base semantics (replace on second start,
//! zero returns, no Stop member); every other profile keeps the base
//! Lua boolean Start/Stop report (second start reports false) while
//! still replacing, per the scalar consumer shape. The inactive
//! getter publishes four nils.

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
    /// INFERRED: a start always replaces the active character. Forever
    /// consumers and the Forever lifecycle test require replacement; the
    /// base Lua first-start-wins rule has no selected consumer.
    fn start(&mut self, character: ReincarnatingCharacter) {
        self.active = true;
        self.character = Some(character);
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
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::WowForever {
        table_set_rust_fn_static(state, namespace, "StopReincarnation", stop_reincarnation)?;
    }
    table_set_rust_fn_static(state, namespace, "IsReincarnating", is_reincarnating)
}

fn start_reincarnation(state: &mut LuaState) -> LuaResult<u32> {
    let character = read_character(state)?;
    let was_active = borrow_state(state)?.reincarnation.active;
    borrow_state_mut(state)?.reincarnation.start(character);
    // INFERRED: Forever keeps its base zero-return arity; every other
    // profile keeps the base Lua boolean. No consumer reads the result.
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
        Ok(0)
    } else {
        state.push(Val::Bool(!was_active));
        Ok(1)
    }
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
