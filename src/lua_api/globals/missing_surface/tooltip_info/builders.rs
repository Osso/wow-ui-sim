use super::super::TOOLTIP_TYPE_ITEM;
use super::enchantment_line::{append_enchantment_lines, append_temporary_enchant_line};
use super::item_detail_lines::append_possession_lines;
use super::item_detail_lines::append_requirement_lines;
use super::item_effect_lines::{
    push_item_effect_lines, push_remaining_cooldown_line, push_spell_tooltips_of_effects,
};
use super::item_level_line::append_item_level_line;
use super::item_set_lines::append_item_set_lines;
use super::item_stat_lines::{push_equip_stats, push_stats_and_resistances};
use super::recipe_product_lines::append_recipe_product;
use super::socket_lines::{append_own_gem_lines, append_socket_lines};
use crate::c_api::item_descriptor::ParsedItemLink;
use crate::c_api::item_spell::item_link_for_parsed;
use crate::items;
use crate::lua_api::globals::real::pet_spell_book;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::table_get;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
pub(crate) use sim_base::lua_api::globals::missing_surface::tooltip_info::builders::build_unresolved_conversion_item_tooltip;
pub(super) use sim_base::lua_api::globals::missing_surface::tooltip_info::builders::stamp_data_instance;
use sim_items::lua_api::globals::missing_surface::tooltip_info::builders::ItemSource;
pub(crate) use sim_items::lua_api::globals::missing_surface::tooltip_info::builders::OwnedPresentation;
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::builders::RetailSellPriceRequest;
use sim_items::lua_api::globals::missing_surface::tooltip_info::builders::append_closing_lines;
use sim_items::lua_api::globals::missing_surface::tooltip_info::builders::append_socketed_relic_lines;
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::builders::create_identified_tooltip;
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::builders::empty_tooltip;
#[cfg(all(
    any(feature = "retail-12-1-5", feature = "client-wowforever"),
    feature = "retail-12-1-5"
))]
pub(crate) use sim_items::lua_api::globals::missing_surface::tooltip_info::builders::empty_untyped_tooltip;
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::builders::ensure_pet_info_state;
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::builders::friendly_green;
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::builders::get_pet_tamers_for_map;
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::builders::get_spell_for_pet_action;
pub(crate) use sim_items::lua_api::globals::missing_surface::tooltip_info::builders::item_quality_color;
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::builders::item_row;
use sim_items::lua_api::globals::missing_surface::tooltip_info::builders::item_value_lines;
pub(crate) use sim_items::lua_api::globals::missing_surface::tooltip_info::builders::name_by_guid;
use sim_items::lua_api::globals::missing_surface::tooltip_info::builders::name_by_link;
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::builders::pet_action_spell_id;
use sim_items::lua_api::globals::missing_surface::tooltip_info::builders::pet_info_slot_from_stack;
use sim_items::lua_api::globals::missing_surface::tooltip_info::builders::push_item_equip_slot_line;
use sim_items::lua_api::globals::missing_surface::tooltip_info::builders::push_item_name_line;
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::builders::push_plain_line;
use sim_items::lua_api::globals::missing_surface::tooltip_info::builders::push_retail_sell_price_line;
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::builders::push_tooltip_line;
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::builders::push_value_lines;
use sim_items::lua_api::globals::missing_surface::tooltip_info::builders::report_line_error;
#[cfg(all(any(feature = "profile-retail", feature = "client-ptr"), test))]
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::builders::table_get_int;
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::builders::tooltip_detail_color;
use sim_items::lua_api::globals::missing_surface::tooltip_info::builders::with_owned_item_level;
use sim_items::lua_api::globals::missing_surface::tooltip_info::heirloom_line::append_heirloom_upgrade;
use sim_items::lua_api::globals::missing_surface::tooltip_info::item_collection_lines::{
    append_appearance_feedback, append_cosmetic_mark, append_cosmetic_use, append_equipment_sets,
    append_toy_lines,
};
use sim_items::lua_api::globals::missing_surface::tooltip_info::item_condition_lines::{
    append_disenchant_hint, append_inactive_effects, append_other_specializations,
    append_pvp_item_level, append_random_enchantment, append_socket_hint,
};
use sim_items::lua_api::globals::missing_surface::tooltip_info::item_state_lines::{
    append_applied_transmog, append_crafting_quality, append_lock, append_refund_time,
    append_upgrade_level,
};

#[cfg(all(test, any(feature = "profile-retail", feature = "client-ptr")))]
#[path = "builder_contract_tests.rs"]
mod builder_contract_tests;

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

pub(super) fn tooltip_for_item_info(
    state: &mut LuaState,
    item_id: u32,
    item: &items::ItemInfo,
) -> Val {
    build_item_tooltip(state, item_id, item, None, ItemSource::Catalog)
}

/// The tooltip of an item of the quest window or the quest log.
#[cfg(modern_retail_api)]
pub(crate) fn tooltip_for_quest_item(
    state: &mut LuaState,
    item_id: u32,
    item: &items::ItemInfo,
) -> Val {
    build_item_tooltip(state, item_id, item, None, ItemSource::Quest)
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

fn build_item_tooltip(
    state: &mut LuaState,
    item_id: u32,
    item: &items::ItemInfo,
    request: Option<RetailSellPriceRequest>,
    source: ItemSource<'_>,
) -> Val {
    // The new link that the client builds.
    let link = match source {
        ItemSource::Link(link) => borrow_state(state)
            .ok()
            .map(|sim| item_link_for_parsed(&sim, item, link)),
        ItemSource::Catalog | ItemSource::Quest | ItemSource::Owned(_) => None,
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

/// Adds the rows of the item behind the rows that the tooltip has.
pub(super) fn populate_item_tooltip_lines(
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
    append_leading_rows(state, tooltip, item_id, item, source);

    let mut next_index = super::spell::tooltip_line_count(state, lines) + 1;
    push_item_equip_slot_line(state, tooltip, item_id, item, &mut next_index);
    let values = item_value_lines(state, item_id, item);
    push_value_lines(state, tooltip, values, &mut next_index);
    let is_bound = source.owned().is_some_and(|owned| owned.is_bound);
    push_stats_and_resistances(state, tooltip, item_id, item, is_bound, &mut next_index);
    append_enchantments(state, tooltip, source);
    let random = append_random_enchantment(state, tooltip, item_id, item, source);
    report_line_error(state, random);
    append_gem_rows(state, tooltip, item_id, item, source);
    let inactive = append_inactive_effects(state, tooltip, item_id, item);
    report_line_error(state, inactive);
    append_effects_and_requirements(state, tooltip, item_id, item, source);
    let quality = append_crafting_quality(state, tooltip, item_id, source.link());
    report_line_error(state, quality);
    append_closing_lines(state, tooltip, item_id, item, source);
    let hints = append_disenchant_hint(state, tooltip, item_id, item, source.link())
        .and_then(|()| append_socket_hint(state, tooltip, item, source));
    report_line_error(state, hints);
    append_collection_lines(state, tooltip, item_id, source);
    if let Some(seconds) = owned.and_then(|owned| owned.refund_seconds) {
        let refund = append_refund_time(state, tooltip, seconds);
        report_line_error(state, refund);
    }
    next_index = super::spell::tooltip_line_count(state, lines) + 1;
    push_retail_sell_price_line(state, lines, next_index, item_id, item, sell_price_request);
    let feedback = append_appearance_feedback(state, tooltip, item_id);
    report_line_error(state, feedback);
    state.top = saved_top;
}

/// The rows between the name and the equipment slot.
fn append_leading_rows(
    state: &mut LuaState,
    tooltip: Val,
    item_id: u32,
    item: &items::ItemInfo,
    source: ItemSource<'_>,
) {
    let bonus_lists = source.bonus_lists();
    let transmog = source.owned().and_then(|owned| owned.applied_transmog);
    let leading = append_item_level_line(state, tooltip, item)
        .and_then(|()| append_upgrade_level(state, tooltip, bonus_lists))
        .and_then(|()| append_heirloom_upgrade(state, tooltip, item_id, bonus_lists))
        .and_then(|()| append_cosmetic_mark(state, tooltip, item_id))
        .and_then(|()| match transmog {
            Some(applied) => append_applied_transmog(state, tooltip, applied),
            None => Ok(()),
        })
        .and_then(|()| append_possession_lines(state, tooltip, item_id, item, source.owned()))
        .and_then(|()| append_lock(state, tooltip, item_id))
        .and_then(|()| append_toy_lines(state, tooltip, item_id));
    report_line_error(state, leading);
}

/// The gems in the sockets of the item, then the rows of an item that is a gem.
fn append_gem_rows(
    state: &mut LuaState,
    tooltip: Val,
    item_id: u32,
    item: &items::ItemInfo,
    source: ItemSource<'_>,
) {
    append_socket_lines(state, tooltip, item_id, &source.sockets(item));
    let own_gem = append_own_gem_lines(state, tooltip, item_id, item);
    report_line_error(state, own_gem);
}

/// The rows between the open hint and the sell price.
fn append_collection_lines(
    state: &mut LuaState,
    tooltip: Val,
    item_id: u32,
    source: ItemSource<'_>,
) {
    if source.owned().is_some() {
        let sets = append_equipment_sets(state, tooltip, item_id);
        report_line_error(state, sets);
    }
    let specializations = append_other_specializations(state, tooltip, item_id, source);
    report_line_error(state, specializations);
    let cosmetic = append_cosmetic_use(state, tooltip, item_id);
    report_line_error(state, cosmetic);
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

/// VERIFIED (clean room answers 310, C and 378, b): Retail, PTR and Forever have the effects before
/// the requirements, Mists has them after. INFERRED: Wrath, Era and Anniversary do as Mists.
fn append_effects_and_requirements(
    state: &mut LuaState,
    tooltip: Val,
    item_id: u32,
    item: &items::ItemInfo,
    source: ItemSource<'_>,
) {
    let owned = source.owned();
    let lines = table_get(state, tooltip, "lines");
    let effects_first = crate::client_profile::ACTIVE.shares_retail_12_api();
    if !effects_first {
        let requirements = append_requirement_lines(state, tooltip, item_id, item, source);
        report_line_error(state, requirements);
    }
    let mut next_index = super::spell::tooltip_line_count(state, lines) + 1;
    let charges_left = owned.map(|owned| owned.charges_left);
    // Forever has them before the enchantment.
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::WowForever {
        push_equip_stats(state, tooltip, item_id, item, &mut next_index);
    }
    let added_spells =
        push_item_effect_lines(state, lines, item_id, item, charges_left, &mut next_index);
    append_recipe_product(state, tooltip, item_id);
    let set = append_item_set_lines(state, tooltip, item_id);
    report_line_error(state, set);
    let pvp_level = append_pvp_item_level(state, tooltip, item, source.link());
    report_line_error(state, pvp_level);
    if effects_first {
        let requirements = append_requirement_lines(state, tooltip, item_id, item, source);
        report_line_error(state, requirements);
    }
    next_index = super::spell::tooltip_line_count(state, lines) + 1;
    if let Some(left) = owned.and_then(|owned| owned.cooldown_left_ms) {
        push_remaining_cooldown_line(state, lines, left, &mut next_index);
    }
    push_spell_tooltips_of_effects(state, lines, &added_spells, &mut next_index);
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
