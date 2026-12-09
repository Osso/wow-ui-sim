//! Retail 12.0.5 journal spell lookup over existing mount records.
//! Aliases use the shared explicit registry, not inferred name or link grammar.
//! Native AllowedWhenTainted secret-input permissions remain unmodeled.

use super::c_spell::read_public_spell_identifier_at;
use super::helpers::ensure_namespace;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_api::state_types::{MountData, MountLinkSelection};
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

// MountJournalDocumentation.lua:325–337 declares a nilable string.
pub(crate) fn get_mount_link(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = u32::from_stack(state, 1)?;
    let link = borrow_state(state)?
        .world
        .mounts
        .iter()
        .find(|mount| mount.spell_id == spell_id)
        .and_then(mount_link);
    let value = link.map_or(Val::Nil, |link| create_string(state, &link));
    state.push(value);
    Ok(1)
}

fn mount_link(mount: &MountData) -> Option<String> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    if ACTIVE != ClientProfile::Retail {
        return Some(super::item_spell::format_spell_link(
            mount.spell_id,
            &mount.name,
        ));
    }
    let selection = mount.link_selection.as_ref()?;
    let (display_id, customization) = select_link_display(selection)?;
    let caption = find_mount_spell_caption(mount.spell_id);
    Some(format_mount_link(
        mount.spell_id,
        display_id,
        customization,
        caption,
    ))
}

// VERIFIED (R88h244): first passing nonzero display in provider order. Exactly
// one matching model relationship permits the supplied appearance replacement.
fn select_link_display(selection: &MountLinkSelection) -> Option<(u32, &str)> {
    let row = selection
        .display_rows
        .iter()
        .find(|row| row.display_id != 0 && row.passes)?;
    let display = row.display_id;
    let mut models = selection
        .model_rows
        .iter()
        .filter(|model| model.display_id == display);
    let Some(model) = models.next() else {
        return Some((display, ""));
    };
    if models.next().is_some() {
        return Some((display, ""));
    }
    let value = if model.replacement != 0 {
        model.replacement
    } else {
        display
    };
    Some((value, &model.customization_text))
}

fn find_mount_spell_caption(spell_id: u32) -> Option<&'static str> {
    use sim_data_profile::item_effects::ITEM_SPELL_NAMES;
    let index = ITEM_SPELL_NAMES
        .binary_search_by_key(&spell_id, |&(id, _)| id)
        .ok()?;
    Some(ITEM_SPELL_NAMES[index].1)
}

// VERIFIED 70688: a missing name record gives present empty text. An empty
// caption in a present record still gives a full hyperlink.
fn format_mount_link(
    spell_id: u32,
    display: u32,
    customization: &str,
    caption: Option<&str>,
) -> String {
    const SPELL_LINK_COLOR: &str = "ff71d5ff";
    let Some(caption) = caption else {
        return String::new();
    };
    format!("|c{SPELL_LINK_COLOR}|Hmount:{spell_id}:{display}:{customization}|h[{caption}]|h|r")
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

#[cfg(all(test, feature = "client-retail"))]
mod tests {
    use super::*;
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn retail_mount_link_distinguishes_missing_selection_and_name_record() {
        let env = WowLuaEnv::new().unwrap();
        {
            let mut sim = env.state().borrow_mut();
            let mounts = &mut sim.world.mounts;
            mounts
                .iter_mut()
                .find(|mount| mount.spell_id == 458)
                .unwrap()
                .link_selection = None;
            mounts
                .iter_mut()
                .find(|mount| mount.spell_id == 23227)
                .unwrap()
                .spell_id = 4_000_000_000;
        }
        env.exec(
            r#"
            assert(C_MountJournal.GetMountLink(458) == nil)
            assert(C_MountJournal.GetMountLink(4000000001) == nil)
            assert(C_MountJournal.GetMountLink(4000000000) == '')
        "#,
        )
        .unwrap();
    }

    #[test]
    fn retail_mount_link_with_empty_caption_keeps_full_payload() {
        assert_eq!(
            format_mount_link(430, 731, "", Some("")),
            "|cff71d5ff|Hmount:430:731:|h[]|h|r"
        );
    }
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
