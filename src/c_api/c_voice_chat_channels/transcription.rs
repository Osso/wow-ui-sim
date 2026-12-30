//! The transcription of one supplied voice channel.
//! INFERRED: the service accepts each request at once.

use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "ActivateChannelTranscription", activate)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "DeactivateChannelTranscription",
        deactivate,
    )
}

fn activate(state: &mut LuaState) -> LuaResult<u32> {
    set_transcribing(state, true)
}

fn deactivate(state: &mut LuaState) -> LuaResult<u32> {
    set_transcribing(state, false)
}

fn set_transcribing(state: &mut LuaState, transcribing: bool) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let mut channels = sim.voice_channels.iter_mut();
        channels
            .find(|channel| channel.channel_id == id)
            .is_some_and(|channel| {
                std::mem::replace(&mut channel.is_transcribing, transcribing) != transcribing
            })
    };
    if changed {
        dispatch_event_now(
            state,
            "VOICE_CHAT_CHANNEL_TRANSCRIBING_CHANGED",
            &[Val::Num(f64::from(id)), Val::Bool(transcribing)],
        )?;
    }
    Ok(0)
}
