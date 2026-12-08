//! Retail 12.0.5 journal spell lookup over existing mount records.
//! Aliases use the shared explicit registry, not inferred name or link grammar.
//! Native AllowedWhenTainted secret-input permissions remain unmodeled.

use super::c_spell::read_public_spell_identifier_at;
use super::helpers::ensure_namespace;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_bridge::FromStack;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_MountJournal")?;
    if crate::client_profile::is_active_retail_12_1_5() {
        super::register_namespace_function_from_r88y(
            state,
            "C_MountJournal",
            "GetAllCreatureDisplayIDsForMountID",
            read_mount_displays,
        )?;
    }
    table_set_rust_fn_static(state, namespace, "GetMountFromSpell", get_mount_from_spell)
}

// R88h226 VERIFIED: the Retail reader accepts mount:<spellID>.
// UNKNOWN: actual journal output encoding (MountJournalDocumentation.lua:325).
pub(crate) fn get_mount_link(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = u32::from_stack(state, 1)?;
    let link = borrow_state(state)?
        .world
        .mounts
        .iter()
        .find(|mount| mount.spell_id == spell_id)
        .map(|mount| {
            if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Retail {
                format!("|Hmount:{spell_id}|h[{}]|h", mount.name)
            } else {
                super::item_spell::format_spell_link(spell_id, &mount.name)
            }
        });
    let value = link.map_or(Val::Nil, |link| create_string(state, &link));
    state.push(value);
    Ok(1)
}

fn get_mount_from_spell(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = read_public_spell_identifier_at(state, 1, "C_MountJournal.GetMountFromSpell")?;
    let mount_id = match spell_id {
        Some(spell_id) => {
            let sim = borrow_state(state)?;
            sim.world
                .mounts
                .iter()
                .find(|mount| mount.spell_id == spell_id)
                .map(|mount| mount.mount_id)
        }
        None => None,
    };
    state.push(mount_id.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}

// Retail 70688: preserve provider order and duplicates; skip zero-valued rows.
fn read_mount_displays(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::methods::create_table;
    let mount = u32::from_stack(state, 1)?;
    let displays = borrow_state(state)?
        .world
        .mount_creature_display_ids
        .get(&mount)
        .cloned();
    let result = create_table(state);
    state.push(result);
    for (index, display) in displays
        .into_iter()
        .flatten()
        .filter(|&display| display != 0)
        .enumerate()
    {
        super::helpers::set_table_array(
            state,
            result,
            index as i64 + 1,
            Val::Num(f64::from(display)),
        );
    }
    Ok(1)
}
