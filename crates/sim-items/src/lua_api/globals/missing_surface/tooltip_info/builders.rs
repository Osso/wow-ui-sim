use super::super::LINE_TYPE_EQUIP_SLOT;
use super::super::LINE_TYPE_ITEM_NAME;
use super::super::LINE_TYPE_SPELL_NAME;
use super::super::set_table_array;
use super::item_collection_lines::append_container_line;
use super::item_detail_lines::append_description_line;
use super::item_detail_lines::append_use_hint;
use super::item_state_lines::append_creator;
use super::item_state_lines::append_profession_gear_line;
use crate::c_api::c_paper_doll_info::temporary_enchant;
use crate::c_api::container_purchase::live_purchase;
use crate::c_api::item_descriptor::ParsedItemLink;
use crate::c_api::item_descriptor::instance_socket_extra;
use crate::c_api::item_location::ItemSlot;
use crate::c_api::item_spell::helpers::item_class_name;
use crate::c_api::item_spell::item_bound::{is_bound, is_bound_at};
use crate::c_api::item_spell::item_cast::item_cooldown_left_ms;
use crate::c_api::item_spell::item_charges::charges_left;
use crate::c_api::item_spell::item_equip::{dual_wield, identity_at};
use crate::c_api::item_spell::item_link_for_id;
use crate::c_api::item_spell::{equip_location_token, equipped_from_bag_item};
use crate::c_api::socket_types::socket_rows;
use crate::c_api::weapon_enchants::WeaponEnchant;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::item_values::{Tone, ValueLine, damage_and_armor_lines, item_values};
use crate::items;
use crate::lua_api::frame::methods::widgets::tooltip::text_markup::{
    TooltipColorSegment, tooltip_line_text_and_color,
};
use crate::lua_api::globals::strings::string_data::game_enums::ITEM_QUALITY_COLORS_DATA;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::create_string;
use crate::lua_api::methods::create_table;
use crate::lua_api::methods::registry_table_or_create;
use crate::lua_api::methods::table_get;
use crate::lua_api::methods::table_set;
use crate::lua_api::methods::val_to_string;
use crate::lua_api::script_helpers::collect_lua_error;
use crate::lua_api::state::{BagItem, EquippedItem, SimState};
use crate::lua_bridge::stack_val;
use crate::shown_item_types::{
    AQUATIC_MOUNTS, FLYING_MOUNTS, FREE_OFF_HAND_WEAPONS, shown_subclasses,
};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
pub(super) use sim_base::lua_api::globals::missing_surface::tooltip_info::builders::client_color;
pub(super) use sim_base::lua_api::globals::missing_surface::tooltip_info::builders::color_table;
pub(crate) use sim_base::lua_api::globals::missing_surface::tooltip_info::builders::format_text;
pub(super) use sim_base::lua_api::globals::missing_surface::tooltip_info::builders::stamp_data_instance;
pub(super) use sim_base::lua_api::globals::missing_surface::tooltip_info::builders::uses_modern_tooltip_data;
use sim_inventory::{AppliedTransmog, ItemSocketProjectionRow};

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
pub struct RetailSellPriceRequest {
    request_mode: u8,
    preview: bool,
    item_instance_location: Option<(i32, i32)>,
}

impl RetailSellPriceRequest {
    pub const fn without_instance(preview: bool) -> Self {
        Self {
            request_mode: SELL_PRICE_REQUEST_MODE,
            preview,
            item_instance_location: None,
        }
    }

    pub const fn bag_item(bag: i32, slot: i32) -> Self {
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

pub fn push_tooltip_line(
    state: &mut LuaState,
    lines: Val,
    index: i64,
    line_type: f64,
    left_text: &str,
    left_color: Option<(f64, f64, f64)>,
    wrap: bool,
) -> Val {
    // Rust-held Vals are not GC roots.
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
pub fn empty_untyped_tooltip(state: &mut LuaState) -> Val {
    let tooltip = create_table(state);
    let lines = create_table(state);
    table_set(state, tooltip, "lines", lines);
    stamp_data_instance(state, tooltip);
    tooltip
}

pub fn empty_tooltip(state: &mut LuaState, tooltip_type: f64) -> Val {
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

pub fn create_identified_tooltip(state: &mut LuaState, tooltip_type: f64, id: u32) -> Val {
    let tooltip = empty_tooltip(state, tooltip_type);
    table_set(state, tooltip, "id", Val::Num(id as f64));
    tooltip
}

pub fn item_quality_color(quality: u8) -> (f64, f64, f64) {
    ITEM_QUALITY_COLORS_DATA
        .iter()
        .find(|row| row.0 == i32::from(quality))
        .map_or((1.0, 1.0, 1.0), |&(_, red, green, blue, _)| {
            (red, green, blue)
        })
}

pub fn push_item_name_line(state: &mut LuaState, lines: Val, item: &items::ItemInfo) {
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
pub fn push_retail_sell_price_line(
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

pub fn tooltip_detail_color(state: &mut LuaState) -> (f64, f64, f64) {
    client_color_or_fallback(state, b"HIGHLIGHT_FONT_COLOR", (1.0, 0.82, 0.0))
}

/// The slot on the left and the armor or weapon type on the right, for example "Legs" and "Plate".
/// Without a slot the type is the only text, on the left (clean room answer 544).
pub fn push_item_equip_slot_line(
    state: &mut LuaState,
    tooltip: Val,
    item_id: u32,
    item: &items::ItemInfo,
    next_index: &mut i64,
) {
    let kind = items::detailed_item_kind(item);
    match append_profession_gear_line(state, tooltip, kind) {
        Ok(false) => {}
        result => {
            report_line_error(state, result.map(|_| ()));
            *next_index += 1;
            return;
        }
    }
    let slot = equip_slot_text(state, kind.class, kind.inventory_type);
    let right = shown_item_type(item_id, kind);
    let color = Some(tooltip_detail_color(state));
    let (left, left_color, right) = if slot.is_empty() {
        match append_container_line(state, tooltip, item_id, kind) {
            Ok(false) => {}
            result => {
                report_line_error(state, result.map(|_| ()));
                *next_index += 1;
                return;
            }
        }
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

/// The green of an active or good row. Wrath has no constant for it.
pub fn friendly_green(state: &mut LuaState) -> (f64, f64, f64) {
    client_color_or_fallback(state, b"FRIENDLY_STATUS_COLOR", (0.0, 1.0, 0.0))
}

pub(super) fn client_color_or_fallback(
    state: &mut LuaState,
    key: &[u8],
    fallback: (f64, f64, f64),
) -> (f64, f64, f64) {
    client_color(state, key).unwrap_or(fallback)
}

/// `C_TooltipInfo` names the item of data of the type Item by `guid` or by `hyperlink`, never by
/// both. VERIFIED on Retail, PTR and Forever (clean room answer 392, a). `item_link` is a new
/// link, not the text of the caller. An owned item gets its GUID later: see `name_by_guid`.
pub fn name_by_link(state: &mut LuaState, tooltip: Val, item_id: u32, item_link: Option<&str>) {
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
pub fn name_by_guid(state: &mut LuaState, tooltip: Val, guid: &str) {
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

pub fn item_row(state: &LuaState, item_id: u32) -> Option<&'static items::ItemInfo> {
    borrow_state(state).ok()?.item_info(item_id)
}

/// What an owned item shows beyond the data of its type.
pub struct OwnedPresentation {
    /// Rows that the host supplied; they win over the sockets of the item.
    supplied_sockets: Vec<ItemSocketProjectionRow>,
    link: Option<ParsedItemLink>,
    pub applied_transmog: Option<AppliedTransmog>,
    /// The seconds in which the player can give the item back.
    pub refund_seconds: Option<i64>,
    pub temporary_enchant: Option<WeaponEnchant>,
    pub level: Option<u32>,
    pub charges_left: u32,
    pub cooldown_left_ms: Option<u64>,
    pub is_bound: bool,
    /// Supplied current and maximum durability.
    pub durability: Option<(u32, u32)>,
}

impl OwnedPresentation {
    pub fn of_bag_item(sim: &SimState, item: &BagItem) -> Self {
        let worn = equipped_from_bag_item(item);
        Self {
            durability: item.durability,
            ..Self::of_item(sim, item.item_id, item.owned_identity, Some(&worn))
        }
    }

    pub fn at(sim: &SimState, item_id: u32, place: ItemSlot) -> Self {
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
            refund_seconds: live_purchase(sim, place).map(|(_, _, seconds)| seconds),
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
            link: worn.and_then(EquippedItem::parsed_link),
            applied_transmog: worn.and_then(|worn| worn.applied_transmog),
            refund_seconds: None,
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
            // INFERRED: the host gives the enchantment that adds a socket in the place of the permanent one.
            let link = self.link.as_ref();
            let enchantment = link.map_or(0, |link| link.enchant_id);
            let added = instance_socket_extra(0, enchantment as i32);
            let gems = link.map(ParsedItemLink::gem_ids).unwrap_or_default();
            socket_rows(item, gems, added)
        } else {
            self.supplied_sockets.clone()
        }
    }
}

pub fn with_owned_item_level(item: &items::ItemInfo, level: Option<u32>) -> items::ItemInfo {
    let mut item = item.clone();
    if let Some(level) = level.and_then(|level| u16::try_from(level).ok()) {
        item.item_level = level;
    }
    item
}

/// Where the shown item comes from.
#[derive(Clone, Copy)]
pub enum ItemSource<'a> {
    Catalog,
    /// An item of the quest window or the quest log.
    Quest,
    Owned(&'a OwnedPresentation),
    Link(&'a ParsedItemLink),
}

impl<'a> ItemSource<'a> {
    pub fn owned(self) -> Option<&'a OwnedPresentation> {
        match self {
            ItemSource::Owned(owned) => Some(owned),
            ItemSource::Catalog | ItemSource::Quest | ItemSource::Link(_) => None,
        }
    }

    pub fn link(self) -> Option<&'a ParsedItemLink> {
        match self {
            ItemSource::Catalog | ItemSource::Quest => None,
            ItemSource::Owned(owned) => owned.link.as_ref(),
            ItemSource::Link(link) => Some(link),
        }
    }

    /// Permanent enchantment, 0 without one.
    pub fn enchantment(self) -> u32 {
        self.link().map_or(0, |link| link.enchant_id)
    }

    pub fn bonus_lists(self) -> &'a [u32] {
        self.link().map_or(&[], ParsedItemLink::bonus_lists)
    }

    pub fn sockets(self, item: &items::ItemInfo) -> Vec<ItemSocketProjectionRow> {
        match self {
            ItemSource::Catalog | ItemSource::Quest => socket_rows(item, [0; 4], 0),
            ItemSource::Owned(owned) => owned.sockets_of(item),
            ItemSource::Link(link) => socket_rows(item, link.gem_ids(), 0),
        }
    }
}

pub fn append_socketed_relic_lines(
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

/// The description, the creator, and what a right click does.
pub fn append_closing_lines(
    state: &mut LuaState,
    tooltip: Val,
    item_id: u32,
    item: &items::ItemInfo,
    source: ItemSource<'_>,
) {
    append_description_line(state, tooltip, item_id, item);
    let rows = append_creator(state, tooltip, source.link())
        .and_then(|()| append_use_hint(state, tooltip, item_id, source.owned().is_some()));
    report_line_error(state, rows);
}

/// An error in one group of rows does not take the other rows away.
pub fn report_line_error(state: &mut LuaState, result: LuaResult<()>) {
    if let Err(error) = result {
        collect_lua_error(state, &format!("item tooltip: {error}"));
    }
}

/// Damage, speed, armor and block. A standalone Lua state has none.
pub fn item_value_lines(state: &LuaState, item_id: u32, item: &items::ItemInfo) -> Vec<ValueLine> {
    borrow_state(state).map_or_else(
        |_| Vec::new(),
        |sim| damage_and_armor_lines(&sim, &item_values(item_id, item, item.item_level)),
    )
}

pub fn push_value_lines(
    state: &mut LuaState,
    tooltip: Val,
    lines: Vec<ValueLine>,
    next_index: &mut i64,
) {
    const LINE_TYPE_NONE: f64 = 0.0;
    let detail = tooltip_detail_color(state);
    let raised = friendly_green(state);
    let grey = client_color_or_fallback(state, b"TRIVIAL_DIFFICULTY_COLOR", (0.5, 0.5, 0.5));
    for line in lines {
        let ValueLine { left, right, tone } = line;
        let color = Some(match tone {
            Tone::White => detail,
            Tone::Green => raised,
            Tone::Grey => grey,
        });
        let right = right.as_deref();
        super::append_line_with_right(state, tooltip, LINE_TYPE_NONE, &left, color, right, color);
        *next_index += 1;
    }
}

pub fn push_plain_line(state: &mut LuaState, lines: Val, index: i64, text: &str) {
    push_tooltip_line(state, lines, index, LINE_TYPE_SPELL_NAME, text, None, false);
}

const PET_STATE_REGISTRY_KEY: &str = "__wow_C_PetInfo_state";

/// Return the registry-backed mutable state table for `C_PetInfo` queries.
pub fn ensure_pet_info_state(state: &mut LuaState) -> Val {
    let pet_state = registry_table_or_create(state, PET_STATE_REGISTRY_KEY);
    for key in ["spellByPetActionID", "petActionsByID", "petTamersByMapID"] {
        if !matches!(table_get(state, pet_state, key), Val::Table(_)) {
            let subtable = create_table(state);
            table_set(state, pet_state, key, subtable);
        }
    }
    pet_state
}

pub fn table_get_int(state: &LuaState, table: Val, index: i32) -> Val {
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

pub fn pet_action_spell_id(state: &mut LuaState, slot: i32) -> Option<u32> {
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

pub fn pet_info_slot_from_stack(state: &LuaState, slot_index: i32) -> Option<i32> {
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

pub fn get_pet_tamers_for_map(state: &mut LuaState) -> LuaResult<u32> {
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

pub fn get_spell_for_pet_action(state: &mut LuaState) -> LuaResult<u32> {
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
