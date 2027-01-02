use crate::c_api::c_encounter_journal_loot::{loot_filter_type, matches_loot_slot};
use crate::c_api::c_transmog_sets::ROW_INVENTORY_TYPE_OFFSET;
use crate::encounter_journal_data as data;
use crate::items;
use crate::lua_api::globals::real::stdlib_arguments::usage_integer;
use crate::lua_api::globals::strings::string_data::game_enums::ITEM_QUALITY_COLORS_DATA;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set, val_to_string,
};
use crate::lua_api::state::EncounterJournalState;
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::lua_api::globals::missing_surface::encounter_journal::loot::LootRow;
use sim_base::lua_api::globals::missing_surface::encounter_journal::loot::drops_at;
use sim_base::lua_api::globals::missing_surface::encounter_journal::loot::one_row_per_item;

// Display labels (enUS): data/blizzard/db2/retail-12.1.5.70783/GlobalStrings-ej-slot-subset.csv.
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

/// The modifier of a link for the content tuning.
#[cfg(feature = "retail-12-1-5")]
const CONTENT_TUNING: u8 = 28;

pub fn get_loot_info(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = u32::from_stack(state, 1)?;
    let table = build_loot_table(state, item_id, 0, 0)?;
    state.push(table);
    Ok(1)
}

pub fn get_loot_info_by_index(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)? as usize;
    let encounter_index = Option::<u32>::from_stack(state, 2)?.unwrap_or(1) as usize;
    let found = index
        .checked_sub(1)
        .and_then(|offset| selected_loot(state).ok()?.into_iter().nth(offset))
        .and_then(|row| {
            let offset = encounter_index.checked_sub(1)?;
            Some((row.item_id, *row.encounters.get(offset)?))
        });
    let Some((item_id, encounter_id)) = found else {
        return Ok(0);
    };
    let difficulty = borrow_state(state)?.encounter_journal.difficulty;
    let table = build_loot_table(state, item_id, encounter_id, difficulty)?;
    state.push(table);
    Ok(1)
}

pub fn instance_has_loot(state: &mut LuaState) -> LuaResult<u32> {
    let instance_id = borrow_state(state)?.encounter_journal.current_instance;
    let has_loot = data::encounters_for_instance(instance_id)
        .iter()
        .any(|e| !data::loot_for_encounter(e.id).is_empty());
    state.push(Val::Bool(has_loot));
    Ok(1)
}

pub fn ej_get_num_loot(state: &mut LuaState) -> LuaResult<u32> {
    let count = selected_loot(state)?.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

pub fn ej_get_loot_info_by_index_global(state: &mut LuaState) -> LuaResult<u32> {
    get_loot_info_by_index(state)
}

pub fn ej_get_loot_filter(state: &mut LuaState) -> LuaResult<u32> {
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

pub fn ej_set_loot_filter(state: &mut LuaState) -> LuaResult<u32> {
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

pub fn ej_reset_loot_filter(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    sim.encounter_journal.class_filter = 0;
    sim.encounter_journal.spec_filter = 0;
    Ok(0)
}

/// Sort order by `Enum.InventoryType`. VERIFIED (answer 463) on Retail, PTR, Forever and Mists.
const INV_TYPE_SORT_ORDER: [u8; 29] = [
    0, 10, 11, 12, 0, 14, 18, 19, 20, 16, // 0 to 9
    17, 21, 22, 4, 6, 5, 13, 1, 0, 15, // 10 to 19
    14, 2, 3, 7, 0, 8, 5, 0, 9, // 20 to 28
];

/// The highest argument with a result; the types without an entry in the table give 0.
const LAST_SORTED_ROW_TYPE: i32 = 35;

pub fn ej_get_inv_type_sort_order(state: &mut LuaState) -> LuaResult<u32> {
    let row_type = i32::from_stack(state, 1)?;
    if !(ROW_INVENTORY_TYPE_OFFSET..=LAST_SORTED_ROW_TYPE).contains(&row_type) {
        return Ok(0);
    }
    let inventory_type = (row_type - ROW_INVENTORY_TYPE_OFFSET) as usize;
    let order = INV_TYPE_SORT_ORDER.get(inventory_type).copied();
    state.push(Val::Num(f64::from(order.unwrap_or(0))));
    Ok(1)
}

/// The encounters of the selection that drop the item. The errors are VERIFIED on Retail and Forever (clean
/// room 657, 11).
pub fn ej_get_num_encounters_for_loot_by_index(state: &mut LuaState) -> LuaResult<u32> {
    let index = usage_integer(state, "Usage: EJ_GetNumEncountersForLootByIndex(index)")?;
    let loot = selected_loot(state)?;
    let row = usize::try_from(index)
        .ok()
        .and_then(|index| loot.get(index.checked_sub(1)?))
        .ok_or_else(|| rilua::runtime_error("Invalid Index"))?;
    state.push(Val::Num(row.encounters.len() as f64));
    Ok(1)
}

pub fn ej_is_loot_list_out_of_date(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

fn build_loot_table(
    state: &mut LuaState,
    item_id: u32,
    encounter_id: u32,
    difficulty: u32,
) -> LuaResult<Val> {
    let table = create_table(state);
    let (item, icon) = borrow_state(state).map_or((None, 134400), |sim| {
        (sim.item_info(item_id), sim.shown_item_icon(item_id))
    });
    let name_str = item.map(|i| i.name).unwrap_or("");
    let icon_id = f64::from(icon);
    let quality_color = loot_quality_color_code(item);
    let link_str = item_link(state, item_id, item, difficulty)?;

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
    Ok(table)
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

/// The link of the item as it drops at the difficulty. VERIFIED on Retail (clean-room answer 683):
/// its only bonus list is the marker for the bonus trees, and modifier 28 is the content tuning.
#[cfg(feature = "retail-12-1-5")]
fn item_link(
    state: &LuaState,
    item_id: u32,
    item: Option<&items::ItemInfo>,
    difficulty: u32,
) -> LuaResult<String> {
    use sim_base::c_api::item_descriptor::{ItemDescriptor, ItemModifier, ParsedItemLink, tables};
    use sim_base::c_api::item_spell::c_item::{item_link, link_character};
    use sim_base::c_api::map_difficulty::{content_tuning_at, selected_item_context};

    let Some(item) = item else {
        return Ok(String::new());
    };
    let context = selected_item_context(state, difficulty as i32)?;
    let mut descriptor = ItemDescriptor::of_source(item_id, context);
    let tuning = match tables::item_content_tuning(item_id) {
        0 => content_tuning_at(state, difficulty as i32)?,
        tuning => tuning,
    };
    if tuning != 0 {
        descriptor.modifiers.push(ItemModifier {
            key: CONTENT_TUNING,
            value: tuning,
        });
    }
    let link = ParsedItemLink {
        descriptor,
        ..ParsedItemLink::default()
    };
    let sim = borrow_state(state)?;
    Ok(item_link(item, &link.payload(link_character(&sim))))
}

/// UNKNOWN for these clients: the fields after the item ID.
#[cfg(not(feature = "retail-12-1-5"))]
fn item_link(
    _state: &LuaState,
    item_id: u32,
    item: Option<&items::ItemInfo>,
    _difficulty: u32,
) -> LuaResult<String> {
    if item_id == 0 {
        return Ok(String::new());
    }
    let name = item.map_or("Unknown", |item| item.name);
    Ok(format!("|cffffffff|Hitem:{item_id}|h[{name}]|h|r"))
}

fn inv_type_slot(inv_type: u8) -> &'static str {
    INVENTORY_TYPE_SLOTS
        .iter()
        .find_map(|(id, name)| (*id == inv_type).then_some(*name))
        .unwrap_or("")
}

fn selected_loot(state: &LuaState) -> LuaResult<Vec<LootRow>> {
    let sim = borrow_state(state)?;
    let journal = &sim.encounter_journal;
    let mut loot = available_loot(journal);
    loot.retain(|row| matches_loot_slot(&sim, row.item_id, journal.slot_filter));
    Ok(one_row_per_item(&loot))
}

fn available_loot(journal: &EncounterJournalState) -> Vec<&'static data::Loot> {
    let encounter_id = journal.current_encounter;
    let instance_id = journal.current_instance;
    let difficulty = journal.difficulty;
    if encounter_id != 0 {
        return data::loot_for_encounter(encounter_id)
            .iter()
            .copied()
            .filter(|loot| drops_at(loot, difficulty))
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
