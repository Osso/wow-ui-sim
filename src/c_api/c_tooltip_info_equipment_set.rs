//! WM94 §6: `GetEquipmentSet` summarises a saved equipment set.
//!
//! Retail/PTR/Forever `TooltipInfoDocumentation.lua:271` declare the getter.
//!
//! Modelled from WM94: a header double line with the set name and the formatted
//! `ITEMS_VARIABLE_QUANTITY` count, then only nonzero `ITEMS_EQUIPPED`
//! (normal color), `ITEMS_IN_INVENTORY` (highlight color) and
//! `ITEM_SLOTS_IGNORED` (disabled color) counts, then one `ITEM_MISSING` line
//! per missing slot in reverse slot order. The Retail family shares saved-instance
//! availability with the set row; the original clients count saved item IDs.
//! Native line types are UNKNOWN. The header's own color is UNKNOWN on Retail.

use std::collections::{BTreeMap, BTreeSet};

use crate::c_api::item_spell::{SetAvailability, owned_set_availability};
use crate::c_api::tooltip_getter_args::signed;
use crate::client_profile::ACTIVE;
use crate::lua_api::globals::missing_surface::tooltip_info::{
    append_double_line, append_line, compose_tooltip, format_global_numeric, format_global_text,
    global_text, named_color,
};
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::SimState;
use crate::lua_api::state_types::EquipmentSet;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

/// `Enum.TooltipDataType.EquipmentSet` (TooltipInfoSharedDocumentation).
const TOOLTIP_TYPE_EQUIPMENT_SET: f64 = 14.0;
const LINE_TYPE_PLAIN: f64 = 0.0;

/// Saved-set slot labels in inventory-slot order (1-based slots 1..=19).
const SLOT_LABELS: [&str; 19] = [
    "HEADSLOT",
    "NECKSLOT",
    "SHOULDERSLOT",
    "SHIRTSLOT",
    "CHESTSLOT",
    "WAISTSLOT",
    "LEGSSLOT",
    "FEETSLOT",
    "WRISTSLOT",
    "HANDSSLOT",
    "FINGER0SLOT",
    "FINGER1SLOT",
    "TRINKET0SLOT",
    "TRINKET1SLOT",
    "BACKSLOT",
    "MAINHANDSLOT",
    "SECONDARYHANDSLOT",
    "RANGEDSLOT",
    "TABARDSLOT",
];
const RANGED_SLOT: i32 = 18;

const USAGE: &str = "Usage: local data = C_TooltipInfo.GetEquipmentSet(setID)";

pub(crate) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "GetEquipmentSet", get_equipment_set)
}

struct SetSummary {
    id: i32,
    name: String,
    items: u32,
    equipped: u32,
    in_bags: u32,
    ignored: u32,
    missing_slots: BTreeSet<usize>,
}

fn get_equipment_set(state: &mut LuaState) -> LuaResult<u32> {
    let set_id = signed(state, 1, USAGE)?;
    push_equipment_set_tooltip(state, set_id)
}

pub(crate) fn push_equipment_set_tooltip(state: &mut LuaState, set_id: i32) -> LuaResult<u32> {
    let Some(tooltip) = equipment_set_tooltip(state, set_id)? else {
        return crate::c_api::tooltip_data::unknown_getter_failure();
    };
    state.push(tooltip);
    Ok(1)
}

/// The tooltip table of a saved set, or `None` for an unknown set.
pub(crate) fn equipment_set_tooltip(state: &mut LuaState, set_id: i32) -> LuaResult<Option<Val>> {
    let summary = {
        let sim = borrow_state(state)?;
        summarize_set(&sim, set_id)
    };
    summary
        .map(|summary| publish_summary(state, &summary))
        .transpose()
}

fn summarize_set(sim: &SimState, set_id: i32) -> Option<SetSummary> {
    let set = sim
        .equipment_manager
        .sets
        .iter()
        .find(|set| set.id == set_id)?;
    Some(match owned_set_availability(sim, set) {
        Some(availability) => summarize_saved_instances(set, availability),
        None => summarize_legacy_set(sim, set),
    })
}

/// The original clients (Mists 5.5.4, clean room answer 195; INFERRED for the others): a
/// saved item that is worn in any slot counts as equipped, an empty or ignored saved slot
/// is not missing, and the ranged slot is skipped. Slots take items in ascending order
/// (INFERRED). UNKNOWN: where the client searches; the
/// simulator searches the modeled bags.
fn summarize_legacy_set(sim: &SimState, set: &EquipmentSet) -> SetSummary {
    let ignored_slots: BTreeSet<i32> = set.ignored_slots.iter().copied().collect();
    let worn = sim.player.equipped_items.values();
    let mut worn: Vec<u32> = worn.map(|item| item.item_id).collect();
    let carried = sim.bag_items.values();
    let mut carried: Vec<u32> = carried.map(|item| item.item_id).collect();
    let (mut equipped, mut in_bags, mut missing_slots) = (0, 0, BTreeSet::new());
    let saved: BTreeMap<_, _> = set.item_ids.iter().collect();
    for (&slot, &item_id) in saved {
        if item_id == 0 || slot == RANGED_SLOT || ignored_slots.contains(&slot) {
            continue;
        }
        if take(&mut worn, item_id) {
            equipped += 1;
        } else if take(&mut carried, item_id) {
            in_bags += 1;
        } else {
            missing_slots.extend(label_index(slot));
        }
    }
    SetSummary {
        id: set.id,
        name: set.name.clone(),
        items: equipped + in_bags + missing_slots.len() as u32,
        equipped,
        in_bags,
        ignored: ignored_slots.len() as u32,
        missing_slots,
    }
}

/// Removes one `item_id` from `owned`: one owned item fills one saved slot.
fn take(owned: &mut Vec<u32>, item_id: u32) -> bool {
    let found = owned.iter().position(|owned| *owned == item_id);
    found.map(|index| owned.swap_remove(index)).is_some()
}

fn label_index(slot: i32) -> Option<usize> {
    let index = usize::try_from(slot.checked_sub(1)?).ok()?;
    (index < SLOT_LABELS.len()).then_some(index)
}

/// The original clients name each ring and trinket slot.
fn slot_label(index: usize) -> &'static str {
    let key = SLOT_LABELS[index];
    if ACTIVE.shares_retail_12_api() {
        return key;
    }
    match key {
        "FINGER0SLOT" => "FINGER0SLOT_UNIQUE",
        "FINGER1SLOT" => "FINGER1SLOT_UNIQUE",
        "TRINKET0SLOT" => "TRINKET0SLOT_UNIQUE",
        "TRINKET1SLOT" => "TRINKET1SLOT_UNIQUE",
        _ => key,
    }
}

fn summarize_saved_instances(set: &EquipmentSet, availability: SetAvailability) -> SetSummary {
    let missing_slots = availability
        .lost_slots
        .iter()
        .filter_map(|&slot| label_index(slot))
        .collect();
    SetSummary {
        id: set.id,
        name: set.name.clone(),
        items: availability.equipped + availability.in_bags + availability.lost_slots.len() as u32,
        equipped: availability.equipped,
        in_bags: availability.in_bags,
        ignored: set.ignored_slots.len() as u32,
        missing_slots,
    }
}

fn publish_summary(state: &mut LuaState, summary: &SetSummary) -> LuaResult<Val> {
    let tooltip = compose_tooltip(
        state,
        TOOLTIP_TYPE_EQUIPMENT_SET,
        Some(f64::from(summary.id)),
    );
    publish_header(state, tooltip, summary)?;
    publish_count(
        state,
        tooltip,
        "ITEMS_EQUIPPED",
        summary.equipped,
        "NORMAL_FONT_COLOR",
    )?;
    publish_count(
        state,
        tooltip,
        "ITEMS_IN_INVENTORY",
        summary.in_bags,
        "HIGHLIGHT_FONT_COLOR",
    )?;
    publish_count(
        state,
        tooltip,
        "ITEM_SLOTS_IGNORED",
        summary.ignored,
        "DISABLED_FONT_COLOR",
    )?;
    publish_missing_slots(state, tooltip, &summary.missing_slots)?;
    Ok(tooltip)
}

fn publish_header(state: &mut LuaState, tooltip: Val, summary: &SetSummary) -> LuaResult<()> {
    let items = format_global_numeric(state, "ITEMS_VARIABLE_QUANTITY", f64::from(summary.items))?;
    let (name_color, items_color) = header_colors(state);
    append_double_line(
        state,
        tooltip,
        LINE_TYPE_PLAIN,
        &summary.name,
        name_color,
        &items,
        items_color,
    );
    Ok(())
}

type Color = Option<(f64, f64, f64)>;

/// Mists 5.5.4 (clean room answer 195) names the header colors. INFERRED for the other
/// original clients. The Retail family keeps the default color.
fn header_colors(state: &mut LuaState) -> (Color, Color) {
    if ACTIVE.shares_retail_12_api() {
        return (None, None);
    }
    let name = named_color(state, "HIGHLIGHT_FONT_COLOR");
    (name, named_color(state, "NORMAL_FONT_COLOR"))
}

/// WM94 §6: only nonzero counts are published.
fn publish_count(
    state: &mut LuaState,
    tooltip: Val,
    key: &str,
    count: u32,
    color_key: &str,
) -> LuaResult<()> {
    if count == 0 {
        return Ok(());
    }
    let text = format_global_numeric(state, key, f64::from(count))?;
    let color = named_color(state, color_key);
    append_line(state, tooltip, LINE_TYPE_PLAIN, &text, color);
    Ok(())
}

/// WM94 §6: reverse missing-slot order; labels come from the pinned slot strings.
fn publish_missing_slots(
    state: &mut LuaState,
    tooltip: Val,
    missing: &BTreeSet<usize>,
) -> LuaResult<()> {
    let color = named_color(state, "ERROR_COLOR");
    for index in missing.iter().rev() {
        let key = slot_label(*index);
        let label = global_text(state, key)
            .ok_or_else(|| rilua::runtime_error(format!("missing slot label {key}")))?;
        let text = format_global_text(state, "ITEM_MISSING", &label)?;
        append_line(state, tooltip, LINE_TYPE_PLAIN, &text, color);
    }
    Ok(())
}
