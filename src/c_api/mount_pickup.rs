//! `C_MountJournal.Pickup`: what a mount of the journal puts on the cursor. VERIFIED on Retail and
//! Mists (clean room answer 315, A and B); PTR and Forever follow Retail, Era and
//! Anniversary follow Mists (INFERRED). See
//! `docs/specs/mount-journal-lifecycle.md`.
use crate::c_api::mount_summon::{RANDOM_FAVORITE_MOUNT, RANDOM_FAVORITE_SPELL};
use crate::client_profile::ACTIVE;
use crate::lua_api::globals::font_strings_collection::mount_journal::displayed_mount;
use crate::lua_api::globals::inventory_verbs::cancel_cursor_payload;
use crate::lua_api::globals::real::cursor_model;
use crate::lua_api::globals::real::protected_globals::protected_call_refused;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::{CursorInfo, SimState};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(crate) fn register(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("Pickup", pickup)
}

/// An index outside the list and a mount that is not known do nothing. The index 0 is the random
/// favorite, which Mists cannot put on the cursor: there the cursor only becomes empty.
fn pickup(state: &mut LuaState) -> LuaResult<u32> {
    if protected_call_refused(state, true)? {
        return Ok(0);
    }
    let display_index = i32::from_stack(state, 1)?;
    if display_index == 0 && !ACTIVE.shares_retail_12_api() {
        cancel_cursor_payload(state)?;
        return Ok(0);
    }
    let cursor = mount_cursor(&*borrow_state(state)?, display_index);
    if let Some(cursor) = cursor {
        cursor_model::place(state, cursor)?;
        cursor_model::legacy_changed(state);
    }
    Ok(0)
}

/// Mists puts the spell of the mount on the cursor, the others the mount.
fn mount_cursor(sim: &SimState, display_index: i32) -> Option<CursorInfo> {
    let (mount_id, spell_id) = if display_index == 0 {
        (RANDOM_FAVORITE_MOUNT, RANDOM_FAVORITE_SPELL)
    } else {
        let mount = displayed_mount(sim, display_index).filter(|mount| mount.is_collected)?;
        (mount.mount_id, mount.spell_id)
    };
    Some(if ACTIVE.shares_retail_12_api() {
        CursorInfo::Mount { mount_id, spell_id }
    } else {
        CursorInfo::Spell { spell_id }
    })
}
