//! Mounts, toys and battle pets that a captured action slot names.

use super::fields::{flag, id, number, text};
use crate::items::get_item;
use crate::lua_api::state::SimState;
use crate::lua_api::state_types::{MountData, PetData, ToyData};
use serde_json::Value;

/// Collects a mount that the simulator has, or adds the captured one.
pub(super) fn learn_mount(sim: &mut SimState, row: &Value) {
    let Some(mount) = captured_mount(row) else {
        return;
    };
    let mounts = &mut sim.world.mounts;
    let known = mounts
        .iter_mut()
        .find(|known| known.mount_id == mount.mount_id);
    match known {
        Some(known) => {
            known.is_collected = true;
            known.is_usable = mount.is_usable;
        }
        None => mounts.push(mount),
    }
}

fn captured_mount(row: &Value) -> Option<MountData> {
    let mount_type = id(&row["mountTypeID"]).unwrap_or_default();
    Some(MountData {
        mount_id: id(&row["mountID"])?,
        name: text(&row["name"])?,
        spell_id: id(&row["spellID"])?,
        icon: id(&row["icon"]).unwrap_or_default(),
        is_collected: true,
        is_usable: flag(&row["isUsable"]),
        mount_type,
        filter_type: filter_type(mount_type),
        source_type: number(&row["sourceType"]).unwrap_or_default() as i32,
        source_text: text(&row["source"]).unwrap_or_default(),
        lore_text: text(&row["description"]).unwrap_or_default(),
        link_selection: None,
        faction: None,
        player_condition: None,
    })
}

/// The journal filter: 1 ground, 2 flying, 3 aquatic. INFERRED from the mounts of each type.
fn filter_type(mount_type: u32) -> i32 {
    match mount_type {
        242 | 247 | 248 | 402 | 424 | 436 | 437 => 2,
        231 | 232 | 254 | 407 | 412 => 3,
        _ => 1,
    }
}

pub(super) fn learn_toy(sim: &mut SimState, item_id: u32, row: &Value) {
    if !row.is_object() {
        return;
    }
    let toys = &mut sim.world.toys;
    if let Some(toy) = toys.iter_mut().find(|toy| toy.item_id == item_id) {
        toy.is_collected = true;
        return;
    }
    let item = get_item(item_id);
    toys.push(ToyData {
        item_id,
        name: text(&row["name"])
            .or_else(|| item.map(|item| item.name.to_string()))
            .unwrap_or_default(),
        icon: id(&row["icon"])
            .or_else(|| item.map(|item| item.icon_file_data_id))
            .unwrap_or_default(),
        is_collected: true,
        is_usable: true,
    });
}

/// Returns `None` when neither the simulator nor the capture has the pet.
pub(super) fn learn_pet(sim: &mut SimState, pet_id: &str, row: &Value) -> Option<()> {
    let pets = &mut sim.world.pets;
    let known = pets.iter().position(|pet| pet.pet_id == pet_id);
    match (known, captured_pet(pet_id, row)) {
        (Some(position), Some(pet)) => pets[position] = pet,
        (None, Some(pet)) => pets.push(pet),
        (Some(_), None) => {}
        (None, None) => return None,
    }
    Some(())
}

fn captured_pet(pet_id: &str, row: &Value) -> Option<PetData> {
    Some(PetData {
        pet_id: pet_id.to_owned(),
        species_id: id(&row["speciesID"])?,
        name: text(&row["name"])?,
        icon: id(&row["icon"]).unwrap_or_default(),
        // The Lua index starts at one (`PetData::pet_type_index`).
        pet_type: id(&row["petType"]).unwrap_or(1) as i32 - 1,
        source_index: None,
        level: id(&row["level"]).unwrap_or(1) as i32,
        quality: id(&row["rarity"]).unwrap_or(1) as i32,
        is_collected: true,
        custom_name: text(&row["customName"]).filter(|name| !name.is_empty()),
        is_favorite: flag(&row["isFavorite"]),
        release_allowed: false,
        journal_species_flags: None,
        journal_owned_flags: None,
        can_attach_to_decor: false,
        creature_model_scale: Some(1.0),
    })
}
