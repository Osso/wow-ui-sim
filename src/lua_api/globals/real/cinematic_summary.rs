//! VERIFIED: pr46-49-decomp-answers.md R88ap part A §1 (Retail 12.1.5).
//! INFERRED for Mists, Era and Anniversary: the summary of the movie that their manager
//! record names (`classic_cinematic`).
//! UNKNOWN: other start/finish effects and emitted events; none are invented.

#[cfg(modern_retail_api)]
use super::classic_cinematic::read_start_arguments;
use crate::lua_api::SimState;
use crate::lua_api::methods::borrow_state;
#[cfg(modern_retail_api)]
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::table_set_rust_fn_static;
mod inputs;
pub(crate) use inputs::admin_set_cinematic_summary;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    #[cfg(modern_retail_api)]
    {
        table_set_rust_fn_static(state, state.global, "CinematicStarted", started)?;
        table_set_rust_fn_static(state, state.global, "CinematicFinished", finished)?;
    }
    table_set_rust_fn_static(state, state.global, "GetCurrentCinematicSummary", summary)
}

#[cfg(modern_retail_api)]
fn started(state: &mut LuaState) -> LuaResult<u32> {
    let (_, movie_id) = read_start_arguments(state)?;
    // A negative ID has no movie row, as its unsigned form.
    borrow_state_mut(state)?.current_cinematic_id = movie_id as u32;
    Ok(0)
}

#[cfg(modern_retail_api)]
fn finished(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.current_cinematic_id = 0;
    Ok(0)
}

#[cfg(modern_retail_api)]
fn current_movie(sim: &SimState) -> u32 {
    sim.current_cinematic_id
}

#[cfg(classic_client_api)]
fn current_movie(sim: &SimState) -> u32 {
    sim.movie_playback.manager_movie_id.unwrap_or(0) as u32
}

fn summary(state: &mut LuaState) -> LuaResult<u32> {
    let text = {
        let sim = borrow_state(state)?;
        let movie = current_movie(&sim);
        (movie != 0)
            .then(|| sim.cinematic_summaries.get(&movie))
            .flatten()
            .and_then(|text| text.as_ref())
            .filter(|text| !text.is_empty())
            .cloned()
    };
    let value = match text {
        Some(text) => Val::Str(state.gc.intern_string(text.as_bytes())),
        None => Val::Nil,
    };
    state.push(value);
    Ok(1)
}
