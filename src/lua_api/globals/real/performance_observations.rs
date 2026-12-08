//! Host-supplied frame profiling and asset download observations.

use crate::lua_api::methods::{borrow_state, borrow_state_mut, frame_id_from_stack};
use crate::lua_api::performance_inputs::MovieDownloadProgress;
use crate::lua_bridge::{TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    // Both pins: PerformanceDocumentation.lua:50, StreamingDocumentation.lua:28,
    // MovieDocumentation.lua:20.
    table_set_rust_fn_static(state, state.global, "GetFrameCPUUsage", frame_usage)?;
    // Both pins: StreamingDocumentation.lua:19,37.
    table_set_rust_fn_static(
        state,
        state.global,
        "GetFileStreamingStatus",
        file_streaming_status,
    )?;
    table_set_rust_fn_static(
        state,
        state.global,
        "GetBackgroundLoadingStatus",
        background_loading_status,
    )?;
    table_set_rust_fn_static(
        state,
        state.global,
        "GetDownloadedPercentage",
        downloaded_percentage,
    )?;
    #[cfg(feature = "client-wowforever")]
    register_available_bandwidth(state)?;
    register_movie_observations(state)
}

#[cfg(feature = "client-wowforever")]
fn register_available_bandwidth(state: &mut LuaState) -> LuaResult<()> {
    // Forever StreamingDocumentation.lua:10–16.
    table_set_rust_fn_static(
        state,
        state.global,
        "GetAvailableBandwidth",
        read_available_bandwidth,
    )
}

#[cfg(feature = "client-wowforever")]
fn read_available_bandwidth(state: &mut LuaState) -> LuaResult<u32> {
    let rate = borrow_state(state)?.performance_inputs.available_bandwidth;
    state.push(Val::Num(rate));
    Ok(1)
}

#[cfg(feature = "client-wowforever")]
fn set_available_bandwidth(state: &mut LuaState) -> LuaResult<u32> {
    let rate = nonnegative_number(stack_val(state, 1))?;
    borrow_state_mut(state)?
        .performance_inputs
        .available_bandwidth = rate;
    Ok(0)
}

fn register_movie_observations(state: &mut LuaState) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        state.global,
        "GetMovieDownloadProgress",
        movie_download,
    )?;
    #[cfg(feature = "client-retail")]
    register_movie_controls(state)?;
    Ok(())
}

#[cfg(feature = "client-retail")]
fn register_movie_controls(state: &mut LuaState) -> LuaResult<()> {
    // Retail MovieDocumentation.lua:10,37,52,82.
    table_set_rust_fn_static(state, state.global, "IsMovieLocal", is_movie_local)?;
    table_set_rust_fn_static(state, state.global, "IsMoviePlayable", is_movie_playable)?;
    table_set_rust_fn_static(state, state.global, "PreloadMovie", preload_movie)?;
    table_set_rust_fn_static(state, state.global, "CancelPreloadingMovie", pause_movie)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    let builder = builder
        .set_function("SetFrameCPUUsage", set_frame_usage)?
        .set_function("SetDownloadedPercentage", set_downloaded_percentage)?
        .set_function("SetMovieDownloadProgress", set_movie_download)?;
    #[cfg(feature = "client-wowforever")]
    let builder = builder.set_function("SetAvailableBandwidth", set_available_bandwidth)?;
    Ok(builder)
}

fn frame_key(state: &LuaState) -> LuaResult<(u64, bool)> {
    let id = frame_id_from_stack(state, 1)?;
    let include_children = match stack_val(state, 2) {
        Val::Nil => false,
        Val::Bool(value) => value,
        _ => {
            return Err(runtime_error(
                "frame usage: includeChildren must be boolean",
            ));
        }
    };
    Ok((id, include_children))
}

fn frame_usage(state: &mut LuaState) -> LuaResult<u32> {
    let key = frame_key(state)?;
    let (time, count) = borrow_state(state)?
        .performance_inputs
        .frame_usage
        .get(&key)
        .copied()
        .unwrap_or_default();
    state.push(Val::Num(time));
    state.push(Val::Num(count));
    Ok(2)
}

fn set_frame_usage(state: &mut LuaState) -> LuaResult<u32> {
    let key = frame_key(state)?;
    let time = nonnegative_number(stack_val(state, 3))?;
    let count = unsigned_exact_number(stack_val(state, 4))?;
    borrow_state_mut(state)?
        .performance_inputs
        .frame_usage
        .insert(key, (time, count));
    Ok(0)
}

fn file_streaming_status(state: &mut LuaState) -> LuaResult<u32> {
    let status = borrow_state(state)?
        .performance_inputs
        .file_streaming_status;
    state.push(Val::Num(f64::from(status)));
    Ok(1)
}

fn background_loading_status(state: &mut LuaState) -> LuaResult<u32> {
    let status = borrow_state(state)?
        .performance_inputs
        .background_loading_status;
    state.push(Val::Num(f64::from(status)));
    Ok(1)
}

fn downloaded_percentage(state: &mut LuaState) -> LuaResult<u32> {
    // Preserve the fully cached simulator's previous stock scenario.
    let percentage = borrow_state(state)?
        .performance_inputs
        .download_percentage
        .unwrap_or(1.0);
    state.push(Val::Num(percentage));
    Ok(1)
}

fn set_downloaded_percentage(state: &mut LuaState) -> LuaResult<u32> {
    let percentage = nonnegative_number(stack_val(state, 1))?;
    if percentage > 1.0 {
        return Err(runtime_error(
            "A_Admin.SetDownloadedPercentage: expected fraction 0 through 1",
        ));
    }
    borrow_state_mut(state)?
        .performance_inputs
        .download_percentage = Some(percentage);
    Ok(0)
}

fn movie_id(state: &LuaState) -> LuaResult<i32> {
    const ERROR: &str = "movie download: expected positive integral movie ID";
    let value = unsigned_exact_number(stack_val(state, 1))?;
    if value == 0.0 || value > f64::from(i32::MAX) {
        return Err(runtime_error(ERROR));
    }
    Ok(value as i32)
}

fn movie_download(state: &mut LuaState) -> LuaResult<u32> {
    let id = movie_id(state)?;
    let row = borrow_state(state)?
        .performance_inputs
        .movie_downloads
        .get(&id)
        .copied()
        .unwrap_or_default();
    state.push(Val::Bool(row.in_progress));
    state.push(Val::Num(row.downloaded));
    state.push(Val::Num(row.total));
    Ok(3)
}

#[cfg(feature = "client-retail")]
fn is_movie_local(state: &mut LuaState) -> LuaResult<u32> {
    let id = movie_id(state)?;
    let local = {
        let sim = borrow_state(state)?;
        movie_is_local(&sim, id)
    };
    state.push(Val::Bool(local));
    Ok(1)
}

#[cfg(feature = "client-retail")]
fn movie_is_local(sim: &crate::lua_api::SimState, id: i32) -> bool {
    sim.performance_inputs
        .movie_downloads
        .get(&id)
        .is_some_and(movie_download_complete)
}

#[cfg(feature = "client-retail")]
fn is_movie_playable(state: &mut LuaState) -> LuaResult<u32> {
    let id = movie_id(state)?;
    let playable = {
        let sim = borrow_state(state)?;
        movie_is_local(&sim, id) || sim.playable_movies.contains(&id)
    };
    state.push(Val::Bool(playable));
    Ok(1)
}

#[cfg(feature = "client-retail")]
fn preload_movie(state: &mut LuaState) -> LuaResult<u32> {
    let id = movie_id(state)?;
    let mut sim = borrow_state_mut(state)?;
    // INFERRED: start a known incomplete transfer; host supplies subsequent progress.
    if let Some(row) = sim.performance_inputs.movie_downloads.get_mut(&id)
        && row.downloaded < row.total
    {
        row.in_progress = true;
    }
    Ok(0)
}

#[cfg(feature = "client-retail")]
fn pause_movie(state: &mut LuaState) -> LuaResult<u32> {
    let id = movie_id(state)?;
    if let Some(row) = borrow_state_mut(state)?
        .performance_inputs
        .movie_downloads
        .get_mut(&id)
    {
        row.in_progress = false;
    }
    Ok(0)
}

#[cfg(feature = "client-retail")]
fn movie_download_complete(row: &MovieDownloadProgress) -> bool {
    // INFERRED: only a complete, nonempty host observation represents a local movie.
    row.total > 0.0 && row.downloaded == row.total
}

fn set_movie_download(state: &mut LuaState) -> LuaResult<u32> {
    let id = movie_id(state)?;
    let Val::Bool(in_progress) = stack_val(state, 2) else {
        return Err(runtime_error(
            "A_Admin.SetMovieDownloadProgress: expected boolean inProgress",
        ));
    };
    let downloaded = unsigned_exact_number(stack_val(state, 3))?;
    let total = unsigned_exact_number(stack_val(state, 4))?;
    if downloaded > total || (in_progress && total == 0.0) {
        return Err(runtime_error(
            "A_Admin.SetMovieDownloadProgress: invalid download/total sizes",
        ));
    }
    let row = MovieDownloadProgress {
        in_progress,
        downloaded,
        total,
    };
    borrow_state_mut(state)?
        .performance_inputs
        .movie_downloads
        .insert(id, row);
    Ok(0)
}

fn nonnegative_number(value: Val) -> LuaResult<f64> {
    match value {
        Val::Num(value) if value.is_finite() && value >= 0.0 => Ok(value),
        _ => Err(runtime_error(
            "performance observation: expected finite nonnegative number",
        )),
    }
}

fn unsigned_exact_number(value: Val) -> LuaResult<f64> {
    let value = nonnegative_number(value)?;
    // The Lua number must preserve the integer exactly.
    if value.fract() != 0.0 || value > (1u64 << 53) as f64 {
        return Err(runtime_error(
            "performance observation: expected exact nonnegative integer",
        ));
    }
    Ok(value)
}
