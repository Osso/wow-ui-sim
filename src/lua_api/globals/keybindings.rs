//! Keybinding global registrations.
//! Backs WoW's binding API against `SimState.keybindings` plus a static command registry.

use sim_base::lua_api::globals::keybindings::builtin_body;
pub use sim_base::lua_api::globals::keybindings::init_keybindings;
use sim_system::lua_api::globals::keybindings::binding_body;
use sim_system::lua_api::globals::keybindings::chord_actions;
pub use sim_system::lua_api::globals::keybindings::clear_override_bindings;
use sim_system::lua_api::globals::keybindings::dispatch_builtin_binding;
pub(crate) use sim_system::lua_api::globals::keybindings::execute_binding_body;
use sim_system::lua_api::globals::keybindings::fire_key_up;
pub use sim_system::lua_api::globals::keybindings::get_binding;
pub use sim_system::lua_api::globals::keybindings::get_binding_action;
pub use sim_system::lua_api::globals::keybindings::get_binding_by_key;
pub use sim_system::lua_api::globals::keybindings::get_binding_key;
pub use sim_system::lua_api::globals::keybindings::get_binding_key_for_action;
pub use sim_system::lua_api::globals::keybindings::get_binding_text;
pub use sim_system::lua_api::globals::keybindings::get_current_binding_set;
pub use sim_system::lua_api::globals::keybindings::get_num_bindings;
use sim_system::lua_api::globals::keybindings::has_visible_focus;
pub use sim_system::lua_api::globals::keybindings::is_binding_for_game_pad;
pub use sim_system::lua_api::globals::keybindings::load_bindings;
pub use sim_system::lua_api::globals::keybindings::register_all;
pub use sim_system::lua_api::globals::keybindings::save_bindings;
pub use sim_system::lua_api::globals::keybindings::set_binding;
pub use sim_system::lua_api::globals::keybindings::set_binding_click;
pub use sim_system::lua_api::globals::keybindings::set_binding_item;
pub use sim_system::lua_api::globals::keybindings::set_binding_macro;
pub use sim_system::lua_api::globals::keybindings::set_binding_spell;
pub use sim_system::lua_api::globals::keybindings::set_override_binding;
pub use sim_system::lua_api::globals::keybindings::set_override_binding_click;
pub use sim_system::lua_api::globals::keybindings::set_override_binding_item;
pub use sim_system::lua_api::globals::keybindings::set_override_binding_macro;
pub use sim_system::lua_api::globals::keybindings::set_override_binding_spell;
#[path = "keybindings_declarations.rs"]
mod declarations;
#[path = "keybindings_named_actions.rs"]
mod named_actions;
use crate::lua_api::frame::methods::button_anchor_hierarchy::{
    click_from_key_binding, find_bound_button,
};
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::sim_substates::BindingChord;
use crate::lua_api::sim_substates::ClickBinding;
use crate::lua_api::sim_substates::PendingRelease;
pub(crate) use declarations::binding_metadata;
use rilua::LuaApiMut;

/// Run the binding of a pressed chord: the first action of its lookup order that
/// can run. Keeps the chord for the release, which looks it up again.
pub(crate) fn dispatch_key_binding(
    lua: &mut rilua::Lua,
    chord: BindingChord,
) -> crate::Result<bool> {
    let actions = chord_actions(lua, &chord)?;
    let key = chord.key().to_string();
    borrow_state_mut(lua.state_mut())?
        .keybindings
        .pending_releases
        .insert(key.clone(), PendingRelease::Binding(chord));
    for (matched, action) in actions {
        if press_binding_action(lua, &matched, &action)? {
            return Ok(true);
        }
    }
    borrow_state_mut(lua.state_mut())?
        .keybindings
        .pending_releases
        .remove(&key);
    Ok(false)
}

/// `false` when `action` cannot run, so that the lookup goes on.
fn press_binding_action(lua: &mut rilua::Lua, key: &str, action: &str) -> crate::Result<bool> {
    if let Some(click) = ClickBinding::parse(action) {
        return click_bound_button(lua, &click, true);
    }
    if let Some(body) = binding_body(lua, action)? {
        execute_binding_body(lua.state_mut(), &body, "down");
        return Ok(true);
    }
    // A named action runs on the release only.
    if named_actions::is_named_action(action) {
        return Ok(true);
    }
    dispatch_builtin_binding(lua, key, action)
}

/// `false` when `action` cannot run. A builtin action does nothing on a release.
fn release_binding_action(lua: &mut rilua::Lua, action: &str) -> crate::Result<bool> {
    if let Some(click) = ClickBinding::parse(action) {
        return click_bound_button(lua, &click, false);
    }
    if let Some(body) = binding_body(lua, action)? {
        if body.run_on_up {
            execute_binding_body(lua.state_mut(), &body, "up");
        }
        return Ok(true);
    }
    if named_actions::is_named_action(action) {
        named_actions::run_named_action(lua, action);
        return Ok(true);
    }
    Ok(builtin_body(action).is_some())
}

/// A binding that names no button cannot run.
fn click_bound_button(
    lua: &mut rilua::Lua,
    click: &ClickBinding,
    down: bool,
) -> crate::Result<bool> {
    let exists = find_bound_button(&*borrow_state(lua.state_mut())?, &click.button_name).is_some();
    if exists {
        click_from_key_binding(lua.state_mut(), click, down)?;
    }
    Ok(exists)
}

fn release_key_binding(lua: &mut rilua::Lua, chord: &BindingChord) -> crate::Result<()> {
    let actions = chord_actions(lua, chord)?;
    for (_, action) in actions {
        if release_binding_action(lua, &action)? {
            break;
        }
    }
    Ok(())
}

pub(crate) fn dispatch_key_binding_release(lua: &mut rilua::Lua, key: &str) -> crate::Result<()> {
    let pending = borrow_state_mut(lua.state_mut())?
        .keybindings
        .pending_releases
        .remove(key);
    match pending {
        Some(PendingRelease::Binding(chord)) => release_key_binding(lua, &chord)?,
        Some(PendingRelease::Frame(frame)) => fire_key_up(lua.state_mut(), frame, key)?,
        Some(PendingRelease::EditBox(editbox)) => {
            if has_visible_focus(&*borrow_state(lua.state_mut())?, editbox) {
                fire_key_up(lua.state_mut(), editbox, key)?;
            }
        }
        None => {}
    }
    Ok(())
}
