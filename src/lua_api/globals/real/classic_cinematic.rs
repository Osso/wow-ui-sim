//! Classic cinematic start and completion state: Mists from R88aq; Era and
//! Anniversary INFERRED, they load the same Glue `MovieFrame.lua`.

use crate::c_api::helpers::bad_argument;
use crate::c_api::number_argument::{NumberKind, read_enum_number, read_usage_number};
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::state::{CinematicFinishRecord, CinematicRecord, MoviePlaybackState};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

const CINEMATIC_STARTED_USAGE: &str = "Usage: CinematicStarted(movieType, movieID [, canCancel])";
const CINEMATIC_TYPE_MIN: i32 = 0;
const CINEMATIC_TYPE_MAX: i32 = 3;
const GAME_MOVIE_TYPE: i32 = 1;

pub(crate) fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "CinematicStarted", cinematic_started)?;
    LuaApiMut::register_function(lua, "CinematicFinished", cinematic_finished)?;
    Ok(())
}

/// VERIFIED (R88aq): start a movie record and update the manager ID when this type was inactive.
fn cinematic_started(state: &mut LuaState) -> LuaResult<u32> {
    let (movie_type, movie_id) = read_start_arguments(state)?;
    let can_cancel = !matches!(stack_val(state, 3), Val::Bool(false));
    if movie_id == 0 {
        return Ok(0);
    }
    start_cinematic(
        &mut borrow_state_mut(state)?.movie_playback,
        movie_type,
        movie_id,
        can_cancel,
    );
    update_cinematic_observers();
    Ok(0)
}

/// VERIFIED (R88aq): completion always clears the manager ID; inactive types keep their record.
fn cinematic_finished(state: &mut LuaState) -> LuaResult<u32> {
    let movie_type = i32::from_stack(state, 1)?;
    let user_canceled = Option::<bool>::from_stack(state, 2)?.unwrap_or(false);
    let did_error = Option::<bool>::from_stack(state, 3)?.unwrap_or(false);
    finish_cinematic(
        &mut borrow_state_mut(state)?.movie_playback,
        movie_type,
        user_canceled,
        did_error,
    );
    Ok(0)
}

/// The type (0 to 3) and the movie ID. A type that is no number is 0 (answer 350).
pub(super) fn read_start_arguments(state: &LuaState) -> LuaResult<(i32, i32)> {
    let movie_type = read_enum_number(state, 1, CINEMATIC_STARTED_USAGE)?;
    if !(CINEMATIC_TYPE_MIN..=CINEMATIC_TYPE_MAX).contains(&movie_type) {
        return Err(bad_argument(1, "CinematicStarted", CINEMATIC_STARTED_USAGE));
    }
    let movie_id = read_usage_number(state, 2, NumberKind::Int32, CINEMATIC_STARTED_USAGE)?;
    Ok((movie_type, movie_id.trunc() as i32))
}

fn start_cinematic(
    playback: &mut MoviePlaybackState,
    movie_type: i32,
    movie_id: i32,
    can_cancel: bool,
) {
    let restarts_active_type = playback
        .cinematic_records
        .get(&movie_type)
        .is_some_and(|record| record.active);
    if restarts_active_type {
        finish_cinematic(playback, movie_type, false, false);
    } else {
        playback.manager_movie_id = Some(movie_id);
    }
    playback.cinematic_records.insert(
        movie_type,
        CinematicRecord {
            movie_type,
            movie_id,
            can_cancel,
            started_at: std::time::Instant::now(),
            active: true,
        },
    );
}

fn finish_cinematic(
    playback: &mut MoviePlaybackState,
    movie_type: i32,
    user_canceled: bool,
    did_error: bool,
) {
    record_cinematic_finish(playback, movie_type, user_canceled, did_error);
    update_cinematic_observers();
    if movie_type == GAME_MOVIE_TYPE {
        finish_game_movie_followup(playback);
    }
    playback.manager_movie_id = None;
}

/// UNKNOWN (R88aq-b): native observer effects are not modeled; no Lua event is synthesized.
fn update_cinematic_observers() {}

fn record_cinematic_finish(
    playback: &mut MoviePlaybackState,
    movie_type: i32,
    user_canceled: bool,
    did_error: bool,
) {
    let Some(record) = playback.cinematic_records.get_mut(&movie_type) else {
        return;
    };
    if !record.active {
        return;
    }
    record.active = false;
    playback.last_cinematic_finish = Some(CinematicFinishRecord {
        movie_type,
        elapsed: record.started_at.elapsed(),
        user_canceled,
        did_error,
    });
}

/// UNKNOWN (R88aq-b): the game-movie flag has no verified setter in this scope.
fn finish_game_movie_followup(playback: &mut MoviePlaybackState) {
    if !playback.game_movie_flag_set {
        return;
    }
    // Its state changes, cursor refresh, and STOP_MOVIE dispatch remain unmodeled.
}
