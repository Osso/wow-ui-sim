//! Wrath social frame: friend and ignore edits over the shared `social_friends` and
//! `social_ignores`, and the raid button. An empty name does nothing. An accepted list change
//! prints the client's system line.

use crate::c_api::c_friend_list_edit as edit;
use crate::lua_api::globals::channel_verbs::publish_system_line;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, val_to_string};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

fn text_argument(state: &mut LuaState, index: i32) -> Option<String> {
    let value = stack_val(state, index);
    val_to_string(state, value).filter(|text| !text.is_empty())
}

/// `RemoveFriend` and `SetFriendNotes` take a list index or a name.
fn friend_selector(state: &mut LuaState) -> LuaResult<Option<String>> {
    let Val::Num(index) = stack_val(state, 1) else {
        return Ok(text_argument(state, 1));
    };
    let slot = (index as usize).checked_sub(1);
    Ok(edit::friend_name_at(&*borrow_state(state)?, slot))
}

fn add_named_friend(state: &mut LuaState, name: String, note: String) -> LuaResult<()> {
    let line = {
        let mut sim = borrow_state_mut(state)?;
        if name.eq_ignore_ascii_case(&sim.player.name) {
            "ERR_FRIEND_SELF"
        } else if edit::friend_position(&sim, &name).is_some() {
            "ERR_FRIEND_ALREADY_S"
        } else {
            edit::insert_friend(&mut sim, name.clone(), note);
            "ERR_FRIEND_ADDED_S"
        }
    };
    publish_system_line(state, line, Some(&name))
}

fn remove_named_friend(state: &mut LuaState, name: &str) -> LuaResult<()> {
    let removed = edit::delete_friend(&mut *borrow_state_mut(state)?, name);
    if removed {
        publish_system_line(state, "ERR_FRIEND_REMOVED_S", Some(name))?;
    }
    Ok(())
}

pub(super) fn add_friend(state: &mut LuaState) -> LuaResult<u32> {
    let note = text_argument(state, 2).unwrap_or_default();
    if let Some(name) = text_argument(state, 1) {
        add_named_friend(state, name, note)?;
    }
    Ok(0)
}

pub(super) fn remove_friend(state: &mut LuaState) -> LuaResult<u32> {
    if let Some(name) = friend_selector(state)? {
        remove_named_friend(state, &name)?;
    }
    Ok(0)
}

pub(super) fn add_or_remove_friend(state: &mut LuaState) -> LuaResult<u32> {
    let note = text_argument(state, 2).unwrap_or_default();
    let Some(name) = text_argument(state, 1) else {
        return Ok(0);
    };
    let known = edit::friend_position(&*borrow_state(state)?, &name).is_some();
    match known {
        true => remove_named_friend(state, &name)?,
        false => add_named_friend(state, name, note)?,
    }
    Ok(0)
}

pub(super) fn set_friend_notes(state: &mut LuaState) -> LuaResult<u32> {
    let note = text_argument(state, 2).unwrap_or_default();
    if let Some(name) = friend_selector(state)? {
        edit::set_friend_note(&mut *borrow_state_mut(state)?, &name, note);
    }
    Ok(0)
}

fn add_named_ignore(state: &mut LuaState, name: String) -> LuaResult<()> {
    let line = {
        let mut sim = borrow_state_mut(state)?;
        if name.eq_ignore_ascii_case(&sim.player.name) {
            "ERR_IGNORE_SELF"
        } else if edit::insert_ignore(&mut sim, name.clone()) {
            "ERR_IGNORE_ADDED_S"
        } else {
            "ERR_IGNORE_ALREADY_S"
        }
    };
    publish_system_line(state, line, Some(&name))
}

/// False when the name is not on the list.
fn remove_named_ignore(state: &mut LuaState, name: &str) -> LuaResult<bool> {
    let removed = {
        let mut sim = borrow_state_mut(state)?;
        let slot = edit::ignore_position(&sim, name);
        edit::delete_ignore(&mut sim, slot)
    };
    if removed {
        publish_system_line(state, "ERR_IGNORE_REMOVED_S", Some(name))?;
    }
    Ok(removed)
}

pub(super) fn add_ignore(state: &mut LuaState) -> LuaResult<u32> {
    if let Some(name) = text_argument(state, 1) {
        add_named_ignore(state, name)?;
    }
    Ok(0)
}

pub(super) fn del_ignore(state: &mut LuaState) -> LuaResult<u32> {
    if let Some(name) = text_argument(state, 1) {
        remove_named_ignore(state, &name)?;
    }
    Ok(0)
}

pub(super) fn add_or_del_ignore(state: &mut LuaState) -> LuaResult<u32> {
    if let Some(name) = text_argument(state, 1)
        && !remove_named_ignore(state, &name)?
    {
        add_named_ignore(state, name)?;
    }
    Ok(0)
}

/// 3.3.5 gives 0, not nil, without a selection.
pub(super) fn get_selected_ignore(state: &mut LuaState) -> LuaResult<u32> {
    let index = {
        let sim = borrow_state(state)?;
        let selected = sim.selected_social_ignore.as_ref();
        selected
            .and_then(|name| {
                sim.social_ignores
                    .iter()
                    .position(|ignored| ignored == name)
            })
            .map_or(0, |slot| slot + 1)
    };
    state.push(Val::Num(index as f64));
    Ok(1)
}

/// The raid button converts a party. The XML script names this global.
pub(super) fn convert_to_raid(state: &mut LuaState) -> LuaResult<u32> {
    let converts = {
        let mut sim = borrow_state_mut(state)?;
        let converts = sim.party_group_active && sim.party_is_raid != Some(true);
        if converts {
            sim.party_is_raid = Some(true);
        }
        converts
    };
    if converts {
        dispatch_event_now(state, "GROUP_ROSTER_UPDATE", &[])?;
    }
    Ok(0)
}
