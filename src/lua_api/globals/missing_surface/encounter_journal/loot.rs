use crate::c_api::c_encounter_journal_loot::{loot_filter_type, matches_loot_slot};
use crate::c_api::c_transmog_sets::ROW_INVENTORY_TYPE_OFFSET;
use crate::encounter_journal_data as data;
use crate::items;
use crate::lua_api::globals::strings::string_data::game_enums::ITEM_QUALITY_COLORS_DATA;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set, val_to_string,
};
use crate::lua_api::state::EncounterJournalState;
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

// Display labels (enUS): data/db2/retail-12.1.5.70783/GlobalStrings-ej-slot-subset.csv.
// INFERRED R88h119: EncounterJournalItemMixin consumes slot as display-ready text.
const INVENTORY_TYPE_SLOTS: &[(u8, &str)] = &[
    (1, "Head"),
    (2, "Neck"),
    (3, "Shoulder"),
    (4, "Shirt"),
    (5, "Chest"),
    (6, "Waist"),
    (7, "Legs"),
    (8, "Feet"),
    (9, "Wrist"),
    (10, "Hands"),
    (11, "Finger"),
    (12, "Trinket"),
    (13, "One-Hand"),
    (14, "Off Hand"),
    (15, "Ranged"),
    (16, "Back"),
    (17, "Two-Hand"),
    (20, "Chest"),
    (21, "Main Hand"),
    (22, "Off Hand"),
    (23, "Held In Off-hand"),
    (25, "Thrown"),
    (26, "Ranged"),
    (28, "Relic"),
];

pub(super) fn get_loot_info(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = u32::from_stack(state, 1)?;
    let table = build_loot_table(state, item_id, 0);
    state.push(table);
    Ok(1)
}

pub(super) fn get_loot_info_by_index(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)? as usize;
    let loot = selected_loot(state)?;
    let Some(row) = index.checked_sub(1).and_then(|offset| loot.get(offset)) else {
        return Ok(0);
    };
    let table = build_loot_table(state, row.item_id, row.encounter_id);
    state.push(table);
    Ok(1)
}

pub(super) fn instance_has_loot(state: &mut LuaState) -> LuaResult<u32> {
    let instance_id = borrow_state(state)?.encounter_journal.current_instance;
    let has_loot = data::encounters_for_instance(instance_id)
        .iter()
        .any(|e| !data::loot_for_encounter(e.id).is_empty());
    state.push(Val::Bool(has_loot));
    Ok(1)
}

pub(super) fn ej_get_num_loot(state: &mut LuaState) -> LuaResult<u32> {
    let count = selected_loot(state)?.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

pub(super) fn ej_get_loot_info_by_index_global(state: &mut LuaState) -> LuaResult<u32> {
    get_loot_info_by_index(state)
}

pub(super) fn ej_get_loot_filter(state: &mut LuaState) -> LuaResult<u32> {
    let (class_filter, spec_filter) = {
        let sim = borrow_state(state)?;
        (
            sim.encounter_journal.class_filter,
            sim.encounter_journal.spec_filter,
        )
    };
    state.push(Val::Num(class_filter as f64));
    state.push(Val::Num(spec_filter as f64));
    Ok(2)
}

pub(super) fn ej_set_loot_filter(state: &mut LuaState) -> LuaResult<u32> {
    let class_filter = loot_filter_arg_or_zero(state, 1);
    let spec_filter = loot_filter_arg_or_zero(state, 2);
    let mut sim = borrow_state_mut(state)?;
    sim.encounter_journal.class_filter = class_filter;
    sim.encounter_journal.spec_filter = spec_filter;
    Ok(0)
}

fn loot_filter_arg_or_zero(state: &LuaState, index: i32) -> u32 {
    u32::from_stack(state, index)
        .ok()
        .or_else(|| {
            val_to_string(state, stack_val(state, index))
                .and_then(|value| value.parse::<u32>().ok())
        })
        .unwrap_or(0)
}

pub(super) fn ej_reset_loot_filter(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    sim.encounter_journal.class_filter = 0;
    sim.encounter_journal.spec_filter = 0;
    Ok(0)
}

pub(super) fn ej_get_inv_type_sort_order(state: &mut LuaState) -> LuaResult<u32> {
    let row_type = i32::from_stack(state, 1).unwrap_or(0);
    let order = match row_type.saturating_sub(ROW_INVENTORY_TYPE_OFFSET) {
        1 => 1,                       // INVTYPE_HEAD
        3 => 2,                       // INVTYPE_SHOULDER
        16 => 3,                      // INVTYPE_CLOAK
        5 | 20 => 4,                  // INVTYPE_CHEST / INVTYPE_ROBE
        4 => 5,                       // INVTYPE_BODY (shirt)
        19 => 6,                      // INVTYPE_TABARD
        9 => 7,                       // INVTYPE_WRIST
        10 => 8,                      // INVTYPE_HAND
        6 => 9,                       // INVTYPE_WAIST
        7 => 10,                      // INVTYPE_LEGS
        8 => 11,                      // INVTYPE_FEET
        2 => 12,                      // INVTYPE_NECK
        11 => 13,                     // INVTYPE_FINGER
        12 => 14,                     // INVTYPE_TRINKET
        13 | 17 | 21 | 22 | 26 => 15, // weapons
        14 => 16,                     // INVTYPE_SHIELD
        15 | 23 | 25 | 28 => 17,      // ranged/holdable/relic
        _ => 99,
    };
    state.push(Val::Num(order as f64));
    Ok(1)
}

pub(super) fn ej_get_num_encounters_for_loot_by_index(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(1.0));
    Ok(1)
}

pub(super) fn ej_is_loot_list_out_of_date(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

fn build_loot_table(state: &mut LuaState, item_id: u32, encounter_id: u32) -> Val {
    let table = create_table(state);
    let item = borrow_state(state)
        .ok()
        .and_then(|sim| sim.item_info(item_id));
    let name_str = item.map(|i| i.name).unwrap_or("");
    let icon_id = loot_icon_file_data_id(item) as f64;
    let quality_color = loot_quality_color_code(item);
    let link_str = item_link(item_id, item);

    let name = create_string(state, name_str);
    let item_quality = create_string(state, quality_color);
    let link = create_string(state, &link_str);
    let armor_type = create_string(state, loot_armor_material(item));

    table_set(state, table, "itemID", Val::Num(item_id as f64));
    table_set(state, table, "name", name);
    table_set(state, table, "icon", Val::Num(icon_id));
    table_set(state, table, "itemQuality", item_quality);
    table_set(state, table, "link", link);
    table_set(state, table, "armorType", armor_type);
    table_set(state, table, "encounterID", Val::Num(encounter_id as f64));
    publish_loot_slot(state, table, item);
    publish_loot_display_flags(state, table);
    table
}

/// INFERRED R88h256: project the stored armor subclass name for ordinary
/// wearable armor. Native material and error gates for other slots are unknown.
fn loot_armor_material(item: Option<&items::ItemInfo>) -> &'static str {
    if !cfg!(feature = "retail-12-1-5") {
        return "";
    }
    let Some(item) = item else {
        return "";
    };
    if !matches!(item.inventory_type, 1 | 3 | 5..=10 | 20) {
        return "";
    }
    match (item.item_class, item.item_subclass) {
        (Some(4), Some(subclass @ 1..=4)) => {
            crate::c_api::item_spell::helpers::item_subclass_name(4, i32::from(subclass))
        }
        _ => "",
    }
}

fn publish_loot_slot(state: &mut LuaState, table: Val, item: Option<&items::ItemInfo>) {
    let inventory_type = item.map_or(0, |item| item.inventory_type);
    let slot = create_string(state, inv_type_slot(inventory_type));
    table_set(
        state,
        table,
        "inventoryType",
        Val::Num(f64::from(inventory_type)),
    );
    table_set(state, table, "slot", slot);
    if let Some(filter_type) = loot_filter_type(item) {
        table_set(state, table, "filterType", Val::Num(f64::from(filter_type)));
    }
}

fn publish_loot_display_flags(state: &mut LuaState, table: Val) {
    table_set(state, table, "displayAsPerPlayerLoot", Val::Bool(false));
    table_set(state, table, "displayAsExtremelyRare", Val::Bool(false));
    table_set(state, table, "displayAsVeryRare", Val::Bool(false));
    table_set(state, table, "handError", Val::Bool(false));
    table_set(state, table, "weaponTypeError", Val::Bool(false));
    table_set(state, table, "displaySeasonID", Val::Nil);
}

fn loot_icon_file_data_id(item: Option<&items::ItemInfo>) -> u32 {
    item.and_then(|i| (i.icon_file_data_id != 0).then_some(i.icon_file_data_id))
        .unwrap_or(134400)
}

fn loot_quality_color_code(item: Option<&items::ItemInfo>) -> &'static str {
    let quality = item.map(|i| i.quality).unwrap_or(1);
    item_quality_color_code(quality)
}

fn item_quality_color_code(quality: u8) -> &'static str {
    ITEM_QUALITY_COLORS_DATA
        .iter()
        .find_map(|(index, _, _, _, hex)| (*index == quality as i32).then_some(*hex))
        .unwrap_or("ffffffff")
}

fn item_link(item_id: u32, item: Option<&items::ItemInfo>) -> String {
    if item_id == 0 {
        return String::new();
    }
    let name = item.map_or("Unknown", |item| item.name);
    format!("|cffffffff|Hitem:{item_id}|h[{name}]|h|r")
}

fn inv_type_slot(inv_type: u8) -> &'static str {
    INVENTORY_TYPE_SLOTS
        .iter()
        .find_map(|(id, name)| (*id == inv_type).then_some(*name))
        .unwrap_or("")
}

fn selected_loot(state: &LuaState) -> LuaResult<Vec<&'static data::Loot>> {
    let sim = borrow_state(state)?;
    let journal = &sim.encounter_journal;
    let mut loot = available_loot(journal);
    loot.retain(|row| matches_loot_slot(&sim, row.item_id, journal.slot_filter));
    Ok(loot)
}

fn available_loot(journal: &EncounterJournalState) -> Vec<&'static data::Loot> {
    let encounter_id = journal.current_encounter;
    let instance_id = journal.current_instance;
    let difficulty = journal.difficulty;
    if encounter_id != 0 {
        return data::loot_for_encounter(encounter_id)
            .iter()
            .copied()
            .filter(|l| {
                difficulty == 0
                    || l.difficulty_mask == 0
                    || (l.difficulty_mask & (1 << difficulty.saturating_sub(1)) != 0)
            })
            .collect();
    }
    if instance_id != 0 {
        let mut all = Vec::new();
        for encounter in data::encounters_for_instance(instance_id) {
            all.extend(data::loot_for_encounter(encounter.id).iter().copied());
        }
        return all;
    }
    Vec::new()
}
