pub(super) use sim_base::lua_api::globals::missing_surface::ensure_namespace;
pub(super) use sim_base::lua_api::globals::missing_surface::set_table_array;
pub(crate) use sim_base::lua_api::globals::missing_surface::strconcat;
pub mod anima_diversion;
pub mod creature_info;
pub mod encoding_util;
pub mod player_info;
pub mod professions;
pub mod small_namespaces;
pub mod small_probes;
pub mod tutorial;
pub mod warband_scene;

use crate::c_api;
use crate::lua_api::globals::real::stdlib_arguments::{text_argument, usage_error};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, val_to_string};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};
pub const TOOLTIP_TYPE_UNIT_AURA: f64 = 7.0;

pub fn register_secure_environment_base_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    register_string_globals(lua)?;
    super::real::lua_time::register_all(lua)?;
    install_date_alias(lua)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub fn set_admin_tutorial_flag(state: &mut LuaState) -> LuaResult<u32> {
    tutorial::set_tutorial_flag(state)
}

pub fn register_audio_and_utility_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    #[cfg(feature = "client-wrath")]
    LuaApiMut::register_function(lua, "PlaySound", super::real::legacy_sound::play_sound)?;
    #[cfg(not(feature = "client-wrath"))]
    LuaApiMut::register_function(lua, "PlaySound", c_api::c_sound::play_sound)?;
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        let count = c_api::c_sound::get_sound_entry_count;
        LuaApiMut::register_function(lua, "GetSoundEntryCount", count)?;
    }
    LuaApiMut::register_function(lua, "PlaySoundFile", play_sound_file)?;
    #[cfg(not(feature = "client-wrath"))]
    for (name, handler) in [
        ("MuteSoundFile", mute_sound_file as rilua::RustFn),
        ("UnmuteSoundFile", unmute_sound_file),
    ] {
        LuaApiMut::register_function(lua, name, handler)?;
    }
    LuaApiMut::register_function(lua, "StopSound", stop_sound)?;
    LuaApiMut::register_function(lua, "LaunchURL", launch_url)?;
    LuaApiMut::register_function(lua, "CopyToClipboard", copy_to_clipboard)?;
    Ok(())
}

pub fn register_scene_and_ui_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(
        lua,
        "MapSceneCharacterHighlightStart",
        map_scene_character_highlight_start,
    )?;
    LuaApiMut::register_function(
        lua,
        "MapSceneCharacterHighlightEnd",
        map_scene_character_highlight_end,
    )?;
    LuaApiMut::register_function(lua, "CreateAtlasMarkup", create_atlas_markup)?;
    LuaApiMut::register_function(lua, "InGlue", in_glue)?;
    LuaApiMut::register_function(
        lua,
        "CanHearthAndResurrectFromArea",
        can_hearth_and_resurrect_from_area,
    )?;
    LuaApiMut::register_function(
        lua,
        "GetMaxLevelForLatestExpansion",
        get_max_level_for_latest_expansion,
    )?;
    LuaApiMut::register_function(lua, "SetActionUIButton", set_action_ui_button)?;
    Ok(())
}

fn register_string_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "strsub", strsub)?;
    LuaApiMut::register_function(lua, "strconcat", strconcat)?;
    LuaApiMut::register_function(lua, "strlenutf8", strlenutf8)?;
    LuaApiMut::register_function(lua, "strcmputf8i", strcmputf8i)?;
    Ok(())
}

fn install_date_alias(lua: &mut rilua::Lua) -> LuaResult<()> {
    let existing = LuaApiMut::get_global_val(lua, "date");
    if matches!(existing, Val::Function(_)) {
        return Ok(());
    }

    // WoW's date passes the format to strftime and raises when it writes nothing
    // (3.3.5a Script_date; Retail 12.1.5 observation in Meorawr/elune#15).
    lua.exec(
        r#"
if os ~= nil and type(os.date) == "function" then
  local os_date = os.date
  function date(format, ...)
    if format == "" then
      error("'date' format too long", 0)
    end
    return os_date(format, ...)
  end
end
"#,
    )
    .map_err(|e| runtime_error(format!("date install: {e}")))
}

fn can_hearth_and_resurrect_from_area(state: &mut LuaState) -> LuaResult<u32> {
    let allowed = hearth_and_resurrect_allowed(&*borrow_state(state)?);
    state.push(Val::Bool(allowed));
    Ok(1)
}

pub(super) fn hearth_and_resurrect_allowed(sim: &crate::lua_api::SimState) -> bool {
    sim.pending_resurrect.is_some() && sim.can_teleport && sim.has_hearthstone
}

fn play_sound_file(state: &mut LuaState) -> LuaResult<u32> {
    let path = text_argument(state, 1).unwrap_or_default();
    let mut sim = borrow_state_mut(state)?;
    sim.last_sound_file_requested = Some(path.clone());
    if sound_file_key(&path).is_some_and(|file| sim.muted_sound_files.contains(&file)) {
        return Ok(0);
    }
    if let Some(manager) = sim.sound_manager.as_mut() {
        let _ = manager.play_sound_file(&path);
    }
    Ok(0)
}

/// Clean-room answer 642, VERIFIED on Retail, Forever and Mists: no value for a file with an ID,
/// an error for ID zero.
#[cfg(not(feature = "client-wrath"))]
fn mute_sound_file(state: &mut LuaState) -> LuaResult<u32> {
    let file = sound_file_argument(state)?;
    borrow_state_mut(state)?.muted_sound_files.insert(file);
    Ok(0)
}

#[cfg(not(feature = "client-wrath"))]
fn unmute_sound_file(state: &mut LuaState) -> LuaResult<u32> {
    let file = sound_file_argument(state)?;
    borrow_state_mut(state)?.muted_sound_files.remove(&file);
    Ok(0)
}

#[cfg(not(feature = "client-wrath"))]
fn sound_file_argument(state: &LuaState) -> LuaResult<String> {
    text_argument(state, 1)
        .and_then(|file| sound_file_key(&file))
        .ok_or_else(|| runtime_error("Invalid fileDataID for sound"))
}

/// The file ID as text; none for ID zero. The bundled listfile holds only a part of the files, so
/// a name that it does not have stays a name.
fn sound_file_key(file: &str) -> Option<String> {
    if let Ok(number) = file.trim().parse::<f64>() {
        let id = number as u32;
        return (id != 0).then(|| id.to_string());
    }
    let key = crate::limited_listfile::lookup_path(file).map_or_else(
        || file.to_ascii_lowercase().replace('\\', "/"),
        |id| id.to_string(),
    );
    (!key.is_empty()).then_some(key)
}

fn stop_sound(state: &mut LuaState) -> LuaResult<u32> {
    let handle = u32::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    sim.last_stopped_sound_handle = Some(handle);
    #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
    sim.headless_playback.stop(handle);
    if let Some(manager) = sim.sound_manager.as_mut() {
        manager.stop_sound(handle);
    }
    Ok(0)
}

fn launch_url(state: &mut LuaState) -> LuaResult<u32> {
    let url = val_to_string(state, stack_val(state, 1)).unwrap_or_default();
    borrow_state_mut(state)?.last_launched_url = Some(url);
    Ok(0)
}

const COPY_TO_CLIPBOARD_USAGE: &str =
    "Usage: local length = CopyToClipboard(text [, removeMarkup])";

/// Returns the number of bytes of the copied text, which ends at the first zero byte
/// (clean-room 429). Any true value, also 0, removes the markup.
fn copy_to_clipboard(state: &mut LuaState) -> LuaResult<u32> {
    let Some(raw) = text_argument(state, 1) else {
        return Err(usage_error(state, 1, COPY_TO_CLIPBOARD_USAGE));
    };
    let raw = raw.split('\0').next().unwrap_or_default();
    let remove_markup = !matches!(stack_val(state, 2), Val::Nil | Val::Bool(false));
    let stored = if remove_markup {
        crate::render::strip_clipboard_markup(raw)
    } else {
        raw.to_owned()
    };
    let length = stored.len();
    let mut sim = borrow_state_mut(state)?;
    sim.clipboard.last_text = Some(stored);
    sim.clipboard.last_remove_markup = remove_markup;
    drop(sim);
    state.push(Val::Num(length as f64));
    Ok(1)
}

/// `None` for a type that the client refuses. Bytes that are not UTF-8 are replaced: the simulator
/// stores the clipboard as UTF-8.
fn get_max_level_for_latest_expansion(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(f64::from(
        crate::client_profile::DEFAULT_MAX_PLAYER_LEVEL,
    )));
    Ok(1)
}

fn set_action_ui_button(state: &mut LuaState) -> LuaResult<u32> {
    let button = stack_val(state, 1);
    let action = u32::from_stack(state, 2)?;
    let Some(button_id) = crate::lua_api::methods::extract_frame_id(state, button) else {
        return Ok(0);
    };
    let mut sim = borrow_state_mut(state)?;
    sim.action_ui_buttons.retain(|(id, _)| *id != button_id);
    sim.action_ui_buttons.push((button_id, action));
    Ok(0)
}

fn map_scene_character_highlight_start(state: &mut LuaState) -> LuaResult<u32> {
    let guid = val_to_string(state, stack_val(state, 1)).unwrap_or_default();
    borrow_state_mut(state)?.highlighted_map_scene_character_guid = Some(guid);
    Ok(0)
}

fn map_scene_character_highlight_end(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.highlighted_map_scene_character_guid = None;
    Ok(0)
}

fn create_atlas_markup(state: &mut LuaState) -> LuaResult<u32> {
    let atlas_name = match stack_val(state, 1) {
        Val::Str(_) => val_to_string(state, stack_val(state, 1)).unwrap_or_default(),
        _ => String::new(),
    };
    let text = if atlas_name.is_empty() {
        String::new()
    } else {
        format!("|A:{atlas_name}:0:0|a")
    };
    let value = create_string(state, &text);
    state.push(value);
    Ok(1)
}

fn in_glue(state: &mut LuaState) -> LuaResult<u32> {
    let is_glue = crate::lua_api::methods::borrow_state(state)
        .map(|sim| sim.screen_kind.is_glue())
        .unwrap_or(false);
    state.push(Val::Bool(is_glue));
    Ok(1)
}

fn strsub(state: &mut LuaState) -> LuaResult<u32> {
    let Some(text) = val_to_string(state, stack_val(state, 1)) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let start = i32::from_stack(state, 2).unwrap_or(1);
    let end = i32::from_stack(state, 3).unwrap_or(-1);
    let len = text.chars().count() as i32;
    let normalize = |index: i32| {
        if index < 0 {
            (len + index + 1).max(1)
        } else {
            index.max(1)
        }
    };
    let start = normalize(start);
    let end = normalize(end).min(len);
    let result = if start > end || start > len {
        String::new()
    } else {
        text.chars()
            .skip((start - 1) as usize)
            .take((end - start + 1) as usize)
            .collect::<String>()
    };
    let value = create_string(state, &result);
    state.push(value);
    Ok(1)
}

fn strlenutf8(state: &mut LuaState) -> LuaResult<u32> {
    let text = val_to_string(state, stack_val(state, 1)).unwrap_or_default();
    state.push(Val::Num(text.chars().count() as f64));
    Ok(1)
}

fn strcmputf8i(state: &mut LuaState) -> LuaResult<u32> {
    let left = val_to_string(state, stack_val(state, 1)).unwrap_or_default();
    let right = val_to_string(state, stack_val(state, 2)).unwrap_or_default();
    let ordering = left.to_lowercase().cmp(&right.to_lowercase());
    let result = match ordering {
        std::cmp::Ordering::Less => -1.0,
        std::cmp::Ordering::Equal => 0.0,
        std::cmp::Ordering::Greater => 1.0,
    };
    state.push(Val::Num(result));
    Ok(1)
}

pub fn get_mouse_button_clicked(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Nil);
    Ok(1)
}
