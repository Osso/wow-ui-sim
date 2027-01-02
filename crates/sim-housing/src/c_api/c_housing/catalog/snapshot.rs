//! Each serializer leaves one stack root; nested rows never alias model state.

use super::{
    HousingCatalogCategoryRecord, HousingCatalogEntryID, HousingCatalogEntryPresentation,
    HousingCatalogEntryRecord, HousingCatalogEntryVariantID, HousingCatalogSubcategoryRecord,
    HousingCatalogVariantRecord, HousingDecorDyeSlot,
};
use crate::c_api::helpers::set_table_array;
use crate::lua_api::methods::{create_string, create_table, table_set_static};
use rilua::Val;
use rilua::vm::state::LuaState;

fn push_table(state: &mut LuaState) -> Val {
    let table = create_table(state);
    state.push(table);
    table
}

fn attach_child(state: &mut LuaState, parent: Val, field: &'static str, child: Val) {
    table_set_static(state, parent, field, child);
    state.top -= 1;
}

fn set_number(state: &mut LuaState, table: Val, field: &'static str, number: i32) {
    table_set_static(state, table, field, Val::Num(f64::from(number)));
}

fn set_text(state: &mut LuaState, table: Val, field: &'static str, text: &str) {
    let value = create_string(state, text);
    table_set_static(state, table, field, value);
}

fn push_sequence<T>(
    state: &mut LuaState,
    records: &[T],
    push_row: fn(&mut LuaState, &T) -> Val,
) -> Val {
    let sequence = push_table(state);
    for (index, record) in records.iter().enumerate() {
        let row = push_row(state, record);
        set_table_array(state, sequence, (index + 1) as i64, row);
        state.top -= 1;
    }
    sequence
}

pub(super) fn push_category(
    state: &mut LuaState,
    id: i32,
    record: &HousingCatalogCategoryRecord,
) -> Val {
    let row = push_table(state);
    set_number(state, row, "ID", id);
    set_number(state, row, "orderIndex", record.order_index);
    if let Some(name) = &record.name {
        set_text(state, row, "name", name);
    }
    if let Some(icon) = &record.icon {
        set_text(state, row, "icon", icon);
    }
    table_set_static(
        state,
        row,
        "anyStoredEntries",
        Val::Bool(record.any_stored_entries),
    );
    let children = push_integers(state, &record.subcategory_ids);
    attach_child(state, row, "subcategoryIDs", children);
    row
}

pub(super) fn push_subcategory(
    state: &mut LuaState,
    id: i32,
    record: &HousingCatalogSubcategoryRecord,
) -> Val {
    let row = push_table(state);
    set_number(state, row, "ID", id);
    set_number(state, row, "orderIndex", record.order_index);
    set_number(state, row, "parentCategoryID", record.parent_category_id);
    if let Some(name) = &record.name {
        set_text(state, row, "name", name);
    }
    if let Some(icon) = &record.icon {
        set_text(state, row, "icon", icon);
    }
    table_set_static(
        state,
        row,
        "anyStoredEntries",
        Val::Bool(record.any_stored_entries),
    );
    row
}

pub(super) fn push_entry(
    state: &mut LuaState,
    id: &HousingCatalogEntryID,
    record: &HousingCatalogEntryRecord,
) -> Val {
    let row = push_table(state);
    set_number(state, row, "recordID", id.record_id);
    set_number(state, row, "entryType", id.entry_type);
    if let Some(item_id) = record.item_id {
        set_number(state, row, "itemID", item_id);
    }
    for (field, count) in [
        ("totalNumStored", record.total_num_stored),
        ("remainingRedeemable", record.remaining_redeemable),
        ("totalNumPlaced", record.total_num_placed),
    ] {
        if let Some(count) = count {
            table_set_static(state, row, field, Val::Num(f64::from(count)));
        }
    }
    set_text(state, row, "name", &record.name);
    table_set_static(
        state,
        row,
        "isUniqueTrophy",
        Val::Bool(record.is_unique_trophy),
    );
    row
}

pub(super) fn add_entry_presentation(
    state: &mut LuaState,
    row: Val,
    presentation: &HousingCatalogEntryPresentation,
) {
    set_number(state, row, "iconTexture", presentation.icon_texture);
    for (field, count) in [
        ("placementCost", presentation.placement_cost),
        (
            "firstAcquisitionBonus",
            presentation.first_acquisition_bonus,
        ),
    ] {
        table_set_static(state, row, field, Val::Num(f64::from(count)));
    }
    set_text(state, row, "sourceText", &presentation.source_text);
    for (field, flag) in [
        ("canCustomize", presentation.can_customize),
        ("isAllowedIndoors", presentation.is_allowed_indoors),
        ("isAllowedOutdoors", presentation.is_allowed_outdoors),
    ] {
        table_set_static(state, row, field, Val::Bool(flag));
    }
    set_number(state, row, "size", presentation.size);
    if let Some(quality) = presentation.quality {
        set_number(state, row, "quality", quality);
    }
    for (field, ids) in [
        ("categoryIDs", &presentation.category_ids),
        ("subcategoryIDs", &presentation.subcategory_ids),
    ] {
        let sequence = push_integers(state, ids);
        attach_child(state, row, field, sequence);
    }
    let tags = push_table(state);
    for (id, tag) in &presentation.data_tags {
        let tag = create_string(state, tag);
        set_table_array(state, tags, i64::from(*id), tag);
    }
    attach_child(state, row, "dataTagsByID", tags);
}

fn push_integers(state: &mut LuaState, integers: &[i32]) -> Val {
    let sequence = push_table(state);
    for (index, integer) in integers.iter().enumerate() {
        let value = Val::Num(f64::from(*integer));
        set_table_array(state, sequence, (index + 1) as i64, value);
    }
    sequence
}

pub(super) fn push_id(state: &mut LuaState, id: &HousingCatalogEntryVariantID) -> Val {
    let row = push_table(state);
    set_number(state, row, "recordID", id.record_id);
    set_number(state, row, "entryType", id.entry_type);
    set_number(state, row, "variantIdentifier", id.variant_identifier);
    row
}

pub(super) fn push_variant(
    state: &mut LuaState,
    input: &(HousingCatalogEntryVariantID, HousingCatalogVariantRecord),
) -> Val {
    let (id, record) = input;
    let row = push_table(state);
    set_number(state, row, "numStored", record.num_stored);
    let identifier = push_id(state, id);
    attach_child(state, row, "entryVariantID", identifier);
    let dyes = push_sequence(state, &record.dye_slots, push_dye);
    attach_child(state, row, "dyeSlots", dyes);
    row
}

fn push_dye(state: &mut LuaState, dye: &HousingDecorDyeSlot) -> Val {
    let row = push_table(state);
    for (field, value) in [
        ("ID", dye.id),
        ("dyeColorCategoryID", dye.dye_color_category_id),
        ("orderIndex", dye.order_index),
        ("channel", dye.channel),
    ] {
        set_number(state, row, field, value);
    }
    if let Some(color_id) = dye.dye_color_id {
        set_number(state, row, "dyeColorID", color_id);
    }
    if let Some(name) = &dye.dye_color_name {
        set_text(state, row, "dyeColorName", name);
    }
    row
}

pub(super) fn push_variants(
    state: &mut LuaState,
    records: &[(HousingCatalogEntryVariantID, HousingCatalogVariantRecord)],
) -> Val {
    push_sequence(state, records, push_variant)
}

pub(super) fn push_ids(state: &mut LuaState, ids: &[HousingCatalogEntryVariantID]) -> Val {
    push_sequence(state, ids, push_id)
}

#[cfg(modern_retail_api)]
pub(super) fn push_filter_groups(
    state: &mut LuaState,
    groups: &[super::market_inputs::FilterGroup],
) {
    push_sequence(state, groups, push_filter_group);
}

#[cfg(modern_retail_api)]
fn push_filter_group(state: &mut LuaState, group: &super::market_inputs::FilterGroup) -> Val {
    let row = push_table(state);
    set_number(state, row, "groupID", group.group_id);
    set_text(state, row, "groupName", &group.group_name);
    let tags = push_sequence(state, &group.tags, push_filter_tag);
    attach_child(state, row, "tags", tags);
    row
}

#[cfg(modern_retail_api)]
fn push_filter_tag(state: &mut LuaState, tag: &super::market_inputs::FilterTag) -> Val {
    let row = push_table(state);
    set_number(state, row, "tagID", tag.tag_id);
    set_text(state, row, "tagName", &tag.tag_name);
    set_number(state, row, "orderIndex", tag.order_index);
    table_set_static(
        state,
        row,
        "anyAssociatedEntries",
        Val::Bool(tag.any_associated_entries),
    );
    row
}
