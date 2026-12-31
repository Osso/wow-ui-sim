//! What the pointer looks like: the only source of its files, sizes and places.
//!
//! The window gives the picture to the system pointer; a screenshot draws it into the scene.
use crate::lua_api::SimState;
use crate::lua_api::globals::real::cursor_presentation::ERROR_OFFSET;
use crate::lua_api::globals::real::macro_getters::resolved_macro_icon;
use crate::lua_api::state::CursorInfo;

/// One picture of the pointer. The place is relative to the point that the pointer shows, in
/// pixels of the game display.
#[derive(Debug, Clone, PartialEq)]
pub struct CursorLayer {
    /// A texture path; it has an `@crop:` part for a member of an atlas.
    pub path: String,
    pub left: f32,
    pub top: f32,
    pub size: f32,
}

/// UNKNOWN: the native sizes, the point that each picture shows, and the place of the held
/// content. Question 626 asks for them.
const POINTER_SIZE: f32 = 32.0;
const HOT_SPOT: (f32, f32) = (0.0, 0.0);
const HELD_SIZE: f32 = 32.0;
const HELD_CENTER: (f32, f32) = (0.0, 0.0);

enum Source {
    /// `Interface\Cursor\<name>`, on all clients.
    File(&'static str),
    /// `cursor_<name>_<size>`, for the pictures that have no file of their own.
    Atlas(&'static str),
}

use Source::{Atlas, File};

/// The pictures in the order of `Cursormode`, from `PointCursor` = 1. INFERRED from the names.
const PICTURES: [Source; 47] = [
    File("Point"),
    File("Cast"),
    File("Buy"),
    File("Attack"),
    File("Interact"),
    File("Speak"),
    File("Inspect"),
    File("Pickup"),
    File("Taxi"),
    File("Trainer"),
    File("Mine"),
    File("Skin"),
    File("GatherHerbs"),
    File("PickLock"),
    File("Mail"),
    File("LootAll"),
    File("Repair"),
    File("RepairNPC"),
    File("Item"),
    File("SkinHorde"),
    File("SkinAlliance"),
    File("Innkeeper"),
    Atlas("campaignquest"),
    Atlas("campaignquestturnin"),
    File("Quest"),
    File("QuestRepeatable"),
    File("QuestTurnIn"),
    Atlas("legendaryquest"),
    Atlas("legendaryquestturnin"),
    Atlas("important"),
    Atlas("importantturnin"),
    Atlas("wrapper"),
    Atlas("wrapperturnin"),
    Atlas("recurring"),
    Atlas("recurringturnin"),
    File("vehichleCursor"),
    File("MapPinCursor"),
    Atlas("ping"),
    Atlas("enchant"),
    File("StableMaster"),
    Atlas("palette"),
    Atlas("broom"),
    Atlas("holdinghand"),
    Atlas("grabbinghand"),
    File("UI-Cursor-Move"),
    File("UI-Cursor-Size"),
    // GamepadInteractCursor, only on PTR and Forever.
    File("Interact"),
];

/// The pictures of the pointer, the lowest first. None means that no pointer shows.
pub fn cursor_layers(sim: &SimState) -> Vec<CursorLayer> {
    let held = sim
        .cursor_item
        .as_ref()
        .and_then(|cursor| held_icon(sim, cursor))
        .and_then(icon_path)
        .map(|path| CursorLayer {
            path,
            left: HELD_CENTER.0 - HELD_SIZE / 2.0,
            top: HELD_CENTER.1 - HELD_SIZE / 2.0,
            size: HELD_SIZE,
        });
    let storage = &sim.cursor_storage;
    let pointer = storage
        .presentation_custom
        .clone()
        .or_else(|| pointer_path(storage.presentation_display))
        .map(|path| CursorLayer {
            path,
            left: -HOT_SPOT.0,
            top: -HOT_SPOT.1,
            size: POINTER_SIZE,
        });
    held.into_iter().chain(pointer).collect()
}

fn pointer_path(selector: u8) -> Option<String> {
    let (unable, mode) = match selector.checked_sub(ERROR_OFFSET) {
        Some(mode) if mode > 0 => ("Unable", mode),
        _ => ("", selector),
    };
    match PICTURES.get(usize::from(mode.checked_sub(1)?))? {
        File(name) => Some(format!(r"Interface\Cursor\{unable}{name}")),
        Atlas(name) => atlas_path(&format!("cursor_{unable}{name}_{POINTER_SIZE}")),
    }
}

fn atlas_path(name: &str) -> Option<String> {
    let info = crate::atlas::get_atlas_info(name)?.info;
    Some(format!(
        "{}@crop:{:.6},{:.6},{:.6},{:.6}",
        info.file,
        info.left_tex_coord,
        info.right_tex_coord,
        info.top_tex_coord,
        info.bottom_tex_coord
    ))
}

fn icon_path(icon: u32) -> Option<String> {
    let path = crate::manifest_interface_data::get_texture_path(icon)?;
    Some(format!(r"Interface\{}", path.replace('/', r"\")))
}

/// The icon of the held content. Money and a stable pet have none here: their native pictures are
/// UNKNOWN.
fn held_icon(sim: &SimState, cursor: &CursorInfo) -> Option<u32> {
    match cursor {
        CursorInfo::Action { spell_id, .. }
        | CursorInfo::Spell { spell_id }
        | CursorInfo::PetAction { spell_id, .. }
        | CursorInfo::Mount { spell_id, .. } => crate::spell_lookup::get_spell_icon(*spell_id),
        CursorInfo::Talent { talent_id, .. } => {
            let selected_entry = sim.talents.node_selections.get(talent_id).copied();
            crate::c_api::spell_id_for_talent(*talent_id, selected_entry)
                .and_then(crate::spell_lookup::get_spell_icon)
        }
        CursorInfo::Item { item_id, .. }
        | CursorInfo::ActionBar { item_id }
        | CursorInfo::VirtualItem { item_id, .. } => Some(sim.shown_item_icon(*item_id)),
        CursorInfo::Macro { macro_index } => {
            let slot = usize::try_from(*macro_index).ok()?.checked_sub(1)?;
            resolved_macro_icon(&sim.macros.get(slot)?.icon)
        }
        CursorInfo::EquipmentSet { set_id } => {
            let mut sets = sim.equipment_manager.sets.iter();
            resolved_macro_icon(&sets.find(|set| set.id == *set_id)?.icon)
        }
        CursorInfo::Currency { currency_id } => {
            Some(sim.currency_info.get(currency_id)?.icon_file_id)
        }
        CursorInfo::BattlePet { pet_id } => {
            let mut pets = sim.world.pets.iter();
            Some(pets.find(|pet| pet.pet_id == *pet_id)?.icon)
        }
        #[cfg(modern_retail_api)]
        CursorInfo::TransmogOutfit { outfit_id } => {
            let mut outfits = sim.transmog_outfit_catalog.entries.iter();
            let outfit = outfits.find(|outfit| outfit.outfit_id == *outfit_id)?;
            u32::try_from(outfit.icon).ok()
        }
        #[cfg(not(modern_retail_api))]
        CursorInfo::TransmogOutfit { .. } => None,
        CursorInfo::Money { .. } | CursorInfo::StablePet { .. } => None,
    }
}

#[cfg(test)]
#[path = "cursor_picture_tests.rs"]
mod tests;
