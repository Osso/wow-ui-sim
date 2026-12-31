//! Captured action slots, macros and equipment sets. A slot whose action the simulator cannot
//! identify stays empty and is reported.

use super::collections;
use super::fields::{entries, flag, id, number, read_domain, text};
use crate::c_api::action_macros::{assign_macro, clear_all_slots};
use crate::c_api::mount_summon::{RANDOM_FAVORITE_MOUNT, RANDOM_FAVORITE_SPELL};
use crate::lua_api::WowLuaEnv;
use crate::lua_api::globals::admin_actionbars_bags::publish_supplied_action_slot;
use crate::lua_api::globals::inventory_verbs::classify_item_id_action;
use crate::lua_api::state::{SimState, SpellFlyoutInfo, SpellFlyoutSlot};
use crate::lua_api::state_types::{CollectionAction, EquipmentSet, MacroInfo};
use rilua::LuaApiMut;
use serde_json::Value;

/// Returns the number of filled slots.
pub(super) fn apply(env: &WowLuaEnv) -> crate::Result<i64> {
    let macros = read_domain(env, "macros")?;
    let sets = read_domain(env, "equipmentSets")?;
    let bars = read_domain(env, "actionBars")?;
    let (filled, skipped) = {
        let mut sim = env.state().borrow_mut();
        import_macros(&mut sim, &macros["entries"]);
        import_equipment_sets(&mut sim, &sets);
        import_slots(&mut sim, &bars["slots"])
    };
    if !skipped.is_empty() {
        crate::logging::eprintln_elapsed(&format!(
            "[ServerSnapshot] action slots without a known action: {}",
            skipped.join(", ")
        ));
    }
    if bars["slots"].is_object() {
        publish_supplied_action_slot(env.rilua_mut().state_mut(), 0)?;
    }
    Ok(filled)
}

fn import_macros(sim: &mut SimState, rows: &Value) {
    if !rows.is_object() {
        return;
    }
    let rows = entries(rows);
    let length = rows.last().map_or(0, |(index, _)| *index as usize);
    sim.macros.clear();
    sim.macros.resize_with(length, MacroInfo::default);
    for (index, row) in rows {
        sim.macros[index as usize - 1] = MacroInfo {
            name: text(&row["name"]).unwrap_or_default(),
            icon: text(&row["icon"]).unwrap_or_default(),
            body: text(&row["body"]).unwrap_or_default(),
            ..MacroInfo::default()
        };
    }
}

fn import_equipment_sets(sim: &mut SimState, rows: &Value) {
    if !rows.is_object() {
        return;
    }
    let sets: Vec<_> = entries(rows)
        .into_iter()
        .filter_map(|(_, row)| equipment_set(row))
        .collect();
    let manager = &mut sim.equipment_manager;
    manager.next_id = sets.iter().map(|set| set.id + 1).max().unwrap_or(1);
    manager.last_used_set_id = None;
    manager.sets = sets;
}

fn equipment_set(row: &Value) -> Option<EquipmentSet> {
    Some(EquipmentSet {
        id: number(&row["id"])? as i32,
        name: text(&row["name"])?,
        icon: text(&row["icon"]).unwrap_or_default(),
        spec_index: number(&row["specIndex"]).map(|index| index as i32),
        ignored_slots: entries(&row["ignoredSlots"])
            .into_iter()
            .filter(|(_, ignored)| flag(ignored))
            .map(|(slot, _)| slot as i32)
            .collect(),
        item_ids: entries(&row["itemIDs"])
            .into_iter()
            .filter_map(|(slot, item)| Some((slot as i32, id(item)?)))
            .collect(),
        item_locations: Default::default(),
        item_identities: Default::default(),
    })
}

/// Returns the number of filled slots and a label for each skipped one.
fn import_slots(sim: &mut SimState, rows: &Value) -> (i64, Vec<String>) {
    let mut filled = 0;
    let mut skipped = Vec::new();
    if !rows.is_object() {
        return (filled, skipped);
    }
    clear_all_slots(sim);
    for (slot, entry) in entries(rows) {
        let Some(kind) = text(&entry["type"]) else {
            continue;
        };
        match import_slot(sim, slot, &kind, entry) {
            Some(()) => filled += 1,
            None => skipped.push(format!("{slot} ({kind})")),
        }
    }
    sim.know_imported_bar_spells();
    (filled, skipped)
}

fn import_slot(sim: &mut SimState, slot: u32, kind: &str, entry: &Value) -> Option<()> {
    let action = match kind {
        "spell" | "companion" => {
            collections::learn_mount(sim, &entry["mount"]);
            let spell = id(&entry["spellID"]).or_else(|| id(&entry["id"]))?;
            sim.action_bars.insert(slot, spell);
            return Some(());
        }
        "macro" => {
            let index = macro_index(sim, entry)?;
            return assign_macro(sim, slot, index).ok();
        }
        "outfit" => {
            let outfit = number(&entry["id"])? as i64;
            sim.action_outfits.insert(slot, outfit);
            if outfit == 0 {
                sim.equipped_gear_outfit_action_slots.insert(slot);
            }
            return Some(());
        }
        "item" => {
            let item = id(&entry["id"])?;
            collections::learn_toy(sim, item, &entry["toy"]);
            classify_item_id_action(sim, item)
        }
        "summonmount" => mount_action(sim, entry)?,
        "summonpet" => {
            let pet_id = text(&entry["id"])?;
            collections::learn_pet(sim, &pet_id, &entry["pet"])?;
            CollectionAction::BattlePet(pet_id)
        }
        "equipmentset" => CollectionAction::EquipmentSet(equipment_set_id(sim, entry)?),
        "flyout" => {
            let flyout = id(&entry["id"])?;
            import_flyout(sim, flyout, entry)?;
            CollectionAction::Flyout(flyout)
        }
        _ => return None,
    };
    sim.action_collections.insert(slot, action);
    Some(())
}

/// With a subtype the client gives the spell, item or slot that the macro shows
/// (`action_info::macro_action_info`), so only the slot text names the macro.
fn macro_index(sim: &SimState, entry: &Value) -> Option<u32> {
    let shows_target = text(&entry["subType"]).is_some_and(|subtype| !subtype.is_empty());
    if !shows_target {
        return id(&entry["id"]);
    }
    let name = text(&entry["text"])?;
    let position = sim.macros.iter().position(|entry| entry.name == name)?;
    Some(position as u32 + 1)
}

fn mount_action(sim: &mut SimState, entry: &Value) -> Option<CollectionAction> {
    let mount_id = id(&entry["id"])?;
    if mount_id == RANDOM_FAVORITE_MOUNT {
        return Some(CollectionAction::Mount {
            mount_id,
            spell_id: RANDOM_FAVORITE_SPELL,
        });
    }
    collections::learn_mount(sim, &entry["mount"]);
    let mounts = &sim.world.mounts;
    let mount = mounts.iter().find(|mount| mount.mount_id == mount_id)?;
    Some(CollectionAction::Mount {
        mount_id,
        spell_id: mount.spell_id,
    })
}

/// The clients give the ID or the name of the set.
fn equipment_set_id(sim: &SimState, entry: &Value) -> Option<i32> {
    let wanted = text(&entry["id"])?;
    let mut sets = sim.equipment_manager.sets.iter();
    sets.find(|set| set.name == wanted || set.id.to_string() == wanted)
        .map(|set| set.id)
}

fn import_flyout(sim: &mut SimState, flyout_id: u32, entry: &Value) -> Option<()> {
    let row = &entry["flyout"];
    if !row.is_object() {
        return sim.spell_flyouts.contains_key(&flyout_id).then_some(());
    }
    let info = SpellFlyoutInfo {
        name: text(&row["name"]).unwrap_or_default(),
        description: text(&row["description"]).unwrap_or_default(),
        is_known: flag(&row["isKnown"]),
        texture_id: id(&entry["texture"]),
        slots: entries(&row["slots"])
            .into_iter()
            .filter_map(|(_, slot)| flyout_slot(slot))
            .collect(),
    };
    if sim.spell_flyouts.insert(flyout_id, info).is_none() {
        sim.spell_flyout_order.push(flyout_id);
    }
    Some(())
}

fn flyout_slot(row: &Value) -> Option<SpellFlyoutSlot> {
    let spell_id = id(&row["spellID"])?;
    Some(SpellFlyoutSlot {
        spell_id,
        override_spell_id: id(&row["overrideSpellID"]).unwrap_or(spell_id),
        is_known: flag(&row["isKnown"]),
        spell_name: text(&row["name"]),
        spec_id: number(&row["specID"]).map(|spec| spec as i32),
    })
}
