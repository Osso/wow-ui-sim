//! What the pointer looks like: the only source of its names, files and sizes (clean-room answer 626).
//!
//! The window gives the picture to the system pointer; a screenshot draws it into the scene.
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::SimState;
use crate::lua_api::globals::real::cursor_presentation::ERROR_OFFSET;
use crate::lua_api::globals::real::macro_getters::resolved_macro_icon;
use crate::lua_api::state::CursorInfo;

/// The picture of the pointer. Its top left corner is the point that it shows.
#[derive(Debug, Clone, PartialEq)]
pub struct CursorPicture {
    /// Texture paths, the lowest first; a member of an atlas has an `@crop:` part. A pixel of a
    /// higher picture replaces the one below it unless it is clear.
    pub paths: Vec<String>,
    /// Pixels of each side.
    pub size: u32,
}

/// `cursorSizePreferred` selects one of these.
pub const SIZES: [u32; 5] = [32, 48, 64, 96, 128];
/// The mask of held content has only the sizes 32 and 64.
pub const LARGE_MASK: usize = 2;

/// The file and the `SetCursor` name of each `Cursormode`, from `PointCursor` = 1. The files are
/// VERIFIED; which name selects which file is INFERRED. The names of the modes with None are
/// UNKNOWN.
#[rustfmt::skip]
const MODES: [(&str, Option<&str>); 47] = [
    ("Point", Some("POINT")),
    ("Cast", Some("CAST")),
    ("Buy", Some("BUY")),
    ("Attack", Some("ATTACK")),
    ("Interact", Some("INTERACT")),
    ("Speak", Some("SPEAK")),
    ("Inspect", Some("INSPECT")),
    ("Pickup", Some("PICKUP")),
    ("Taxi", Some("TAXI")),
    ("Trainer", Some("TRAINER")),
    ("Mine", Some("MINE")),
    ("Skin", Some("SKIN")),
    ("GatherHerbs", None),
    ("PickLock", None),
    ("Mail", Some("MAIL")),
    ("LootAll", Some("LOOT_ALL")),
    ("Repair", Some("REPAIR")),
    ("RepairNPC", Some("REPAIRNPC")),
    ("Item", Some("ITEM")),
    ("SkinHorde", Some("SKIN_HORDE")),
    ("SkinAlliance", Some("SKIN_ALLIANCE")),
    ("Innkeeper", Some("INNKEEPER")),
    ("CampaignQuest", Some("CAMPAIGN_QUEST")),
    ("CampaignQuestTurnIn", Some("CAMPAIGN_QUEST_TURNIN")),
    ("Quest", Some("QUEST")),
    ("QuestRepeatable", Some("QUEST_REPEATABLE")),
    ("QuestTurnIn", Some("QUEST_TURNIN")),
    ("LegendaryQuest", Some("QUEST_LEGENDARY")),
    ("LegendaryQuestTurnIn", Some("QUEST_LEGENDARY_TURNIN")),
    ("Important", Some("QUEST_IMPORTANT")),
    ("ImportantTurnIn", Some("QUEST_IMPORTANT_TURNIN")),
    ("Wrapper", None),
    ("Wrapperturnin", None),
    ("Recurring", Some("QUEST_RECURRING")),
    ("Recurringturnin", Some("QUEST_RECURRING_TURNIN")),
    ("vehichleCursor", Some("VEHICLE")),
    ("MapPinCursor", Some("MAP_PIN")),
    ("Ping", Some("PING")),
    ("Enchant", Some("ENCHANT")),
    ("Stablemaster", Some("STABLEMASTER")),
    ("Palette", Some("PALETTE")),
    ("Broom", Some("BROOM")),
    ("holdingHand", Some("HOLDING_HAND")),
    ("GrabbingHand", Some("GRABBING_HAND")),
    ("UI-Cursor-Move", Some("UI_MOVE")),
    ("UI-Cursor-Size", Some("UI_RESIZE")),
    ("GamepadInteract", Some("GAMEPAD_INTERACT")),
];
/// The modes from `UI-Cursor-Move` have no error picture.
const ERROR_MODES: u8 = 44;
/// Only PTR and Forever have the last mode.
const MODE_COUNT: u8 = 46 + matches!(ACTIVE, ClientProfile::Ptr | ClientProfile::WowForever) as u8;

/// The display selector of a `SetCursor` name.
pub fn selector_by_name(name: &str) -> Option<u8> {
    let name = name.to_ascii_uppercase();
    let name = name.strip_suffix("_CURSOR")?;
    let (name, offset, count) = match name.strip_suffix("_ERROR") {
        Some(name) => (name, ERROR_OFFSET, ERROR_MODES),
        None => (name, 0, MODE_COUNT),
    };
    (1..=count)
        .find(|mode| MODES[usize::from(*mode) - 1].1 == Some(name))
        .map(|mode| mode + offset)
}

/// None means that no pointer shows. `display_scale` is the number of physical pixels for one
/// logical pixel of the window.
pub fn cursor_picture(sim: &SimState, display_scale: f32) -> Option<CursorPicture> {
    if sim.forever_startup.cursor_hidden {
        return None;
    }
    let index = size_index(sim, display_scale);
    let held = sim
        .cursor_item
        .as_ref()
        .and_then(|cursor| held_icon(sim, cursor))
        .and_then(icon_path);
    if let Some(icon) = held {
        // VERIFIED for items on Retail, INFERRED for other content: the mask replaces the pointer.
        let (mask, size) = named_picture("Item", if index == 0 { 0 } else { LARGE_MASK });
        return Some(CursorPicture {
            paths: vec![icon, mask],
            size,
        });
    }
    let storage = &sim.cursor_storage;
    let (path, size) = match &storage.presentation_custom {
        Some(path) => (path.clone(), SIZES[0]),
        None => named_picture(&picture_name(storage.presentation_display)?, index),
    };
    Some(CursorPicture {
        paths: vec![path],
        size,
    })
}

/// A preference outside the table is automatic, INFERRED.
pub fn size_index(sim: &SimState, display_scale: f32) -> usize {
    let preferred = sim
        .cvars
        .get("cursorSizePreferred")
        .and_then(|value| value.parse::<usize>().ok())
        .filter(|index| *index < SIZES.len());
    // VERIFIED on Mists; INFERRED on Era, Anniversary and Wrath.
    let limits: &[f32] = if ACTIVE.shares_retail_12_api() {
        &[1.3, 2.0, 3.0, 4.0]
    } else {
        &[1.3]
    };
    preferred.unwrap_or_else(|| {
        limits
            .iter()
            .filter(|limit| display_scale > **limit)
            .count()
    })
}

pub fn picture_name(selector: u8) -> Option<String> {
    if (1..=MODE_COUNT).contains(&selector) {
        return Some(MODES[usize::from(selector) - 1].0.to_owned());
    }
    let mode = selector
        .checked_sub(ERROR_OFFSET)
        .filter(|mode| (1..=ERROR_MODES).contains(mode))?;
    Some(format!("Unable{}", MODES[usize::from(mode) - 1].0))
}

/// The atlas member with the largest size up to the wanted one, else the file.
pub fn named_picture(name: &str, index: usize) -> (String, u32) {
    SIZES[..=index]
        .iter()
        .rev()
        .find_map(|size| Some((atlas_path(&format!("cursor_{name}_{size}"))?, *size)))
        .unwrap_or_else(|| (format!(r"Interface\Cursor\{name}"), SIZES[0]))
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

pub fn icon_path(icon: u32) -> Option<String> {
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
        CursorInfo::Flyout { flyout_id } => {
            sim_base::lua_api::globals::spellbook_data::flyouts::icon(sim, *flyout_id)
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
