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
    register_movie_observations(state)
}

fn register_movie_observations(state: &mut LuaState) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        state.global,
        "GetMovieDownloadProgress",
        movie_download,
    )?;
    // Retail MovieDocumentation.lua:37.
    #[cfg(feature = "client-retail")]
    table_set_rust_fn_static(state, state.global, "IsMovieLocal", is_movie_local)?;
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetFrameCPUUsage", set_frame_usage)?
        .set_function("SetDownloadedPercentage", set_downloaded_percentage)?
        .set_function("SetMovieDownloadProgress", set_movie_download)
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
    let local = borrow_state(state)?
        .performance_inputs
        .movie_downloads
        .get(&id)
        .is_some_and(movie_download_complete);
    state.push(Val::Bool(local));
    Ok(1)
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
