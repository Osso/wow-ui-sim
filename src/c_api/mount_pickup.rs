//! Retail MountJournalDocumentation.lua:504 and selected MountCollection drag/click.
//! INFERRED: collected displayed mount becomes a mount-kind cursor payload.
//! Index 0 payload identity and invalid argument policy are native UNKNOWN.
use crate::lua_api::globals::font_strings_collection::mount_journal::displayed_mount;
use crate::lua_api::globals::real::cursor_model;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::CursorInfo;
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(crate) fn register(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("Pickup", pickup)
}

fn pickup(state: &mut LuaState) -> LuaResult<u32> {
    let display_index = i32::from_stack(state, 1)?;
    let cursor = {
        let sim = borrow_state(state)?;
        if display_index == 0
            && crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Retail
        {
            random_mount_cursor(&sim)
        } else {
            displayed_mount(&sim, display_index)
                .filter(|mount| mount.is_collected)
                .map(|mount| CursorInfo::Mount {
                    mount_id: mount.mount_id,
                    display_index,
                    spell_id: mount.spell_id,
                })
        }
    };
    if let Some(cursor) = cursor {
        cursor_model::place(state, cursor)?;
        cursor_model::legacy_changed(state);
    }
    Ok(0)
}

fn random_mount_cursor(sim: &crate::lua_api::state::SimState) -> Option<CursorInfo> {
    // VERIFIED spell ID: Blizzard_MountCollection.xml:222. Native tuple UNKNOWN.
    const RANDOM_MOUNT_SPELL: u32 = 150544;
    sim.world
        .mounts
        .iter()
        .any(|mount| mount.is_collected)
        .then_some(CursorInfo::Spell {
            spell_id: RANDOM_MOUNT_SPELL,
        })
}
