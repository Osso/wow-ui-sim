mod builders;
mod cooldown_text;
mod item_effect_lines;
#[cfg(feature = "client-mists")]
mod mists_currency;
mod probes;
mod recipe_rank;
mod resolved_action;
mod socket_lines;
mod sources;
mod spell;
mod spell_cast_row;
mod spell_cooldown_lines;
mod spell_cost_range;
mod trait_entry;
mod unit;

use super::ensure_namespace;
use crate::lua_api::methods::{
    call_function_state, create_string, table_get, table_set, val_to_string,
};
use crate::lua_bridge::table_set_rust_fn_static;
pub(crate) use builders::OwnedPresentation;
#[cfg(feature = "retail-12-1-5")]
pub(crate) use builders::empty_untyped_tooltip;
pub(crate) use builders::{
    build_item_interaction_cleansing_tooltip, build_quest_party_progress_tooltip,
    build_unresolved_conversion_item_tooltip, format_text, name_by_guid,
};
use builders::{
    ensure_pet_info_state, get_pet_tamers_for_map, get_spell_for_pet_action, is_pet_action_passive,
};
use probes::*;
pub(crate) use recipe_rank::build_recipe_rank_info;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};
pub(crate) use sources::tooltip_for_currency;
pub(crate) use unit::unit_guid;

pub(super) fn register_tooltip_surface(state: &mut LuaState) -> LuaResult<()> {
    register_pet_info_surface(state)?;
    ensure_pet_info_state(state);
    register_c_tooltip_info(state)
}

pub(super) fn register_pet_info_surface(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_PetInfo")?;
    ensure_pet_info_state(state);
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetPetTamersForMap",
        get_pet_tamers_for_map,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetSpellForPetAction",
        get_spell_for_pet_action,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "IsPetActionPassive",
        is_pet_action_passive,
    )?;
    Ok(())
}

fn register_c_tooltip_info(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_TooltipInfo")?;
    #[cfg(feature = "client-ptr")]
    crate::c_api::c_tooltip_info_aura_instance::link_ptr_secure_table(state, table_ref)?;
    register_mainline_tooltip_info(state, table_ref)?;
    register_tooltip_loot_info(state, table_ref)?;
    register_socketed_relic_tooltip_info(state, table_ref)?;
    #[cfg(feature = "retail-12-0-5")]
    register_retail_epoch_tooltip_info(state, table_ref)?;
    #[cfg(feature = "retail-12-1-5")]
    register_retail_merchant_tooltip_info(state, table_ref)?;
    register_item_spell_aura_methods(state, table_ref)?;
    register_spell_aura_unit_methods(state, table_ref)?;
    #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
    register_spell_mount_tooltip_info(state, table_ref)?;
    #[cfg(feature = "retail-12-1-5")]
    register_retail_pvp_talent_tooltip_info(state, table_ref)?;
    #[cfg(feature = "client-wowforever")]
    register_forever_tooltip_info(state, table_ref)?;
    Ok(())
}

fn register_mainline_tooltip_info(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        register_mainline_item_tooltip_info(state, table_ref)?;
        // WM94 §5: Retail, PTR and Forever pinned docs declare GetAzeritePower
        // (TooltipInfoDocumentation.lua:102) and GetConduit (:204).
        crate::c_api::c_tooltip_info_azerite_power::register(state, table_ref)?;
        crate::c_api::c_tooltip_info_conduit::register(state, table_ref)?;
        // WM108 §A/§B: Retail, PTR and Forever pinned docs declare
        // GetArtifactPowerByID (TooltipInfoDocumentation.lua:53) and
        // GetEnhancedConduit (:254).
        crate::c_api::c_tooltip_info_artifact_power::register(state, table_ref)?;
        crate::c_api::c_tooltip_info_enhanced_conduit::register(state, table_ref)?;
        crate::c_api::c_tooltip_info_round7::register(state, table_ref)?;
        // WM107: the pinned docs declare GetPvpBrawl
        // (TooltipInfoDocumentation.lua:710) on Retail, PTR and Forever; the
        // supplied brawl state is compiled for the same profiles.
        #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
        crate::c_api::c_tooltip_info_pvp_brawl::register(state, table_ref)?;
    }
    Ok(())
}

fn register_mainline_item_tooltip_info(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    crate::c_api::c_tooltip_info_bag_child::register(state, table_ref)?;
    crate::c_api::c_tooltip_info_totem::register(state, table_ref)?;
    crate::c_api::c_tooltip_info_artifact_item::register(state, table_ref)?;
    crate::c_api::c_tooltip_info_equipment_set::register(state, table_ref)?;
    crate::c_api::c_tooltip_info_inventory_by_id::register(state, table_ref)?;
    crate::c_api::c_tooltip_info_item_key::register(state, table_ref)?;
    Ok(())
}

fn register_tooltip_loot_info(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    // Retail, PTR and Forever pinned docs all declare the loot getters,
    // including GetLootRollItem (Forever TooltipInfoDocumentation.lua:554-584).
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        crate::c_api::c_tooltip_info_loot::register(state, table_ref)?;
        crate::c_api::c_tooltip_info_weekly::register(state, table_ref)?;
    }
    Ok(())
}

fn register_socketed_relic_tooltip_info(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    // Retail, PTR and Forever pinned docs declare GetSocketedRelic
    // (TooltipInfoDocumentation.lua:1012). Forever keeps the catalog item.
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        crate::c_api::c_tooltip_info_socketed_relic::register(state, table_ref)?;
    }
    Ok(())
}

#[cfg(feature = "retail-12-0-5")]
fn register_retail_epoch_tooltip_info(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail | crate::client_profile::ClientProfile::Ptr
    ) {
        crate::c_api::tooltip_info_retail_epoch_and_forever::c_tooltip_info_appearance::register(
            state, table_ref,
        )?;
    }
    crate::c_api::c_tooltip_info_item_context::register(state, table_ref)?;
    crate::c_api::tooltip_info_retail_epoch_and_forever::c_tooltip_info_outfit::register(
        state, table_ref,
    )?;
    Ok(())
}

#[cfg(feature = "retail-12-1-5")]
fn register_retail_merchant_tooltip_info(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    // Retail and PTR use the Retail 12.1.5 index reader. Forever registration
    // below shares the producer and supplies its verified argument reader.
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail | crate::client_profile::ClientProfile::Ptr
    ) {
        crate::c_api::c_tooltip_info_merchant_cost::register(state, table_ref)?;
    }
    Ok(())
}

// INFERRED for Forever: its docs declare the aura getter shapes; reuse Retail's state lookup.
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
fn register_spell_mount_tooltip_info(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    #[cfg(feature = "retail-12-0-5")]
    crate::c_api::c_tooltip_info_spell_mount::register(state, table_ref)?;
    crate::c_api::c_tooltip_info_aura_instance::register(state, table_ref)?;
    crate::c_api::c_tooltip_info_indexed_aura::register(state, table_ref)?;
    Ok(())
}

#[cfg(feature = "retail-12-1-5")]
fn register_retail_pvp_talent_tooltip_info(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    if crate::client_profile::ACTIVE.uses_retail_model() {
        crate::c_api::c_tooltip_info_pvp_talent::register(state, table_ref)?;
    }
    Ok(())
}

#[cfg(feature = "client-wowforever")]
fn register_forever_tooltip_info(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
        crate::c_api::tooltip_info_retail_epoch_and_forever::c_tooltip_info_appearance::register(
            state, table_ref,
        )?;
        crate::c_api::c_tooltip_info_merchant_cost::register(state, table_ref)?;
        crate::c_api::tooltip_info_retail_epoch_and_forever::c_tooltip_info_outfit::register(
            state, table_ref,
        )?;
        crate::c_api::c_tooltip_info_pvp_talent::register(state, table_ref)?;
    }
    Ok(())
}

/// Dispatch the selected catalog clone through the unchanged item line builder.
pub(crate) fn tooltip_for_item_context(
    state: &mut LuaState,
    item_id: u32,
    item: Option<&crate::items::ItemInfo>,
) -> rilua::Val {
    match item {
        Some(item) => builders::tooltip_for_item_info(state, item_id, item),
        None => builders::empty_tooltip(state, super::TOOLTIP_TYPE_ITEM),
    }
}

pub(crate) fn tooltip_for_owned_item_context(
    state: &mut LuaState,
    item_id: u32,
    item: Option<&crate::items::ItemInfo>,
    owned: &OwnedPresentation,
) -> rilua::Val {
    match item {
        Some(item) => builders::tooltip_for_owned_item_info(state, item_id, item, owned),
        None => builders::empty_tooltip(state, super::TOOLTIP_TYPE_ITEM),
    }
}

pub(crate) fn tooltip_for_item_context_with_sell_price(
    state: &mut LuaState,
    item_id: u32,
    item: Option<&crate::items::ItemInfo>,
) -> rilua::Val {
    match item {
        Some(item) => builders::tooltip_for_item_info_with_request(
            state,
            item_id,
            item,
            builders::RetailSellPriceRequest::without_instance(false),
        ),
        None => builders::empty_tooltip(state, super::TOOLTIP_TYPE_ITEM),
    }
}

/// Publish an unpopulated GetItemByID result for an initial catalog miss.
#[cfg(feature = "retail-12-0-5")]
pub(crate) fn tooltip_for_missing_item_by_id(state: &mut LuaState) -> rilua::Val {
    let tooltip = builders::empty_tooltip(state, super::TOOLTIP_TYPE_ITEM);
    builders::stamp_data_instance(state, tooltip);
    tooltip
}

/// R82 item descriptor bridge; parsing and selection remain in the dispatcher.
pub(crate) fn tooltip_for_item_hyperlink(
    state: &mut LuaState,
    parsed: &crate::c_api::item_descriptor::ParsedItemLink,
    hide_vendor_price: bool,
) -> LuaResult<Option<Val>> {
    sources::tooltip_for_item_link(state, parsed, hide_vendor_price)
}

/// The item ID of an item or toy payload.
pub(crate) fn shown_item_id(state: &mut LuaState, tooltip: Val) -> Option<u32> {
    let Val::Num(kind) = table_get(state, tooltip, "type") else {
        return None;
    };
    let is_item = kind == super::TOOLTIP_TYPE_ITEM || kind == spell::TOOLTIP_TYPE_TOY;
    match table_get(state, tooltip, "id") {
        Val::Num(id) if is_item && id > 0.0 => Some(id as u32),
        _ => None,
    }
}

/// R82 link flags are kept separate from ordinary spell-ID queries.
pub(crate) fn tooltip_for_link_spell(state: &mut LuaState, id: u32) -> Val {
    spell::tooltip_for_spell_options(state, id, true, true)
}

pub(crate) use probes::trade_skill_item_tooltip;
pub(crate) use spell::{cast_time_text, tooltip_for_button_spell, tooltip_for_mount_link};
pub(crate) use spell_cost_range::cost_range_rows;

pub(crate) fn uses_stance_spell_content() -> bool {
    use crate::client_profile::ACTIVE;
    ACTIVE.shares_retail_12_api()
}

/// Feed a spell ID through the existing spell payload builder. The identical
/// bridge is used by every spell-identifying getter, so the published type/id and
/// line set stay in one place.
pub(crate) fn tooltip_for_spell(state: &mut LuaState, spell_id: u32) -> Val {
    spell::tooltip_for_spell_id(state, spell_id)
}

/// Append the common spell lines to an existing tooltip without replacing its identity.
pub(crate) fn append_spell_to_tooltip(
    state: &mut LuaState,
    tooltip: Val,
    spell_id: u32,
) -> LuaResult<()> {
    spell::append_spell_to_tooltip(state, tooltip, spell_id)
}

/// Feed a merchant currency cost through the existing currency payload builder.
/// The native cost getter passes an explicit zero quantity rather than the
/// extended-cost amount (decomp Round 6 §2c), so the record's identity is the
/// only composition input this path supplies. A currency identity with no
/// resident currency row keeps the verified type-5 identity and publishes no
/// lines, because the native post-title rows are UNKNOWN.
///
/// Forever's documented currency-cost getter uses the Retail producer by inference.
#[cfg(modern_retail_api)]
pub(crate) fn tooltip_for_cost_currency(state: &mut LuaState, currency_id: u32) -> LuaResult<Val> {
    let currency = {
        let sim = crate::lua_api::methods::borrow_state(state)?;
        i32::try_from(currency_id)
            .ok()
            .and_then(|id| sim.currency_info.get(&id))
            .cloned()
    };
    if let Some(currency) = currency {
        return Ok(sources::tooltip_for_currency_title(
            state,
            currency.currency_id,
            &currency.name,
            currency.quality,
            0,
        ));
    }
    let saved_top = state.top;
    let tooltip =
        builders::create_identified_tooltip(state, super::TOOLTIP_TYPE_CURRENCY, currency_id);
    state.push(tooltip);
    builders::stamp_data_instance(state, tooltip);
    state.top = saved_top;
    Ok(tooltip)
}

/// Resolved spell description text for getters that compose their own rows.
pub(crate) fn spell_description_text(state: &LuaState, spell_id: u32) -> String {
    spell::resolved_spell_description(state, spell_id)
}

/// Item quality color shared by item names, conduit rows, and keystone titles.
pub(crate) fn item_quality_color(quality: u8) -> (f64, f64, f64) {
    builders::item_quality_color(quality)
}

/// WM97 DQ4: relic-aware item composition for the viewed artifact's socket.
pub(crate) fn tooltip_for_socketed_relic_context(
    state: &mut LuaState,
    item_id: u32,
    item: &crate::items::ItemInfo,
    relic: &crate::c_api::item_descriptor::RelicMetadata,
) -> LuaResult<rilua::Val> {
    builders::tooltip_for_socketed_relic(state, item_id, item, relic)
}

/// `None` is a query without a return value.
#[cfg(feature = "retail-12-0-5")]
pub(crate) fn tooltip_for_spell_identifier_options(
    state: &mut LuaState,
    spell_id: Option<u32>,
    is_mount: bool,
    dont_override: bool,
    is_link: bool,
) -> Option<rilua::Val> {
    if !is_mount {
        return spell::tooltip_for_spell_query(state, spell_id?, dont_override, is_link);
    }
    Some(match spell_id {
        Some(id) => spell::tooltip_for_mount_spell_id(state, id),
        None => builders::empty_tooltip(state, super::TOOLTIP_TYPE_SPELL),
    })
}

/// Select a supplied unit aura before the tooltip builder allocates in the VM.
///
/// VERIFIED plumbing (private-tooltipQ24-20261212/answer.md:17): arg3 is
/// read into arguments.filter and passed to the native aura builder.
/// The caller forwards the authenticated filter here. Mismatch effect
/// inside the builder is UNKNOWN (answer.md:19), and the documented
/// HELPFUL|HARMFUL inclusion (tooltip-forever-317.md) requires the
/// generic getter to keep both-polarity results. The forwarded filter
/// is therefore received but does not restrict polarity selection;
/// `helpful` alone selects. No behavior change.
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub(crate) fn tooltip_for_aura_instance(
    state: &mut LuaState,
    unit: &str,
    instance_id: i32,
    helpful: Option<bool>,
    forwarded_filter: Option<&str>,
) -> rilua::Val {
    let _ = forwarded_filter;
    use crate::lua_api::globals::auras::{AuraFilter, collect_visible_unit_auras};

    let aura = match helpful {
        Some(true) => collect_visible_unit_auras(state, unit, AuraFilter::Helpful),
        Some(false) => collect_visible_unit_auras(state, unit, AuraFilter::Harmful),
        None => {
            let mut auras = collect_visible_unit_auras(state, unit, AuraFilter::Helpful);
            auras.extend(collect_visible_unit_auras(state, unit, AuraFilter::Harmful));
            auras
        }
    }
    .into_iter()
    .find(|aura| aura.aura_instance_id == instance_id);
    spell::tooltip_for_unit_aura(state, aura)
}

/// Dispatch the selected clone through the unchanged aura payload builder.
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub(crate) fn tooltip_for_selected_indexed_aura(
    state: &mut LuaState,
    aura: Option<crate::lua_api::state::AuraInfo>,
) -> rilua::Val {
    spell::tooltip_for_unit_aura(state, aura)
}

/// Feed the selected totem's text through the existing tooltip publication path.
pub(crate) fn tooltip_for_totem_text(
    state: &mut LuaState,
    name: &str,
    remaining: &str,
) -> LuaResult<rilua::Val> {
    builders::tooltip_for_totem_text(state, name, remaining)
}

/// Bounded custom payload identity for getters that compose their own lines.
/// The shared D56 stamp stays in one place; the caller supplies the declared
/// `Enum.TooltipDataType` and, when the getter has one, its identity id.
pub(crate) fn compose_tooltip(state: &mut LuaState, tooltip_type: f64, id: Option<f64>) -> Val {
    let tooltip = builders::empty_tooltip(state, tooltip_type);
    if let Some(id) = id {
        table_set(state, tooltip, "id", Val::Num(id));
    }
    builders::stamp_data_instance(state, tooltip);
    tooltip
}

/// Append one line after the payload's current last line.
pub(crate) fn append_line(
    state: &mut LuaState,
    tooltip: Val,
    line_type: f64,
    text: &str,
    color: Option<(f64, f64, f64)>,
) -> Val {
    append_line_with_right(state, tooltip, line_type, text, color, None, None)
}

/// Append one double line (left and right text) after the current last line.
pub(crate) fn append_double_line(
    state: &mut LuaState,
    tooltip: Val,
    line_type: f64,
    left_text: &str,
    left_color: Option<(f64, f64, f64)>,
    right_text: &str,
    right_color: Option<(f64, f64, f64)>,
) -> Val {
    append_line_with_right(
        state,
        tooltip,
        line_type,
        left_text,
        left_color,
        Some(right_text),
        right_color,
    )
}

fn append_line_with_right(
    state: &mut LuaState,
    tooltip: Val,
    line_type: f64,
    left_text: &str,
    left_color: Option<(f64, f64, f64)>,
    right_text: Option<&str>,
    right_color: Option<(f64, f64, f64)>,
) -> Val {
    let saved_top = state.top;
    state.push(tooltip);
    let lines = table_get(state, tooltip, "lines");
    let index = next_line_index(state, lines);
    let line =
        builders::push_tooltip_line(state, lines, index, line_type, left_text, left_color, false);
    if let Some(right_text) = right_text {
        if builders::uses_modern_tooltip_data() {
            let rgb = right_color
                .or_else(|| builders::client_color(state, b"NORMAL_FONT_COLOR"))
                .unwrap_or((1.0, 0.82, 0.0));
            let color = builders::color_table(state, rgb.0, rgb.1, rgb.2, 1.0);
            state.push(color);
            crate::c_api::tooltip_data::publish_rgb(state, color, rgb);
            crate::c_api::tooltip_data::publish_side(state, line, true, Some(right_text), color);
        } else {
            let text = create_string(state, right_text);
            table_set(state, line, "rightText", text);
            if let Some((r, g, b)) = right_color {
                let color = builders::color_table(state, r, g, b, 1.0);
                table_set(state, line, "rightColor", color);
            }
        }
    }
    state.top = saved_top;
    line
}

fn next_line_index(state: &mut LuaState, lines: Val) -> i64 {
    let Val::Table(lines_ref) = lines else {
        return 1;
    };
    let mut index = 1;
    while state
        .gc
        .tables
        .get(lines_ref)
        .is_some_and(|table| table.get_int(index) != Val::Nil)
    {
        index += 1;
    }
    index
}

/// Format a pinned global string with one numeric argument.
pub(crate) fn format_global_numeric(
    state: &mut LuaState,
    key: &str,
    value: f64,
) -> LuaResult<String> {
    let template = crate::c_api::global_val(state, key);
    let formatter = crate::c_api::global_val(state, "format");
    let formatted = call_function_state(state, formatter, &[template, Val::Num(value)])?;
    val_to_string(state, formatted)
        .ok_or_else(|| rilua::runtime_error(format!("localized formatter did not return {key}")))
}

/// Format a pinned global string with two numeric arguments (for example
/// `TOOLTIP_TALENT_RANK`, which carries a current and a maximum rank).
pub(crate) fn format_global_pair(
    state: &mut LuaState,
    key: &str,
    first: f64,
    second: f64,
) -> LuaResult<String> {
    let template = crate::c_api::global_val(state, key);
    let formatter = crate::c_api::global_val(state, "format");
    let formatted = call_function_state(
        state,
        formatter,
        &[template, Val::Num(first), Val::Num(second)],
    )?;
    val_to_string(state, formatted)
        .ok_or_else(|| rilua::runtime_error(format!("localized formatter did not return {key}")))
}

/// Format a pinned global string with one text argument.
pub(crate) fn format_global_text(
    state: &mut LuaState,
    key: &str,
    value: &str,
) -> LuaResult<String> {
    format_global_texts(state, key, &[value])
}

/// Format a pinned global string with text arguments.
pub(crate) fn format_global_texts(
    state: &mut LuaState,
    key: &str,
    values: &[impl AsRef<str>],
) -> LuaResult<String> {
    let formatter = crate::c_api::global_val(state, "format");
    let mut arguments = vec![crate::c_api::global_val(state, key)];
    for value in values {
        arguments.push(create_string(state, value.as_ref()));
    }
    let formatted = call_function_state(state, formatter, &arguments)?;
    val_to_string(state, formatted)
        .ok_or_else(|| rilua::runtime_error(format!("localized formatter did not return {key}")))
}

/// Client color row as RGB, or `None` when the client has no such color.
pub(crate) fn named_color(state: &mut LuaState, key: &str) -> Option<(f64, f64, f64)> {
    builders::client_color(state, key.as_bytes())
}

/// Pinned global string value, or `None` when the global is absent.
pub(crate) fn global_text(state: &mut LuaState, key: &str) -> Option<String> {
    let value = crate::c_api::global_val(state, key);
    val_to_string(state, value)
}

type TooltipScriptFn = fn(&mut LuaState) -> LuaResult<u32>;

fn register_tooltip_methods(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
    entries: &[(&'static str, TooltipScriptFn)],
) -> LuaResult<()> {
    for &(name, func) in entries {
        table_set_rust_fn_static(state, table_ref, name, func)?;
    }
    Ok(())
}

fn register_item_spell_aura_methods(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    register_item_container_methods(state, table_ref)?;
    register_quest_and_recipe_methods(state, table_ref)?;
    register_socket_and_currency_methods(state, table_ref)?;
    register_misc_content_methods(state, table_ref)?;
    Ok(())
}

fn register_item_container_methods(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    register_tooltip_methods(
        state,
        table_ref,
        &[
            ("GetBagItem", c_tooltip_get_bag_item),
            ("GetGuildBankItem", c_tooltip_get_guild_bank_item),
            ("GetItem", c_tooltip_get_item),
            #[cfg(not(feature = "retail-12-0-5"))]
            ("GetItemByID", c_tooltip_get_item_by_id),
            ("GetItemByGUID", c_tooltip_get_item_by_guid),
            ("GetOwnedItemByID", c_tooltip_get_owned_item_by_id),
            ("GetInventoryItem", c_tooltip_get_inventory_item),
            ("GetMerchantItem", c_tooltip_get_merchant_item),
            ("GetUpgradeItem", c_tooltip_get_upgrade_item),
            ("GetTooltipDataForItem", c_tooltip_get_tooltip_data_for_item),
        ],
    )
}

fn register_quest_and_recipe_methods(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    register_tooltip_methods(
        state,
        table_ref,
        &[
            ("GetQuestCurrency", c_tooltip_get_quest_currency),
            ("GetQuestItem", c_tooltip_get_quest_item),
            ("GetQuestLogCurrency", c_tooltip_get_quest_log_currency),
            ("GetQuestLogItem", c_tooltip_get_quest_log_item),
            ("GetRecipeReagentItem", c_tooltip_get_recipe_reagent_item),
            ("GetRecipeResultItem", c_tooltip_get_recipe_result_item),
            (
                "GetRecipeResultItemForOrder",
                c_tooltip_get_recipe_result_item_for_order,
            ),
            ("GetTradeSkillItem", c_tooltip_get_trade_skill_item),
            ("GetTradePlayerItem", c_tooltip_get_trade_player_item),
            ("GetTradeTargetItem", c_tooltip_get_trade_target_item),
            (
                "GetTrainerService",
                crate::c_api::trainer_service::get_trainer_service_tooltip,
            ),
        ],
    )
}

fn register_socket_and_currency_methods(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    register_tooltip_methods(
        state,
        table_ref,
        &[
            ("GetBackpackToken", c_tooltip_get_backpack_token),
            ("GetCurrencyByID", c_tooltip_get_currency_by_id),
            ("GetCurrencyToken", c_tooltip_get_currency_token),
            ("GetSocketedItem", c_tooltip_get_socketed_item),
            ("GetSocketGem", c_tooltip_get_socket_gem),
            ("GetExistingSocketGem", c_tooltip_get_existing_socket_gem),
        ],
    )
}

fn register_misc_content_methods(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    register_tooltip_methods(
        state,
        table_ref,
        &[
            ("GetTraitEntry", c_tooltip_get_trait_entry),
            ("GetAction", c_tooltip_get_action),
            ("GetAchievementByID", c_tooltip_get_achievement_by_id),
            (
                "GetInstanceLockEncountersComplete",
                c_tooltip_get_instance_lock_encounters_complete,
            ),
            // VERIFIED absent (tooltip-326): no profile declares
            // GetLFGDungeon and no original consumer calls it; the
            // declared reward getters live in the Round7 module.
            ("GetPetAction", c_tooltip_get_pet_action),
            ("GetShapeshift", c_tooltip_get_shapeshift),
            #[cfg(not(feature = "retail-12-0-5"))]
            ("GetMountBySpellID", c_tooltip_get_mount_by_spell_id),
            ("GetCompanionPet", c_tooltip_get_companion_pet),
            ("GetTalent", c_tooltip_get_talent),
            ("GetToyByItemID", c_tooltip_get_toy_by_item_id),
            ("GetHeirloomByItemID", c_tooltip_get_heirloom_by_item_id),
            ("GetMinimapMouseover", c_tooltip_get_minimap_mouseover),
        ],
    )
}

fn register_spell_aura_unit_methods(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    register_tooltip_methods(
        state,
        table_ref,
        &[
            ("GetSpellBookItem", c_tooltip_get_spell_book_item),
            #[cfg(not(feature = "retail-12-0-5"))]
            ("GetSpellByID", c_tooltip_get_spell_by_id),
            #[cfg(not(feature = "retail-12-0-5"))]
            ("GetUnitBuff", c_tooltip_get_unit_buff),
            #[cfg(not(feature = "retail-12-0-5"))]
            (
                "GetUnitBuffByAuraInstanceID",
                c_tooltip_get_unit_buff_by_aura_instance_id,
            ),
            #[cfg(not(feature = "retail-12-0-5"))]
            ("GetUnitDebuff", c_tooltip_get_unit_debuff),
            #[cfg(not(feature = "retail-12-0-5"))]
            (
                "GetUnitDebuffByAuraInstanceID",
                c_tooltip_get_unit_debuff_by_aura_instance_id,
            ),
            ("GetUnitAura", c_tooltip_get_unit_aura),
            #[cfg(not(feature = "retail-12-0-5"))]
            (
                "GetUnitAuraByAuraInstanceID",
                c_tooltip_get_unit_aura_by_aura_instance_id,
            ),
            ("GetHyperlink", c_tooltip_get_hyperlink),
            ("GetInboxItem", c_tooltip_get_inbox_item),
            ("GetSendMailItem", c_tooltip_get_send_mail_item),
            ("GetSpell", c_tooltip_get_spell),
            ("GetWorldCursor", c_tooltip_get_world_cursor),
            ("GetWorldLootObject", c_tooltip_get_world_loot_object),
            ("GetUnit", c_tooltip_get_unit),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::super::{LINE_TYPE_ITEM_LEVEL, LINE_TYPE_ITEM_NAME};
    use super::builders::tooltip_for_item_id;
    use super::unit::tooltip_for_unit;
    use crate::lua_api::env::WowLuaEnv;
    use crate::lua_api::methods::{table_get, val_to_string};
    use rilua::vm::state::LuaState;
    use rilua::{LuaApiMut, Val};

    #[test]
    fn tooltip_for_item_id_populates_name_and_level_lines() {
        let env = WowLuaEnv::new().expect("should create WowLuaEnv");
        let mut lua = env.rilua_mut();
        let tooltip = tooltip_for_item_id(lua.state_mut(), 6948);
        let mut state = lua.state_mut();
        let lines = table_get(&mut state, tooltip, "lines");

        let name_line = get_array_element(&mut state, lines, 1);
        assert_eq!(line_type(&mut state, name_line), Some(LINE_TYPE_ITEM_NAME));
        assert_eq!(
            line_text(&mut state, name_line).as_deref(),
            Some("Hearthstone")
        );

        let level_line = get_array_element(&mut state, lines, 2);
        assert_eq!(
            line_type(&mut state, level_line),
            Some(LINE_TYPE_ITEM_LEVEL)
        );
        assert_eq!(
            line_text(&mut state, level_line).as_deref(),
            Some("Item Level 1")
        );
    }

    #[test]
    fn tooltip_for_unit_player_shows_name_and_level() {
        let env = WowLuaEnv::new().expect("should create WowLuaEnv");
        {
            let mut sim = env.state().borrow_mut();
            sim.player.name = "Tester".to_string();
            sim.player.level = 99;
            sim.player.class_index = 3;
            sim.player.race_index = 1;
        }
        let tooltip = {
            let mut lua = env.rilua_mut();
            tooltip_for_unit(lua.state_mut(), "player").expect("the player has a tooltip")
        };
        let mut lua = env.rilua_mut();
        let state = lua.state_mut();
        let lines = table_get(state, tooltip, "lines");
        let name_line = get_array_element(state, lines, 1);
        assert_eq!(line_text(state, name_line).as_deref(), Some("Tester"));

        let level_line = get_array_element(state, lines, 2);
        assert_eq!(line_text(state, level_line).as_deref(), Some("Level 99"));
    }

    fn get_array_element(state: &mut LuaState, table: Val, index: i64) -> Val {
        let Val::Table(table_ref) = table else {
            return Val::Nil;
        };
        state
            .gc
            .tables
            .get(table_ref)
            .map(|table| table.get_int(index))
            .unwrap_or(Val::Nil)
    }

    fn line_type(state: &mut LuaState, line: Val) -> Option<f64> {
        match table_get(state, line, "type") {
            Val::Num(value) => Some(value),
            _ => None,
        }
    }

    fn line_text(state: &mut LuaState, line: Val) -> Option<String> {
        let text_val = table_get(state, line, "leftText");
        val_to_string(state, text_val)
    }
}
