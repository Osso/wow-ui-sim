//! Mount links and display rows over the existing mount records.

use super::helpers::ensure_namespace;
use crate::lua_api::methods::{
    borrow_state, create_string, create_table, create_table_with_fields,
};
use crate::lua_api::state_types::{
    MountData, MountDisplayRow, MountLinkSelection, RetailMountLinkInputs, WorldState,
};
use crate::lua_bridge::FromStack;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if crate::client_profile::registers_retail_12_1_models() {
        super::register_namespace_function_from_r88y(
            state,
            "C_MountJournal",
            "GetAllCreatureDisplayIDsForMountID",
            read_mount_displays,
        )?;
    }
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
        // Forever MountJournalDocumentation.lua:53, supplied mount display rows.
        let namespace = ensure_namespace(state, "C_MountJournal")?;
        table_set_rust_fn_static(
            state,
            namespace,
            "GetAllCreatureDisplayIDsForMountID",
            read_mount_displays,
        )?;
    }
    Ok(())
}

// MountJournalDocumentation.lua:325–337 declares a nilable string.
pub(crate) fn get_mount_link(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = u32::from_stack(state, 1)?;
    let link = {
        let sim = borrow_state(state)?;
        let world = &sim.world;
        world
            .mounts
            .iter()
            .find(|mount| mount.spell_id == spell_id)
            .and_then(|mount| mount_link(world, mount))
    };
    let value = link.map_or(Val::Nil, |link| create_string(state, &link));
    state.push(value);
    Ok(1)
}

fn mount_link(world: &WorldState, mount: &MountData) -> Option<String> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    let selection = match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr => select_retail_link(world, mount.mount_id)?,
        ClientProfile::WowForever => mount.link_selection.clone()?,
        _ => {
            return Some(super::item_spell::format_spell_link(
                mount.spell_id,
                &mount.name,
            ));
        }
    };
    let caption = crate::spell_lookup::get_spell_name(mount.spell_id);
    Some(format_mount_link(mount.spell_id, &selection, caption))
}

// VERIFIED R88h244: a row is selected in provider order, then an exact-one
// ChrModel relationship permits the appearance query.
fn select_retail_link(world: &WorldState, mount_id: u32) -> Option<MountLinkSelection> {
    let inputs = &world.retail_mount_link;
    let rows = world.mount_display_rows.get(&mount_id)?;
    let primary = rows
        .iter()
        .find(|row| display_passes(row, inputs))?
        .display_id;
    let appearance = if inputs.model_match_counts.get(&primary) == Some(&1) {
        inputs.appearances.get(&primary)
    } else {
        None
    };
    Some(MountLinkSelection {
        creature_display_id: primary,
        replacement: appearance.map_or(0, |row| row.replacement_display_id),
        customization_text: appearance
            .map_or_else(String::new, |row| row.customization_text.clone()),
    })
}

fn display_passes(row: &MountDisplayRow, inputs: &RetailMountLinkInputs) -> bool {
    const CHECK_CONDITION: u8 = 1 << 6;
    const EVALUATE_CONDITION: u8 = 1 << 7;
    if row.display_id == 0 {
        return false;
    }
    if inputs.display_mask & CHECK_CONDITION == 0 {
        return true;
    }
    match row.condition_id {
        Some(0) => true,
        Some(condition) => {
            inputs.display_mask & EVALUATE_CONDITION != 0
                && inputs.passing_conditions.contains(&condition)
        }
        None => false,
    }
}

// VERIFIED 70688/70707: a missing name record gives present empty text. An empty
// caption in a present record still gives a full hyperlink.
fn format_mount_link(
    spell_id: u32,
    selection: &MountLinkSelection,
    caption: Option<&str>,
) -> String {
    const SPELL_LINK_COLOR: &str = "ff71d5ff";
    let Some(caption) = caption else {
        return String::new();
    };
    let value = if selection.replacement == 0 {
        selection.creature_display_id
    } else {
        selection.replacement
    };
    let customization = &selection.customization_text;
    format!("|c{SPELL_LINK_COLOR}|Hmount:{spell_id}:{value}:{customization}|h[{caption}]|h|r")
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
            sim.world.mount_display_rows.remove(&6);
            sim.world
                .mounts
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
        let selection = MountLinkSelection {
            creature_display_id: 731,
            ..Default::default()
        };
        assert_eq!(
            format_mount_link(430, &selection, Some("")),
            "|cff71d5ff|Hmount:430:731:|h[]|h|r"
        );
    }
}

// Retail 70688: preserve provider order and duplicates; skip zero-valued rows.
fn read_mount_displays(state: &mut LuaState) -> LuaResult<u32> {
    let mount = u32::from_stack(state, 1)?;
    let displays = borrow_state(state)?
        .world
        .mount_display_rows
        .get(&mount)
        .cloned();
    let result = create_table(state);
    state.push(result);
    for (index, display) in displays
        .into_iter()
        .flatten()
        .map(|row| row.display_id)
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

// MountJournalDocumentation.lua:160. Project the same metadata as the by-ID query through the display filter.
/// `GetMountAllCreatureDisplayInfoByID(mountID)`: the display rows of the mount.
/// Clients without display rows give an empty table.
pub(crate) fn mount_all_displays(state: &mut LuaState) -> LuaResult<u32> {
    let mount_id = u32::from_stack(state, 1)?;
    push_mount_displays(state, mount_id)
}

/// `GetDisplayedMountAllCreatureDisplayInfo(mountIndex)`: nothing for an unknown index.
pub(crate) fn displayed_mount_all_displays(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::globals::font_strings_collection::mount_journal::displayed_mount;
    let index = i32::from_stack(state, 1)?;
    let mount_id = displayed_mount(&*borrow_state(state)?, index).map(|mount| mount.mount_id);
    match mount_id {
        Some(mount_id) => push_mount_displays(state, mount_id),
        None => Ok(0),
    }
}

/// INFERRED: `isVisible` is the test that also selects the display of a mount link.
fn push_mount_displays(state: &mut LuaState, mount_id: u32) -> LuaResult<u32> {
    let displays: Vec<(u32, bool)> = {
        let sim = borrow_state(state)?;
        let rows = sim.world.mount_display_rows.get(&mount_id);
        rows.into_iter()
            .flatten()
            .filter(|row| row.display_id != 0)
            .map(|row| {
                let is_visible = display_passes(row, &sim.world.retail_mount_link);
                (row.display_id, is_visible)
            })
            .collect()
    };
    let result = create_table(state);
    state.push(result);
    for (index, (display_id, is_visible)) in displays.into_iter().enumerate() {
        let row = create_table_with_fields(
            state,
            &[
                ("creatureDisplayID", Val::Num(f64::from(display_id))),
                ("isVisible", Val::Bool(is_visible)),
            ],
        );
        super::helpers::set_table_array(state, result, index as i64 + 1, row);
    }
    Ok(1)
}

#[cfg(feature = "retail-12-1-5")]
pub(crate) fn displayed_mount_extra(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::globals::font_strings_collection::mount_journal::{
        displayed_mount, push_mount_extra,
    };
    let index = i32::from_stack(state, 1)?;
    let info = displayed_mount(&*borrow_state(state)?, index).map(|mount| {
        (
            f64::from(mount.mount_type),
            mount.source_text.clone(),
            mount.lore_text.clone(),
        )
    });
    push_mount_extra(state, info)
}
