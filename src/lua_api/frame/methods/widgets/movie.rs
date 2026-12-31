//! MovieFrame subtitle preferences and the movie-handle lifecycle (R88ao, clean room answer 546).
//! Contract: docs/specs/movie-start.md.

#[cfg(not(feature = "client-wrath"))]
use crate::c_api::helpers::usage_text;
#[cfg(not(feature = "client-wrath"))]
use crate::c_api::number_argument::read_usage_number;
use crate::c_api::number_argument::{NumberKind, read_number};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, frame_id_from_stack};
use crate::lua_api::state::MoviePlaybackState;
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val, runtime_error};
use sim_data_profile::movies::MOVIES;

const MOVIE_SUCCESS_CODE: u32 = 0;
const MOVIE_MISSING_RECORD_CODE: u32 = 2;
const MOVIE_OPEN_FAILED_CODE: u32 = 4;
const MOVIE_MAX_RESULT_CODE: u32 = MOVIE_OPEN_FAILED_CODE;
const START_MOVIE_USAGE: &str =
    "Usage: local success, returnCode = self:StartMovie(movieID [, looping])";
#[cfg(not(feature = "client-wrath"))]
const START_MOVIE_BY_NAME_USAGE: &str =
    "Usage: local success, returnCode = self:StartMovieByName(movieName [, looping, resolution])";

fn enable_subtitles(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let enabled = match stack_val(state, 2) {
        Val::Bool(value) => value,
        value => {
            return Err(runtime_error(format!(
                "EnableSubtitles expected boolean at argument 2, got {}",
                value.type_name()
            )));
        }
    };
    let mut sim = borrow_state_mut(state)?;
    let frame = sim
        .widgets
        .get_mut(id)
        .ok_or_else(|| runtime_error("EnableSubtitles requires a MovieFrame"))?;
    if frame.object_type_name.as_deref() != Some("MovieFrame") {
        return Err(runtime_error("EnableSubtitles requires a MovieFrame"));
    }
    frame.movie_subtitles_enabled = enabled;
    Ok(0)
}

/// The start result of a movie. Nothing plays, so the optional `looping` has no effect.
fn start_movie(state: &mut LuaState) -> LuaResult<u32> {
    let frame_id = frame_id_from_stack(state, 1)?;
    let movie_id = read_number(state, 2, "StartMovie", NumberKind::Int32, START_MOVIE_USAGE)?;
    require_movie_frame(state, frame_id, "StartMovie")?;
    let mut sim = borrow_state_mut(state)?;
    // A negative ID has no movie row, as its unsigned form.
    let result_code = start_result(&sim.movie_playback, movie_id.trunc() as i32 as u32);
    if result_code > MOVIE_MAX_RESULT_CODE {
        return Err(runtime_error(
            "StartMovie host result code must be between 0 and 4",
        ));
    }
    if leaves_a_player(result_code) {
        sim.movie_playback.active_handles.insert(frame_id);
    }
    drop(sim);
    state.push(Val::Bool(result_code == MOVIE_SUCCESS_CODE));
    state.push(Val::Num(f64::from(result_code)));
    Ok(2)
}

/// VERIFIED (clean-room answer 651m): the client looks for no file and starts no movie, but always
/// reports a start.
#[cfg(not(feature = "client-wrath"))]
fn start_movie_by_name(state: &mut LuaState) -> LuaResult<u32> {
    let frame_id = frame_id_from_stack(state, 1)?;
    usage_text(state, 2, START_MOVIE_BY_NAME_USAGE)?;
    if !stack_val(state, 4).is_nil() {
        read_usage_number(state, 4, NumberKind::Int32, START_MOVIE_BY_NAME_USAGE)?;
    }
    require_movie_frame(state, frame_id, "StartMovieByName")?;
    state.push(Val::Bool(true));
    state.push(Val::Num(f64::from(MOVIE_SUCCESS_CODE)));
    Ok(2)
}

/// The supplied result of the host. Without one the file of a known movie is absent, because the
/// simulator has no video.
fn start_result(playback: &MoviePlaybackState, movie_id: u32) -> u32 {
    let absent = match MOVIES.binary_search(&movie_id) {
        Ok(_) => MOVIE_OPEN_FAILED_CODE,
        Err(_) => MOVIE_MISSING_RECORD_CODE,
    };
    let supplied = playback.start_results.get(&movie_id).copied();
    supplied.unwrap_or(absent)
}

/// A start that fails after the file was opened leaves a player, which `StopMovie` finishes
/// (R88ao). INFERRED: without a record or an open file there is no player.
fn leaves_a_player(result_code: u32) -> bool {
    !matches!(
        result_code,
        MOVIE_MISSING_RECORD_CODE | MOVIE_OPEN_FAILED_CODE
    )
}

fn stop_movie(state: &mut LuaState) -> LuaResult<u32> {
    let frame_id = frame_id_from_stack(state, 1)?;
    require_movie_frame(state, frame_id, "StopMovie")?;
    if queue_movie_finish(state, frame_id)? {
        dispatch_pending_movie_finishes(state)?;
    }
    Ok(0)
}

fn require_movie_frame(state: &LuaState, frame_id: u64, method: &str) -> LuaResult<()> {
    let sim = borrow_state(state)?;
    let is_movie_frame = sim
        .widgets
        .get(frame_id)
        .is_some_and(|frame| frame.object_type_name.as_deref() == Some("MovieFrame"));
    if is_movie_frame {
        Ok(())
    } else {
        Err(runtime_error(format!("{method} requires a MovieFrame")))
    }
}

fn queue_movie_finish(state: &mut LuaState, frame_id: u64) -> LuaResult<bool> {
    let mut sim = borrow_state_mut(state)?;
    let playback = &mut sim.movie_playback;
    if !playback.active_handles.remove(&frame_id) {
        return Ok(false);
    }
    playback.pending_finishes.push_back(frame_id);
    if playback.dispatching_finish {
        return Ok(false);
    }
    playback.dispatching_finish = true;
    Ok(true)
}

fn pop_movie_finish(state: &mut LuaState) -> LuaResult<Option<u64>> {
    let mut sim = borrow_state_mut(state)?;
    let frame_id = sim.movie_playback.pending_finishes.pop_front();
    if frame_id.is_none() {
        sim.movie_playback.dispatching_finish = false;
    }
    Ok(frame_id)
}

fn dispatch_pending_movie_finishes(state: &mut LuaState) -> LuaResult<()> {
    while let Some(frame_id) = pop_movie_finish(state)? {
        if let Err(error) = crate::lua_api::script_helpers::dispatch_script_state(
            state,
            frame_id,
            "OnMovieFinished",
            &[],
        ) {
            borrow_state_mut(state)?.movie_playback.dispatching_finish = false;
            return Err(error);
        }
    }
    Ok(())
}

pub(super) fn register_movie(state: &mut LuaState, metatable: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, metatable, "EnableSubtitles", enable_subtitles)?;
    table_set_rust_fn_static(state, metatable, "StartMovie", start_movie)?;
    #[cfg(not(feature = "client-wrath"))]
    table_set_rust_fn_static(state, metatable, "StartMovieByName", start_movie_by_name)?;
    table_set_rust_fn_static(state, metatable, "StopMovie", stop_movie)
}
