use super::super::{
    LINE_TYPE_EQUIP_SLOT, LINE_TYPE_ITEM_NAME, LINE_TYPE_SPELL_NAME, TOOLTIP_TYPE_ITEM,
    set_table_array,
};
use super::enchantment_line::{append_enchantment_lines, append_temporary_enchant_line};
use super::item_detail_lines::{
    append_description_line, append_open_hint, append_possession_lines, append_requirement_lines,
};
use super::item_effect_lines::{
    push_item_effect_lines, push_remaining_cooldown_line, push_spell_tooltips_of_effects,
};
use super::item_level_line::append_item_level_line;
use super::item_set_lines::append_item_set_lines;
use super::socket_lines::append_socket_lines;
use crate::c_api::c_paper_doll_info::temporary_enchant;
use crate::c_api::item_descriptor::ParsedItemLink;
use crate::c_api::item_location::ItemSlot;
use crate::c_api::item_spell::helpers::item_class_name;
use crate::c_api::item_spell::item_bound::{is_bound, is_bound_at};
use crate::c_api::item_spell::item_cast::item_cooldown_left_ms;
use crate::c_api::item_spell::item_charges::charges_left;
use crate::c_api::item_spell::item_equip::{dual_wield, identity_at};
use crate::c_api::item_spell::{equip_location_token, equipped_from_bag_item};
use crate::c_api::item_spell::{item_link_for_id, item_link_for_parsed};
use crate::c_api::socket_types::socket_rows;
use crate::c_api::weapon_enchants::WeaponEnchant;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::item_values::{ValueLine, damage_and_armor_lines, item_values, resistance_lines};
use crate::items;
use crate::lua_api::frame::methods::widgets::tooltip::text_markup::{
    TooltipColorSegment, tooltip_line_text_and_color,
};
use crate::lua_api::globals::real::pet_spell_book;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, call_function_state, create_string, create_table,
    registry_table_or_create, table_get, table_set, val_to_string,
};
use crate::lua_api::script_helpers::collect_lua_error;
use crate::lua_api::state::{BagItem, EquippedItem, SimState};
use crate::lua_bridge::stack_val;
use crate::shown_item_types::{
    AQUATIC_MOUNTS, FLYING_MOUNTS, FREE_OFF_HAND_WEAPONS, shown_subclasses,
};
use crate::spell_description_resolver::amount_text::stat_amount_text;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_inventory::ItemSocketProjectionRow;

const ITEM_CLASS_PROJECTILE: u8 = 6;
/// The class and the subclass of an item that teaches a mount.
const MOUNT_KIND: (u8, u8) = (15, 5);
const LINE_TYPE_SELL_PRICE: f64 = 11.0;
const SELL_PRICE_REQUEST_MODE: u8 = 0;
const SELL_PRICE_NO_INVENTORY_TYPE: u8 = 0;
const SELL_PRICE_CALCULATED_ITEM_CLASS: u8 = 3;
const SELL_PRICE_CALCULATED_ITEM_SUBCLASS: u8 = 11;
const SELL_PRICE_EXCLUSION_FLAGS_1: u32 = 4096;
const SELL_PRICE_FORCE_STORED_FLAGS_1: u32 = 16384;
const SELL_PRICE_EXCLUSION_FLAGS_3: u32 = 524288;
const SELL_PRICE_PREVIEW_EXCEPTION_FLAGS_3: u32 = 32768;
const SELL_PRICE_ITEM_STATUS_FLAGS: u32 = 1;
const SELL_PRICE_ITEM_STATUS_FLAGS_0: u32 = 4096;
const SELL_PRICE_INSTANCE_STATUS_MARKER: u32 = 2;
const SELL_PRICE_STATUS_DURATION_SECONDS: i64 = 7_200;

/// INFERRED (simulator mapping; R88aw.1-.3): carry each supported getter's request, preview and instance inputs.
#[derive(Clone, Copy)]
pub(super) struct RetailSellPriceRequest {
    request_mode: u8,
    preview: bool,
    item_instance_location: Option<(i32, i32)>,
}

impl RetailSellPriceRequest {
    pub(super) const fn without_instance(preview: bool) -> Self {
        Self {
            request_mode: SELL_PRICE_REQUEST_MODE,
            preview,
            item_instance_location: None,
        }
    }

    pub(super) const fn bag_item(bag: i32, slot: i32) -> Self {
        Self {
            request_mode: SELL_PRICE_REQUEST_MODE,
            preview: false,
            item_instance_location: Some((bag, slot)),
        }
    }
}

#[cfg(all(test, any(feature = "profile-retail", feature = "client-ptr")))]
#[path = "builder_contract_tests.rs"]
mod builder_contract_tests;

pub(super) fn color_table(state: &mut LuaState, r: f64, g: f64, b: f64, a: f64) -> Val {
    let key = state.gc.intern_string(b"CreateColor");
    let create_color = state
        .gc
        .tables
        .get(state.global)
        .map(|globals| globals.get_str(key, &state.gc.string_arena))
        .unwrap_or(Val::Nil);
    match call_function_state(
        state,
        create_color,
        &[Val::Num(r), Val::Num(g), Val::Num(b), Val::Num(a)],
    ) {
        Ok(color) => color,
        Err(_) => create_table(state),
    }
}

pub(super) fn push_tooltip_line(
    state: &mut LuaState,
    lines: Val,
    index: i64,
    line_type: f64,
    left_text: &str,
    left_color: Option<(f64, f64, f64)>,
    wrap: bool,
) -> Val {
    // CreateColor executes Lua and may collect; Rust-held Vals are not GC roots.
    let saved_top = state.top;
    state.push(lines);
    let line = create_table(state);
    set_table_array(state, lines, index, line);
    let line_type = remap_line_type(state, line_type, left_color, 1.0);
    table_set(state, line, "type", Val::Num(line_type));
    if uses_modern_tooltip_data() {
        publish_modern_line(state, line, left_text, left_color);
    } else {
        publish_legacy_line(state, line, left_text, left_color);
    }
    if wrap {
        table_set(state, line, "wrapText", Val::Bool(true));
    }
    state.top = saved_top;
    line
}

fn publish_modern_line(state: &mut LuaState, line: Val, text: &str, rgb: Option<(f64, f64, f64)>) {
    let rgb = rgb.unwrap_or_else(|| normal_color(state));
    let color = color_table(state, rgb.0, rgb.1, rgb.2, 1.0);
    crate::c_api::tooltip_data::publish_rgb(state, color, rgb);
    crate::c_api::tooltip_data::publish_side(state, line, false, Some(text), color);
}

fn publish_legacy_line(state: &mut LuaState, line: Val, text: &str, rgb: Option<(f64, f64, f64)>) {
    let parsed = tooltip_line_text_and_color(state, text, rgb);
    let left_text_val = create_string(state, &parsed.text);
    table_set(state, line, "leftText", left_text_val);
    publish_legacy_color(state, line, "leftColor", parsed.color);
    if !parsed.segments.is_empty() {
        let segments = color_segment_table(state, parsed.segments);
        table_set(state, line, "leftColorSegments", segments);
    }
}

/// INFERRED for Forever: each text has a color, because the stock `Blizzard_PerksProgramElements.lua:920`
/// reads `leftColor` without a check.
pub(super) fn publish_legacy_color(
    state: &mut LuaState,
    line: Val,
    field: &'static str,
    rgb: Option<(f64, f64, f64)>,
) {
    let has_default = ACTIVE == ClientProfile::WowForever;
    let Some((r, g, b)) = rgb.or_else(|| has_default.then(|| normal_color(state))) else {
        return;
    };
    let color = color_table(state, r, g, b, 1.0);
    table_set(state, line, field, color);
}

pub(super) fn normal_color(state: &mut LuaState) -> (f64, f64, f64) {
    client_color_or_fallback(state, b"NORMAL_FONT_COLOR", (1.0, 0.82, 0.0))
}

pub(super) fn uses_modern_tooltip_data() -> bool {
    crate::c_api::tooltip_data::enabled()
}

/// D56 builder initialization assigns the next `dataInstanceID` when a producer opts in.
pub(super) fn stamp_data_instance(state: &mut LuaState, tooltip: Val) {
    if !uses_modern_tooltip_data() {
        return;
    }
    crate::c_api::tooltip_data::stamp_instance(state, tooltip);
}

fn remap_line_type(
    state: &mut LuaState,
    line_type: f64,
    color: Option<(f64, f64, f64)>,
    alpha: f64,
) -> f64 {
    if !uses_modern_tooltip_data() && ACTIVE != ClientProfile::WowForever {
        return line_type;
    }
    let rgba = color.map(|(r, g, b)| (r, g, b, alpha));
    crate::c_api::tooltip_data::classify_line_type(state, line_type, rgba)
}

fn color_segment_table(state: &mut LuaState, segments: Vec<TooltipColorSegment>) -> Val {
    let saved_top = state.top;
    let table = create_table(state);
    state.push(table);
    for (index, segment) in segments.into_iter().enumerate() {
        let entry = create_table(state);
        set_table_array(state, table, index as i64 + 1, entry);
        let text = create_string(state, &segment.text);
        table_set(state, entry, "text", text);
        let (r, g, b) = segment.color;
        let color = color_table(state, r, g, b, 1.0);
        table_set(state, entry, "color", color);
    }
    state.top = saved_top;
    table
}

/// Data without a type and an ID: a trait without a spell, and a PvP talent whose spell content stops before its
/// identity. The final shape of the second one is EMULATED and is not a native parity claim.
pub(crate) fn empty_untyped_tooltip(state: &mut LuaState) -> Val {
    let tooltip = create_table(state);
    let lines = create_table(state);
    table_set(state, tooltip, "lines", lines);
    stamp_data_instance(state, tooltip);
    tooltip
}

pub(super) fn empty_tooltip(state: &mut LuaState, tooltip_type: f64) -> Val {
    let tooltip = create_table(state);
    let lines = create_table(state);
    table_set(state, tooltip, "lines", lines);
    if uses_modern_tooltip_data() {
        crate::c_api::tooltip_data::assign_identity(state, tooltip, tooltip_type, 0, Val::Nil);
    } else {
        table_set(state, tooltip, "type", Val::Num(tooltip_type));
    }
    tooltip
}

/// VERIFIED (R88o.2 q1): serialize an unresolved conversion result without an item identity.
pub(crate) fn build_unresolved_conversion_item_tooltip(state: &mut LuaState) -> Val {
    let saved_top = state.top;
    let tooltip = create_table(state);
    state.push(tooltip);
    let lines = create_table(state);
    table_set(state, tooltip, "lines", lines);
    stamp_data_instance(state, tooltip);

    if let Some(text) = super::global_text(state, "RETRIEVING_ITEM_INFO") {
        let line = create_table(state);
        set_table_array(state, lines, 1, line);
        table_set(state, line, "type", Val::Num(41.0));
        let text = create_string(state, &text);
        table_set(state, line, "leftText", text);

        let rgb = client_color(state, b"ERROR_COLOR").unwrap_or((1.0, 0.0, 1.0));
        let color = color_table(state, rgb.0, rgb.1, rgb.2, 1.0);
        for (key, value) in [("r", rgb.0), ("g", rgb.1), ("b", rgb.2)] {
            table_set(state, color, key, Val::Num(value));
        }
        table_set(state, color, "a", Val::Nil);
        table_set(state, line, "leftColor", color);
    }

    state.top = saved_top;
    tooltip
}

const TOOLTIP_TYPE_ITEM_INTERACTION_CLEANSING: f64 = 20.0;

/// Serialize only host-supplied rows for the native cleansing-preview identity.
pub(crate) fn build_item_interaction_cleansing_tooltip(
    state: &mut LuaState,
    rows: &[crate::c_api::ItemInteractionTooltipLine],
) -> Val {
    let saved_top = state.top;
    let tooltip = empty_tooltip(state, TOOLTIP_TYPE_ITEM_INTERACTION_CLEANSING);
    state.push(tooltip);
    stamp_data_instance(state, tooltip);
    let lines = table_get(state, tooltip, "lines");
    for (index, row) in rows.iter().enumerate() {
        push_supplied_item_interaction_line(state, lines, index as i64 + 1, row);
    }
    state.top = saved_top;
    tooltip
}

fn push_supplied_item_interaction_line(
    state: &mut LuaState,
    lines: Val,
    index: i64,
    row: &crate::c_api::ItemInteractionTooltipLine,
) {
    let saved_top = state.top;
    state.push(lines);
    let line = create_table(state);
    set_table_array(state, lines, index, line);
    let line_type = remap_line_type(
        state,
        row.line_type,
        row.left_color,
        row.left_color_alpha.unwrap_or(1.0),
    );
    table_set(state, line, "type", Val::Num(line_type));
    let color = row.left_color.map_or(Val::Nil, |(r, g, b)| {
        let color = color_table(state, r, g, b, 1.0);
        crate::c_api::tooltip_data::publish_rgb(state, color, (r, g, b));
        color
    });
    crate::c_api::tooltip_data::publish_side(state, line, false, Some(&row.left_text), color);
    if row.wrap {
        table_set(state, line, "wrapText", Val::Bool(true));
    }
    state.top = saved_top;
}

const TOOLTIP_TYPE_QUEST_PARTY_PROGRESS: f64 = 24.0;
const LINE_TYPE_QUEST_TITLE: f64 = 17.0;
const LINE_TYPE_PARTICIPANT_HEADING: f64 = 18.0;
const LINE_TYPE_QUEST_PROGRESS: f64 = 8.0;

/// WM94: build verified party-progress rows from an explicit host snapshot.
pub(crate) fn build_quest_party_progress_tooltip(
    state: &mut LuaState,
    quest_id: i32,
    omit_title: bool,
    ignore_active_player: bool,
    snapshot: &crate::c_api::quest_party_progress::QuestPartyProgressSnapshot,
) -> LuaResult<Option<Val>> {
    let has_title = !omit_title && snapshot.title.is_some();
    let has_participant_rows = snapshot
        .participants
        .iter()
        .any(|participant| participant_has_included_content(participant, ignore_active_player));
    if !has_title && !has_participant_rows {
        return Ok(None);
    }

    let saved_top = state.top;
    let tooltip = empty_tooltip(state, TOOLTIP_TYPE_QUEST_PARTY_PROGRESS);
    state.push(tooltip);
    table_set(state, tooltip, "id", Val::Num(f64::from(quest_id)));
    stamp_data_instance(state, tooltip);
    let lines = table_get(state, tooltip, "lines");
    append_quest_party_progress_lines(
        state,
        lines,
        quest_id,
        omit_title,
        ignore_active_player,
        snapshot,
    );
    state.top = saved_top;
    Ok(Some(tooltip))
}

fn participant_has_included_content(
    participant: &crate::c_api::quest_party_progress::QuestPartyProgressParticipant,
    ignore_active_player: bool,
) -> bool {
    let is_included = !ignore_active_player || !participant.exclude_when_ignoring_active_player;
    let has_content = participant.heading.is_some() || !participant.rows.is_empty();
    is_included && has_content
}

fn append_quest_party_progress_lines(
    state: &mut LuaState,
    lines: Val,
    quest_id: i32,
    omit_title: bool,
    ignore_active_player: bool,
    snapshot: &crate::c_api::quest_party_progress::QuestPartyProgressSnapshot,
) {
    let mut index = append_quest_party_progress_title(state, lines, quest_id, omit_title, snapshot);
    for participant in &snapshot.participants {
        if participant_has_included_content(participant, ignore_active_player) {
            index = append_quest_party_participant(state, lines, index, participant);
        }
    }
}

fn append_quest_party_progress_title(
    state: &mut LuaState,
    lines: Val,
    quest_id: i32,
    omit_title: bool,
    snapshot: &crate::c_api::quest_party_progress::QuestPartyProgressSnapshot,
) -> i64 {
    if omit_title {
        return 1;
    }
    let Some(title) = &snapshot.title else {
        return 1;
    };
    let line = push_tooltip_line(
        state,
        lines,
        1,
        LINE_TYPE_QUEST_TITLE,
        &title.text,
        Some(title.color),
        false,
    );
    table_set(state, line, "id", Val::Num(f64::from(quest_id)));
    2
}

fn append_quest_party_participant(
    state: &mut LuaState,
    lines: Val,
    index: i64,
    participant: &crate::c_api::quest_party_progress::QuestPartyProgressParticipant,
) -> i64 {
    let index = append_quest_party_heading(state, lines, index, participant);
    append_quest_progress_rows(state, lines, index, participant)
}

fn append_quest_party_heading(
    state: &mut LuaState,
    lines: Val,
    index: i64,
    participant: &crate::c_api::quest_party_progress::QuestPartyProgressParticipant,
) -> i64 {
    let Some(heading) = &participant.heading else {
        return index;
    };
    let line = push_tooltip_line(
        state,
        lines,
        index,
        LINE_TYPE_PARTICIPANT_HEADING,
        &heading.name,
        Some(heading.color),
        false,
    );
    let guid = create_string(state, &heading.guid);
    table_set(state, line, "guid", guid);
    index + 1
}

fn append_quest_progress_rows(
    state: &mut LuaState,
    lines: Val,
    index: i64,
    participant: &crate::c_api::quest_party_progress::QuestPartyProgressParticipant,
) -> i64 {
    let mut index = index;
    for row in &participant.rows {
        append_quest_progress_row(state, lines, index, row);
        index += 1;
    }
    index
}

fn append_quest_progress_row(
    state: &mut LuaState,
    lines: Val,
    index: i64,
    row: &crate::c_api::quest_party_progress::QuestPartyProgressRow,
) {
    let line = push_tooltip_line(
        state,
        lines,
        index,
        LINE_TYPE_QUEST_PROGRESS,
        &row.text,
        Some(row.color),
        false,
    );
    table_set(state, line, "completed", Val::Bool(row.completed));
    if let Some(num_required) = row.num_required {
        table_set(
            state,
            line,
            "numRequired",
            Val::Num(f64::from(num_required)),
        );
    }
    if let Some(num_fulfilled) = row.num_fulfilled {
        table_set(
            state,
            line,
            "numFulfilled",
            Val::Num(f64::from(num_fulfilled)),
        );
    }
    if let Some(progress_bar_percent) = row.progress_bar_percent {
        table_set(
            state,
            line,
            "progressBarPercent",
            Val::Num(progress_bar_percent),
        );
    }
}

/// WM94: totems have two plain lines and identity type 18 with zero native ID.
pub(super) fn tooltip_for_totem_text(
    state: &mut LuaState,
    name: &str,
    remaining: &str,
) -> LuaResult<Val> {
    let highlight = client_color(state, b"HIGHLIGHT_FONT_COLOR")
        .ok_or_else(|| rilua::runtime_error("GetTotem requires HIGHLIGHT_FONT_COLOR"))?;
    let saved_top = state.top;
    let tooltip = empty_tooltip(state, 18.0);
    state.push(tooltip);
    stamp_data_instance(state, tooltip);
    let lines = table_get(state, tooltip, "lines");
    push_tooltip_line(state, lines, 1, 0.0, name, None, false);
    push_tooltip_line(state, lines, 2, 0.0, remaining, Some(highlight), false);
    state.top = saved_top;
    Ok(tooltip)
}

pub(super) fn create_identified_tooltip(state: &mut LuaState, tooltip_type: f64, id: u32) -> Val {
    let tooltip = empty_tooltip(state, tooltip_type);
    table_set(state, tooltip, "id", Val::Num(id as f64));
    tooltip
}

pub(crate) fn item_quality_color(quality: u8) -> (f64, f64, f64) {
    match quality {
        0 => (0.62, 0.62, 0.62),
        1 => (1.0, 1.0, 1.0),
        2 => (0.12, 1.0, 0.0),
        3 => (0.0, 0.44, 0.87),
        4 => (0.64, 0.21, 0.93),
        5 => (1.0, 0.5, 0.0),
        _ => (1.0, 1.0, 1.0),
    }
}

fn push_item_name_line(state: &mut LuaState, lines: Val, item: &items::ItemInfo) {
    push_tooltip_line(
        state,
        lines,
        1,
        LINE_TYPE_ITEM_NAME,
        item.name,
        Some(item_quality_color(item.quality)),
        false,
    );
}

/// VERIFIED (R88p.p1): prepared maximum quantity recalculates `maxPrice` only
/// when it exceeds current quantity; absent and non-increasing inputs keep -1.
fn calculate_retail_sell_price_max(
    state: &LuaState,
    item_id: u32,
    price: u32,
    has_item_instance: bool,
) -> f64 {
    if has_item_instance {
        return -1.0;
    }
    let Some((current, prepared_max)) = borrow_state(state).ok().and_then(|sim| {
        sim.item_tooltip_sell_price_quantities
            .get(&item_id)
            .copied()
    }) else {
        return -1.0;
    };
    if prepared_max <= current {
        return -1.0;
    }
    f64::from(price.wrapping_mul(prepared_max))
}

/// VERIFIED (R88aw.3): the forced-stored flag and inventory/class branch select stored SellPrice.
/// INFERRED (simulator mapping): other calculated prices need an explicit host value.
fn calculate_initial_retail_unit_price(
    state: &LuaState,
    item_id: u32,
    item: &items::ItemInfo,
) -> Option<u32> {
    let forced_stored_price = item
        .flags_1
        .is_some_and(|flags| flags & SELL_PRICE_FORCE_STORED_FLAGS_1 != 0);
    let has_item_classification = item.item_class.is_some() && item.item_subclass.is_some();
    let uses_calculated_price_exception = item.item_class == Some(SELL_PRICE_CALCULATED_ITEM_CLASS)
        && item.item_subclass == Some(SELL_PRICE_CALCULATED_ITEM_SUBCLASS);
    let uses_stored_price_by_type = item.inventory_type == SELL_PRICE_NO_INVENTORY_TYPE
        && has_item_classification
        && !uses_calculated_price_exception;
    if forced_stored_price || uses_stored_price_by_type {
        return Some(item.sell_price);
    }

    borrow_state(state)
        .ok()?
        .item_tooltip_sell_price_unit_prices
        .get(&(item_id, item.item_level))
        .copied()
}

fn retail_sell_price_flags_allow(item: &items::ItemInfo, preview: bool) -> bool {
    let Some(flags_1) = item.flags_1 else {
        return false;
    };
    let Some(flags_3) = item.flags_3 else {
        return false;
    };
    let no_sell_exclusion =
        flags_1 & SELL_PRICE_EXCLUSION_FLAGS_1 == 0 && flags_3 & SELL_PRICE_EXCLUSION_FLAGS_3 == 0;
    let preview_allowed = !preview || flags_3 & SELL_PRICE_PREVIEW_EXCEPTION_FLAGS_3 != 0;
    no_sell_exclusion && preview_allowed
}

fn update_retail_item_status_for_sell_price(
    state: &mut LuaState,
    item: &items::ItemInfo,
    location: (i32, i32),
) -> Option<bool> {
    let mut sim = borrow_state_mut(state).ok()?;
    let status = sim
        .bag_item_tooltip_sell_price_statuses
        .get_mut(&location)?;
    match status {
        crate::c_api::item_tooltip::SellPriceStatusInput::StatusRecord {
            flags,
            recorded_time,
            client_clock,
        } => Some(recorded_sell_price_status_allows(
            *flags,
            *recorded_time,
            *client_clock,
        )),
        crate::c_api::item_tooltip::SellPriceStatusInput::NoStatusRecord {
            instance_marker_flags,
        } => {
            let item_flags = item.flags_0?;
            Some(mark_sell_price_status_instance(
                item_flags,
                instance_marker_flags,
            ))
        }
    }
}

fn recorded_sell_price_status_allows(flags: u32, recorded_time: i64, client_clock: i64) -> bool {
    let remaining = recorded_time + SELL_PRICE_STATUS_DURATION_SECONDS - client_clock;
    flags & SELL_PRICE_ITEM_STATUS_FLAGS == 0 && remaining > 0
}

fn mark_sell_price_status_instance(item_flags: u32, instance_marker_flags: &mut u32) -> bool {
    let should_mark = item_flags & SELL_PRICE_ITEM_STATUS_FLAGS_0 != 0
        && *instance_marker_flags & SELL_PRICE_INSTANCE_STATUS_MARKER == 0;
    if should_mark {
        *instance_marker_flags |= SELL_PRICE_INSTANCE_STATUS_MARKER;
    }
    should_mark
}

/// VERIFIED (R88p.p1/R88aw): mode, status, item flags, preview and nonzero initial price gate type 11.
/// INFERRED (simulator mapping): catalog/stored-price fields and explicit status snapshots supply those inputs.
fn push_retail_sell_price_line(
    state: &mut LuaState,
    lines: Val,
    index: i64,
    item_id: u32,
    item: &items::ItemInfo,
    request: Option<RetailSellPriceRequest>,
) {
    let Some((request, price)) = eligible_retail_sell_price(state, item_id, item, request) else {
        return;
    };
    let max_price = calculate_retail_sell_price_max(
        state,
        item_id,
        price,
        request.item_instance_location.is_some(),
    );
    let line = push_tooltip_line(state, lines, index, LINE_TYPE_SELL_PRICE, "", None, false);
    table_set(state, line, "price", Val::Num(f64::from(price)));
    table_set(state, line, "maxPrice", Val::Num(max_price));
}

fn eligible_retail_sell_price(
    state: &mut LuaState,
    item_id: u32,
    item: &items::ItemInfo,
    request: Option<RetailSellPriceRequest>,
) -> Option<(RetailSellPriceRequest, u32)> {
    if !crate::client_profile::ACTIVE.uses_retail_model() {
        return None;
    }
    let request = request?;
    if !retail_sell_price_gates_allow(state, item, request) {
        return None;
    }
    let price = calculate_initial_retail_unit_price(state, item_id, item)?;
    (price != 0).then_some((request, price))
}

fn retail_sell_price_gates_allow(
    state: &mut LuaState,
    item: &items::ItemInfo,
    request: RetailSellPriceRequest,
) -> bool {
    if request.request_mode != SELL_PRICE_REQUEST_MODE
        || !retail_sell_price_flags_allow(item, request.preview)
    {
        return false;
    }
    let Some(location) = request.item_instance_location else {
        return true;
    };
    update_retail_item_status_for_sell_price(state, item, location) == Some(false)
}

pub(super) fn tooltip_detail_color(state: &mut LuaState) -> (f64, f64, f64) {
    client_color_or_fallback(state, b"HIGHLIGHT_FONT_COLOR", (1.0, 0.82, 0.0))
}

/// The slot on the left and the armor or weapon type on the right, for example "Legs" and "Plate".
/// Without a slot the type is the only text, on the left (clean room answer 544).
fn push_item_equip_slot_line(
    state: &mut LuaState,
    tooltip: Val,
    item_id: u32,
    item: &items::ItemInfo,
    next_index: &mut i64,
) {
    let kind = items::detailed_item_kind(item);
    let slot = equip_slot_text(state, kind.class, kind.inventory_type);
    let right = shown_item_type(item_id, kind);
    let color = Some(tooltip_detail_color(state));
    let (left, left_color, right) = if slot.is_empty() {
        let Some(only) = right else { return };
        if ACTIVE.uses_retail_model() && (kind.class, kind.subclass) == MOUNT_KIND {
            push_mount_line(state, tooltip, item_id, only);
            *next_index += 1;
            return;
        }
        (only, color, None)
    } else {
        let left_color = Some(equip_slot_color(state, item_id, kind.inventory_type));
        (slot.as_str(), left_color, right)
    };
    super::append_line_with_right(
        state,
        tooltip,
        LINE_TYPE_EQUIP_SLOT,
        left,
        left_color,
        right,
        color,
    );
    *next_index += 1;
}

/// Retail: "Flying Mount" in the place of the slot line (clean room answer 553, B). INFERRED: PTR has it too.
fn push_mount_line(state: &mut LuaState, tooltip: Val, item_id: u32, item_type: &str) {
    const LINE_TYPE_NONE: f64 = 0.0;
    let is_in = |mounts: &[u32]| mounts.binary_search(&item_id).is_ok();
    let category = if is_in(FLYING_MOUNTS) {
        "MOUNT_JOURNAL_FILTER_FLYING"
    } else if is_in(AQUATIC_MOUNTS) {
        "MOUNT_JOURNAL_FILTER_AQUATIC"
    } else {
        "MOUNT_JOURNAL_FILTER_GROUND"
    };
    let category = global_string_or_fallback(state, category.as_bytes(), "");
    let text = global_string_or_fallback(state, b"MOUNT_ABILITY_TYPE_FORMAT", "%s %s")
        .replacen("%s", &category, 1)
        .replacen("%s", item_type, 1);
    let color = client_color(state, b"TOY_LINK_COLOR");
    super::append_line_with_right(state, tooltip, LINE_TYPE_NONE, &text, color, None, None);
}

/// A bag has its own row. INFERRED: ammunition shows the name of its item class, "Projectile".
fn equip_slot_text(state: &mut LuaState, class: u8, inventory_type: u8) -> String {
    if class == ITEM_CLASS_PROJECTILE {
        return item_class_name(i32::from(class)).to_owned();
    }
    if matches!(inventory_type, 0 | 18 | 27) {
        return String::new();
    }
    let token = equip_location_token(inventory_type);
    global_string_or_fallback(state, token.as_bytes(), "")
}

/// The slot of an off-hand weapon is red for a character without Dual Wield. A flag of the item skips this
/// check (clean room answer 553, A).
fn equip_slot_color(state: &mut LuaState, item_id: u32, inventory_type: u8) -> (f64, f64, f64) {
    const OFF_HAND_WEAPON: u8 = 22;
    let refused = inventory_type == OFF_HAND_WEAPON
        && FREE_OFF_HAND_WEAPONS.binary_search(&item_id).is_err()
        && borrow_state(state).is_ok_and(|sim| dual_wield(&sim) == Some(false));
    if refused {
        client_color_or_fallback(state, b"RED_FONT_COLOR", (1.0, 0.1, 0.1))
    } else {
        tooltip_detail_color(state)
    }
}

/// The display name of an item subclass that `ItemSubClass.DisplayFlags` 0x1 does not hide. A cloak and two items have no name.
fn shown_item_type(item_id: u32, kind: items::ItemKind) -> Option<&'static str> {
    const CLOAK: u8 = 16;
    if kind.inventory_type == CLOAK || matches!(item_id, 122_270 | 122_284) {
        return None;
    }
    let mut shown = shown_subclasses(ACTIVE, kind.class).iter();
    shown.find_map(|&(subclass, name)| (subclass == kind.subclass).then_some(name))
}

pub(super) fn global_string_or_fallback(
    state: &mut LuaState,
    key: &[u8],
    fallback: &str,
) -> String {
    let interned_key = state.gc.intern_string(key);
    state
        .gc
        .tables
        .get(state.global)
        .map(|globals| globals.get_str(interned_key, &state.gc.string_arena))
        .and_then(|value| val_to_string(state, value))
        .unwrap_or_else(|| fallback.to_string())
}

pub(super) fn client_color(state: &mut LuaState, key: &[u8]) -> Option<(f64, f64, f64)> {
    let name = std::str::from_utf8(key).ok()?;
    crate::lua_api::global_colors::client_color_rgb(state, name)
}

/// The green of an active or good row. Wrath has no constant for it.
pub(super) fn friendly_green(state: &mut LuaState) -> (f64, f64, f64) {
    client_color_or_fallback(state, b"FRIENDLY_STATUS_COLOR", (0.0, 1.0, 0.0))
}

pub(super) fn client_color_or_fallback(
    state: &mut LuaState,
    key: &[u8],
    fallback: (f64, f64, f64),
) -> (f64, f64, f64) {
    client_color(state, key).unwrap_or(fallback)
}

fn push_item_stat_lines(
    state: &mut LuaState,
    lines: Val,
    stats: &[crate::c_api::item_tooltip::ItemTooltipStat],
    next_index: &mut i64,
) {
    let stat_color = client_color_or_fallback(state, b"GREEN_FONT_COLOR", (0.12, 1.0, 0.0));
    // R80 Q2: ordinary item-mod amounts are not proved by the admitted calculator.
    // Keep the existing position, but publish only final amounts supplied by the host.
    for stat in stats {
        let line_text = item_stat_text(state, stat);
        push_tooltip_line(
            state,
            lines,
            *next_index,
            LINE_TYPE_SPELL_NAME,
            &line_text,
            Some(stat_color),
            false,
        );
        *next_index += 1;
    }
}

/// "+1,234 Stamina". A standalone Lua state has no setting for the groups of digits.
fn item_stat_text(state: &LuaState, stat: &crate::c_api::item_tooltip::ItemTooltipStat) -> String {
    let amount = borrow_state(state).map_or_else(
        |_| format!("{:+}", stat.amount),
        |sim| stat_amount_text(&sim, stat.amount),
    );
    format!("{amount} {}", stat.label)
}

/// The values that a host supplied for the item. A standalone Lua state has none.
fn supplied_item_input(
    state: &LuaState,
    item_id: u32,
    item: &items::ItemInfo,
) -> Option<crate::c_api::item_tooltip::ItemTooltipInput> {
    let sim = borrow_state(state).ok()?;
    sim.item_tooltip_inputs
        .get(&(item_id, item.item_level))
        .cloned()
}

fn publish_item_metadata(
    state: &mut LuaState,
    tooltip: Val,
    input: &crate::c_api::item_tooltip::ItemTooltipInput,
) {
    for (key, value) in [("guid", &input.guid), ("hyperlink", &input.hyperlink)] {
        if let Some(value) = value {
            let value = create_string(state, value);
            table_set(state, tooltip, key, value);
        }
    }
    if let Some(level) = input.override_item_level.filter(|level| *level != 0) {
        table_set(
            state,
            tooltip,
            "overrideItemLevel",
            Val::Num(f64::from(level)),
        );
    }
    for (key, value) in [
        ("isCorruptedItem", input.is_corrupted_item),
        ("isAzeriteEmpoweredItem", input.is_azerite_empowered_item),
        ("isAzeriteItem", input.is_azerite_item),
    ] {
        if let Some(value) = value {
            table_set(state, tooltip, key, Val::Bool(value));
        }
    }
}

/// `C_TooltipInfo` names the item of data of the type Item by `guid` or by `hyperlink`, never by
/// both. VERIFIED on Retail, PTR and Forever (clean room answer 392, a). `item_link` is a new
/// link, not the text of the caller. An owned item gets its GUID later: see `name_by_guid`.
fn name_by_link(state: &mut LuaState, tooltip: Val, item_id: u32, item_link: Option<&str>) {
    let has_supplied_name = ["guid", "hyperlink"]
        .into_iter()
        .any(|key| !table_get(state, tooltip, key).is_nil());
    if has_supplied_name || !ACTIVE.shares_retail_12_api() {
        return;
    }
    let link = item_link.map(str::to_owned).or_else(|| {
        let sim = borrow_state(state).ok()?;
        item_link_for_id(&sim, item_id)
    });
    if let Some(link) = link {
        set_tooltip_text(state, tooltip, "hyperlink", &link);
    }
}

/// The tooltip shows the item that the player owns under `guid`.
pub(crate) fn name_by_guid(state: &mut LuaState, tooltip: Val, guid: &str) {
    table_set(state, tooltip, "hyperlink", Val::Nil);
    set_tooltip_text(state, tooltip, "guid", guid);
}

fn set_tooltip_text(state: &mut LuaState, tooltip: Val, key: &str, text: &str) {
    let saved_top = state.top;
    state.push(tooltip);
    let text = create_string(state, text);
    table_set(state, tooltip, key, text);
    state.top = saved_top;
}

pub(super) fn item_row(state: &LuaState, item_id: u32) -> Option<&'static items::ItemInfo> {
    borrow_state(state).ok()?.item_info(item_id)
}

pub(super) fn tooltip_for_item_id(state: &mut LuaState, item_id: u32) -> Val {
    let Some(item) = item_row(state, item_id) else {
        return empty_tooltip(state, TOOLTIP_TYPE_ITEM);
    };
    tooltip_for_item_info(state, item_id, item)
}

pub(super) fn tooltip_for_item_id_with_request(
    state: &mut LuaState,
    item_id: u32,
    request: RetailSellPriceRequest,
) -> Val {
    let Some(item) = item_row(state, item_id) else {
        return empty_tooltip(state, TOOLTIP_TYPE_ITEM);
    };
    tooltip_for_item_info_with_request(state, item_id, item, request)
}

/// What an owned item shows beyond the data of its type.
pub(crate) struct OwnedPresentation {
    /// Rows that the host supplied; they win over the sockets of the item.
    supplied_sockets: Vec<ItemSocketProjectionRow>,
    gems: [u32; 3],
    /// Permanent enchantment, 0 without one.
    enchantment: u32,
    temporary_enchant: Option<WeaponEnchant>,
    pub level: Option<u32>,
    pub charges_left: u32,
    pub cooldown_left_ms: Option<u64>,
    pub is_bound: bool,
    /// Supplied current and maximum durability.
    pub durability: Option<(u32, u32)>,
}

impl OwnedPresentation {
    pub(crate) fn of_bag_item(sim: &SimState, item: &BagItem) -> Self {
        let worn = equipped_from_bag_item(item);
        Self {
            durability: item.durability,
            ..Self::of_item(sim, item.item_id, item.owned_identity, Some(&worn))
        }
    }

    pub(crate) fn at(sim: &SimState, item_id: u32, place: ItemSlot) -> Self {
        let (worn, durability) = match place {
            ItemSlot::Bag(bag, slot) => {
                let item = sim.bag_items.get(&(bag, slot));
                let worn = item.map(equipped_from_bag_item);
                (worn, item.and_then(|item| item.durability))
            }
            ItemSlot::Equipment(slot) => {
                let worn = sim.player.equipped_items.get(&slot).cloned();
                (worn, sim.equipped_item_durability.get(&slot).copied())
            }
        };
        let identity = identity_at(sim, place);
        Self {
            is_bound: is_bound_at(sim, place),
            durability,
            temporary_enchant: match place {
                ItemSlot::Bag(..) => None,
                ItemSlot::Equipment(slot) => temporary_enchant(sim, slot).cloned(),
            },
            ..Self::of_item(sim, item_id, identity, worn.as_ref())
        }
    }

    fn of_item(
        sim: &SimState,
        item_id: u32,
        identity: Option<u64>,
        worn: Option<&EquippedItem>,
    ) -> Self {
        Self {
            supplied_sockets: sim.inventory().owned_socket_rows(identity).to_vec(),
            gems: worn.map(EquippedItem::gem_ids).unwrap_or_default(),
            enchantment: worn.map_or(0, EquippedItem::enchant_id),
            temporary_enchant: None,
            level: crate::c_api::item_upgrade_preview::owned_level_by_identity(sim, identity),
            charges_left: charges_left(sim, item_id, identity),
            cooldown_left_ms: item_cooldown_left_ms(sim, item_id),
            is_bound: is_bound(sim, item_id, identity, false),
            durability: None,
        }
    }

    fn sockets_of(&self, item: &items::ItemInfo) -> Vec<ItemSocketProjectionRow> {
        if self.supplied_sockets.is_empty() {
            socket_rows(item, self.gems)
        } else {
            self.supplied_sockets.clone()
        }
    }
}

pub(super) fn tooltip_for_owned_item_id(
    state: &mut LuaState,
    item_id: u32,
    request: Option<RetailSellPriceRequest>,
    owned: &OwnedPresentation,
) -> Val {
    let Some(item) = item_row(state, item_id) else {
        return empty_tooltip(state, TOOLTIP_TYPE_ITEM);
    };
    let item = with_owned_item_level(item, owned.level);
    build_item_tooltip(state, item_id, &item, request, ItemSource::Owned(owned))
}

pub(super) fn tooltip_for_socket_description(
    state: &mut LuaState,
    item_id: u32,
    level: Option<u32>,
) -> Val {
    let Some(item) = item_row(state, item_id) else {
        return empty_tooltip(state, TOOLTIP_TYPE_ITEM);
    };
    let item = with_owned_item_level(item, level);
    tooltip_for_item_info(state, item_id, &item)
}

fn with_owned_item_level(item: &items::ItemInfo, level: Option<u32>) -> items::ItemInfo {
    let mut item = item.clone();
    if let Some(level) = level.and_then(|level| u16::try_from(level).ok()) {
        item.item_level = level;
    }
    item
}

pub(super) fn tooltip_for_item_info(
    state: &mut LuaState,
    item_id: u32,
    item: &items::ItemInfo,
) -> Val {
    build_item_tooltip(state, item_id, item, None, ItemSource::Catalog)
}

/// The item keeps the level of `item`.
pub(super) fn tooltip_for_owned_item_info(
    state: &mut LuaState,
    item_id: u32,
    item: &items::ItemInfo,
    owned: &OwnedPresentation,
) -> Val {
    build_item_tooltip(state, item_id, item, None, ItemSource::Owned(owned))
}

pub(super) fn tooltip_for_item_info_with_request(
    state: &mut LuaState,
    item_id: u32,
    item: &items::ItemInfo,
    request: RetailSellPriceRequest,
) -> Val {
    build_item_tooltip(state, item_id, item, Some(request), ItemSource::Catalog)
}

/// The tooltip of an item link, with the gems of the link.
pub(super) fn tooltip_for_linked_item(
    state: &mut LuaState,
    item_id: u32,
    item: &items::ItemInfo,
    request: Option<RetailSellPriceRequest>,
    link: &ParsedItemLink,
) -> Val {
    build_item_tooltip(state, item_id, item, request, ItemSource::Link(link))
}

/// Where the shown item comes from.
#[derive(Clone, Copy)]
enum ItemSource<'a> {
    Catalog,
    Owned(&'a OwnedPresentation),
    Link(&'a ParsedItemLink),
}

impl<'a> ItemSource<'a> {
    fn owned(self) -> Option<&'a OwnedPresentation> {
        match self {
            ItemSource::Owned(owned) => Some(owned),
            ItemSource::Catalog | ItemSource::Link(_) => None,
        }
    }

    fn enchantment(self) -> u32 {
        match self {
            ItemSource::Catalog => 0,
            ItemSource::Owned(owned) => owned.enchantment,
            ItemSource::Link(link) => link.enchant_id,
        }
    }

    fn sockets(self, item: &items::ItemInfo) -> Vec<ItemSocketProjectionRow> {
        match self {
            ItemSource::Catalog => socket_rows(item, [0; 3]),
            ItemSource::Owned(owned) => owned.sockets_of(item),
            ItemSource::Link(link) => socket_rows(item, link.gem_ids()),
        }
    }
}

fn build_item_tooltip(
    state: &mut LuaState,
    item_id: u32,
    item: &items::ItemInfo,
    request: Option<RetailSellPriceRequest>,
    source: ItemSource<'_>,
) -> Val {
    // The new link that the client builds.
    let link = match source {
        ItemSource::Link(link) => Some(item_link_for_parsed(item, link)),
        ItemSource::Catalog | ItemSource::Owned(_) => None,
    };
    let tooltip = create_identified_tooltip(state, TOOLTIP_TYPE_ITEM, item_id);
    stamp_data_instance(state, tooltip);
    populate_item_tooltip_lines(state, tooltip, item_id, item, source, request);
    name_by_link(state, tooltip, item_id, link.as_deref());
    tooltip
}

/// WM97 DQ4: relic lines run inside the item producer, after the shared item
/// lines. The native line order is UNKNOWN; only the texts are asserted.
pub(super) fn tooltip_for_socketed_relic(
    state: &mut LuaState,
    item_id: u32,
    item: &items::ItemInfo,
    relic: &crate::c_api::item_descriptor::RelicMetadata,
) -> LuaResult<Val> {
    let tooltip = tooltip_for_item_info(state, item_id, item);
    append_socketed_relic_lines(state, tooltip, relic)?;
    Ok(tooltip)
}

fn append_socketed_relic_lines(
    state: &mut LuaState,
    tooltip: Val,
    relic: &crate::c_api::item_descriptor::RelicMetadata,
) -> LuaResult<()> {
    let type_text = relic_type_line(state, relic.slot_type)?;
    let increase_text = if relic.item_levels > 0 {
        Some(format_global_string(
            state,
            b"RELIC_TOOLTIP_ILVL_INCREASE",
            "+%d Item Levels",
            &[Val::Num(f64::from(relic.item_levels))],
        )?)
    } else {
        None
    };
    let saved_top = state.top;
    state.push(tooltip);
    let lines = table_get(state, tooltip, "lines");
    let mut index = super::spell::tooltip_line_count(state, lines) + 1;
    let artifact_color = client_color_or_fallback(state, b"ITEM_ARTIFACT_COLOR", (0.9, 0.8, 0.5));
    push_tooltip_line(
        state,
        lines,
        index,
        LINE_TYPE_SPELL_NAME,
        &type_text,
        Some(artifact_color),
        false,
    );
    index += 1;
    if let Some(text) = increase_text {
        push_tooltip_line(
            state,
            lines,
            index,
            LINE_TYPE_SPELL_NAME,
            &text,
            None,
            false,
        );
    }
    state.top = saved_top;
    Ok(())
}

fn relic_type_line(
    state: &mut LuaState,
    slot_type: Option<crate::c_api::item_descriptor::RelicSlotType>,
) -> LuaResult<String> {
    let label = match slot_type {
        Some(slot_type) => {
            let key = format!("RELIC_SLOT_TYPE_{}", slot_type.token);
            global_string_or_fallback(state, key.as_bytes(), slot_type.label)
        }
        None => global_string_or_fallback(state, b"UNKNOWN", "Unknown"),
    };
    let label_val = create_string(state, &label);
    format_global_string(
        state,
        b"RELIC_TOOLTIP_TYPE",
        "%s Artifact Relic",
        &[label_val],
    )
}

/// Apply a global format string through `string.format`, preserving positional
/// specifiers. Failures propagate; a missing localised shape is not masked.
fn format_global_string(
    state: &mut LuaState,
    key: &[u8],
    fallback: &str,
    args: &[Val],
) -> LuaResult<String> {
    let format = global_string_or_fallback(state, key, fallback);
    format_text(state, &format, args)
}

/// `string.format` of `format`, which can have positional specifiers.
pub(crate) fn format_text(state: &mut LuaState, format: &str, args: &[Val]) -> LuaResult<String> {
    let format_val = create_string(state, format);
    let globals = Val::Table(state.global);
    let string_table = table_get(state, globals, "string");
    let format_fn = table_get(state, string_table, "format");
    let mut call_args = Vec::with_capacity(args.len() + 1);
    call_args.push(format_val);
    call_args.extend_from_slice(args);
    let formatted = call_function_state(state, format_fn, &call_args)?;
    val_to_string(state, formatted)
        .ok_or_else(|| rilua::runtime_error("string.format did not return a string"))
}

fn populate_item_tooltip_lines(
    state: &mut LuaState,
    tooltip: Val,
    item_id: u32,
    item: &items::ItemInfo,
    source: ItemSource<'_>,
    sell_price_request: Option<RetailSellPriceRequest>,
) {
    let owned = source.owned();
    let saved_top = state.top;
    state.push(tooltip);
    let lines = table_get(state, tooltip, "lines");
    push_item_name_line(state, lines, item);
    let leading = append_item_level_line(state, tooltip, item)
        .and_then(|()| append_possession_lines(state, tooltip, item_id, item, owned));
    report_line_error(state, leading);

    let mut next_index = super::spell::tooltip_line_count(state, lines) + 1;
    push_item_equip_slot_line(state, tooltip, item_id, item, &mut next_index);
    let values = item_value_lines(state, item_id, item);
    push_value_lines(state, tooltip, values, &mut next_index);
    push_stats_and_resistances(state, tooltip, item_id, item, &mut next_index);
    append_enchantments(state, tooltip, source);
    append_socket_lines(state, tooltip, item_id, &source.sockets(item));
    append_effects_and_requirements(state, tooltip, item_id, item, owned);
    append_closing_lines(state, tooltip, item_id, item);
    next_index = super::spell::tooltip_line_count(state, lines) + 1;
    push_retail_sell_price_line(state, lines, next_index, item_id, item, sell_price_request);
    state.top = saved_top;
}

/// The permanent and the temporary enchantment.
fn append_enchantments(state: &mut LuaState, tooltip: Val, source: ItemSource<'_>) {
    let permanent = append_enchantment_lines(state, tooltip, source.enchantment());
    report_line_error(state, permanent);
    let owned = source.owned();
    if let Some(enchant) = owned.and_then(|owned| owned.temporary_enchant.as_ref()) {
        let temporary = append_temporary_enchant_line(state, tooltip, enchant);
        report_line_error(state, temporary);
    }
}

/// The description, and how the item opens.
fn append_closing_lines(state: &mut LuaState, tooltip: Val, item_id: u32, item: &items::ItemInfo) {
    append_description_line(state, tooltip, item_id, item);
    let open_hint = append_open_hint(state, tooltip, item_id);
    report_line_error(state, open_hint);
}

/// An error in one group of rows does not take the other rows away.
fn report_line_error(state: &mut LuaState, result: LuaResult<()>) {
    if let Err(error) = result {
        collect_lua_error(state, &format!("item tooltip: {error}"));
    }
}

fn push_stats_and_resistances(
    state: &mut LuaState,
    tooltip: Val,
    item_id: u32,
    item: &items::ItemInfo,
    next_index: &mut i64,
) {
    if let Some(input) = supplied_item_input(state, item_id, item) {
        publish_item_metadata(state, tooltip, &input);
        let lines = table_get(state, tooltip, "lines");
        push_item_stat_lines(state, lines, &input.stats, next_index);
    }
    push_value_lines(state, tooltip, resistance_lines(item_id), next_index);
}

/// Damage, speed, armor and block. A standalone Lua state has none.
fn item_value_lines(state: &LuaState, item_id: u32, item: &items::ItemInfo) -> Vec<ValueLine> {
    borrow_state(state).map_or_else(
        |_| Vec::new(),
        |sim| damage_and_armor_lines(&sim, &item_values(item_id, item, item.item_level)),
    )
}

fn push_value_lines(
    state: &mut LuaState,
    tooltip: Val,
    lines: Vec<ValueLine>,
    next_index: &mut i64,
) {
    const LINE_TYPE_NONE: f64 = 0.0;
    let detail = tooltip_detail_color(state);
    let raised = friendly_green(state);
    for line in lines {
        let ValueLine {
            left,
            right,
            is_raised,
        } = line;
        let color = Some(if is_raised { raised } else { detail });
        let right = right.as_deref();
        super::append_line_with_right(state, tooltip, LINE_TYPE_NONE, &left, color, right, color);
        *next_index += 1;
    }
}

/// VERIFIED (clean room answers 310, C and 378, b): Retail, PTR and Forever have the effects before
/// the requirements, Mists has them after. INFERRED: Wrath, Era and Anniversary do as Mists.
fn append_effects_and_requirements(
    state: &mut LuaState,
    tooltip: Val,
    item_id: u32,
    item: &items::ItemInfo,
    owned: Option<&OwnedPresentation>,
) {
    let lines = table_get(state, tooltip, "lines");
    let effects_first = crate::client_profile::ACTIVE.shares_retail_12_api();
    if !effects_first {
        let requirements = append_requirement_lines(state, tooltip, item_id, item, owned);
        report_line_error(state, requirements);
    }
    let mut next_index = super::spell::tooltip_line_count(state, lines) + 1;
    let charges_left = owned.map(|owned| owned.charges_left);
    let added_spells =
        push_item_effect_lines(state, lines, item_id, item, charges_left, &mut next_index);
    let set = append_item_set_lines(state, tooltip, item_id);
    report_line_error(state, set);
    if effects_first {
        let requirements = append_requirement_lines(state, tooltip, item_id, item, owned);
        report_line_error(state, requirements);
    }
    next_index = super::spell::tooltip_line_count(state, lines) + 1;
    if let Some(left) = owned.and_then(|owned| owned.cooldown_left_ms) {
        push_remaining_cooldown_line(state, lines, left, &mut next_index);
    }
    push_spell_tooltips_of_effects(state, lines, &added_spells, &mut next_index);
}

pub(super) fn push_plain_line(state: &mut LuaState, lines: Val, index: i64, text: &str) {
    push_tooltip_line(state, lines, index, LINE_TYPE_SPELL_NAME, text, None, false);
}

const PET_STATE_REGISTRY_KEY: &str = "__wow_C_PetInfo_state";

/// Return the registry-backed mutable state table for `C_PetInfo` queries.
pub(super) fn ensure_pet_info_state(state: &mut LuaState) -> Val {
    let pet_state = registry_table_or_create(state, PET_STATE_REGISTRY_KEY);
    for key in ["spellByPetActionID", "petActionsByID", "petTamersByMapID"] {
        if !matches!(table_get(state, pet_state, key), Val::Table(_)) {
            let subtable = create_table(state);
            table_set(state, pet_state, key, subtable);
        }
    }
    pet_state
}

pub(super) fn table_get_int(state: &LuaState, table: Val, index: i32) -> Val {
    let Val::Table(table_ref) = table else {
        return Val::Nil;
    };
    state
        .gc
        .tables
        .get(table_ref)
        .map(|t| t.get_int(index as i64))
        .unwrap_or(Val::Nil)
}

pub(super) fn pet_action_spell_id(state: &mut LuaState, slot: i32) -> Option<u32> {
    let pet_state = ensure_pet_info_state(state);
    // spellByPetActionID[slot] → spell id (direct integer key mapping)
    let spell_map = table_get(state, pet_state, "spellByPetActionID");
    if let Some(spell_id) = table_get_u32(state, table_get_int(state, spell_map, slot)) {
        return Some(spell_id);
    }
    // petActionsByID[slot].spellID fallback
    let action_map = table_get(state, pet_state, "petActionsByID");
    let entry = table_get_int(state, action_map, slot);
    let spell_value = table_get(state, entry, "spellID");
    if let Some(spell_id) = table_get_u32(state, spell_value) {
        return Some(spell_id);
    }
    None
}

fn pet_info_slot_from_stack(state: &LuaState, slot_index: i32) -> Option<i32> {
    match stack_val(state, slot_index) {
        Val::Num(n) => Some(n as i32),
        Val::Str(_) => val_to_string(state, stack_val(state, slot_index))
            .and_then(|text| text.parse::<i32>().ok()),
        _ => None,
    }
}

fn table_get_u32(state: &LuaState, value: Val) -> Option<u32> {
    match value {
        Val::Num(n) if n >= 0.0 => Some(n as u32),
        Val::Str(_) => val_to_string(state, value).and_then(|text| text.parse::<u32>().ok()),
        _ => None,
    }
}

fn clone_pet_tamer_entry(state: &mut LuaState, entry: Val) -> Val {
    let copy = create_table(state);
    for key in ["areaPoiID", "name", "atlasName", "textureIndex"] {
        let value = table_get(state, entry, key);
        if !matches!(value, Val::Nil) {
            table_set(state, copy, key, value);
        }
    }
    let position = table_get(state, entry, "position");
    if matches!(position, Val::Table(_)) {
        let position_copy = create_table(state);
        for key in ["x", "y"] {
            let value = table_get(state, position, key);
            if !matches!(value, Val::Nil) {
                table_set(state, position_copy, key, value);
            }
        }
        table_set(state, copy, "position", position_copy);
    }
    copy
}

fn clone_pet_tamers_for_map(state: &mut LuaState, tamers: Val) -> Val {
    let clone = create_table(state);
    let mut index = 1_i64;
    loop {
        let entry = table_get_int(state, tamers, index as i32);
        if matches!(entry, Val::Nil) {
            break;
        }
        let entry_copy = clone_pet_tamer_entry(state, entry);
        set_table_array(state, clone, index, entry_copy);
        index += 1;
    }
    clone
}

pub(super) fn get_pet_tamers_for_map(state: &mut LuaState) -> LuaResult<u32> {
    let Some(map_id) = pet_info_slot_from_stack(state, 1) else {
        let empty = create_table(state);
        state.push(empty);
        return Ok(1);
    };
    let pet_state = ensure_pet_info_state(state);
    let tamers_by_map = table_get(state, pet_state, "petTamersByMapID");
    let tamers = table_get_int(state, tamers_by_map, map_id);
    let result = match tamers {
        Val::Table(_) => clone_pet_tamers_for_map(state, tamers),
        _ => create_table(state),
    };
    state.push(result);
    Ok(1)
}

pub(super) fn get_spell_for_pet_action(state: &mut LuaState) -> LuaResult<u32> {
    let Some(slot) = pet_info_slot_from_stack(state, 1) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    match pet_action_spell_id(state, slot) {
        Some(spell_id) => state.push(Val::Num(spell_id as f64)),
        None => state.push(Val::Nil),
    }
    Ok(1)
}

pub(super) fn is_pet_action_passive(state: &mut LuaState) -> LuaResult<u32> {
    let action = pet_info_slot_from_stack(state, 1);
    let is_passive = {
        let sim = borrow_state(state)?;
        action.is_some_and(|action| pet_spell_book::is_passive_action(&sim, action as u32))
    };
    state.push(Val::Bool(is_passive));
    Ok(1)
}
