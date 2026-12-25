#[cfg(not(feature = "retail-12-0-5"))]
use super::super::TOOLTIP_TYPE_UNIT_AURA;
use super::super::{
    LINE_TYPE_SPELL_NAME, TOOLTIP_TYPE_COMPANION_PET, TOOLTIP_TYPE_ITEM, TOOLTIP_TYPE_SPELL,
};
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
use super::builders::pet_action_spell_id;
use super::builders::{
    RetailSellPriceRequest, empty_tooltip, push_plain_line, push_tooltip_line, stamp_data_instance,
    tooltip_for_item_id, tooltip_for_item_id_with_request, tooltip_for_socket_description,
};
use super::original_macro::push_original_action_tooltip;
use super::sources::{
    inbox_attachment_item_id, merchant_item_id, parse_spell_source, recipe_output_item,
    tooltip_for_bag_item, tooltip_for_currency, tooltip_for_item_source,
    tooltip_for_send_mail_item, tooltip_for_trade_player_item, trade_skill_item_id,
    trade_slot_item_id,
};
#[cfg(not(feature = "retail-12-0-5"))]
use super::spell::lookup_player_aura;
#[cfg(not(feature = "retail-12-0-5"))]
use super::spell::lookup_player_aura_by_instance_id;
#[cfg(not(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
)))]
use super::spell::spell_id_for_talent_id;
use super::spell::{tooltip_for_spell_id, tooltip_for_toy_item_id, tooltip_for_unit_aura};
use super::unit::{tooltip_for_unit, tooltip_for_world_cursor, tooltip_for_world_loot};
#[cfg(feature = "retail-12-1-5")]
use crate::c_api::action_macros::macro_tooltip_directive;
use crate::c_api::action_macros::macro_tooltip_spell;
use crate::c_api::c_tooltip_info_equipment_set::push_equipment_set_tooltip;
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
use crate::c_api::tooltip_info_retail_epoch_and_forever::c_tooltip_info_outfit::push_action_outfit;
use crate::lua_api::globals::currency_data;
use crate::lua_api::globals::missing_surface::item_spell::{
    current_item_upgrade_location, parse_item_guid,
};
use crate::lua_api::globals::spellbook_data;
use crate::lua_api::methods::{borrow_state, create_string, table_get, table_set, val_to_string};
use crate::lua_api::state_types::CollectionAction;
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn c_tooltip_get_trait_entry(state: &mut LuaState) -> LuaResult<u32> {
    let entry_id = u32::from_stack(state, 1)?;
    let rank = Option::<u32>::from_stack(state, 2)?;
    let description = borrow_state(state)?
        .trait_rank_descriptions
        .get(&(entry_id, rank.unwrap_or(1)))
        .cloned();
    let spell_id = crate::c_api::talent_spell::spell_id_for_entry(entry_id);
    let tooltip = spell_id.map_or(Val::Nil, |id| {
        super::spell::tooltip_for_trait_rank(state, id, description.as_deref())
    });
    state.push(tooltip);
    Ok(1)
}

pub(super) fn c_tooltip_get_action(state: &mut LuaState) -> LuaResult<u32> {
    let slot = u32::from_stack(state, 1)?;
    #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
    if push_action_outfit(state, slot)? {
        return Ok(1);
    }
    if push_original_action_tooltip(state, slot)? {
        return Ok(1);
    }
    let (collection, action_spell) = {
        let sim = borrow_state(state)?;
        (
            sim.action_collections.get(&slot).cloned(),
            sim.action_bars.get(&slot).copied(),
        )
    };
    if let Some(CollectionAction::EquipmentSet(id)) = collection
        && equipment_set_action_tooltip_enabled()
    {
        return push_equipment_set_tooltip(state, id);
    }
    let tooltip = project_action_tooltip(state, slot, collection, action_spell)?;
    state.push(tooltip);
    Ok(1)
}

fn project_action_tooltip(
    state: &mut LuaState,
    slot: u32,
    collection: Option<CollectionAction>,
    action_spell: Option<u32>,
) -> LuaResult<Val> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    if let Some(tooltip) = shared_collection_tooltip(state, collection.as_ref()) {
        return Ok(tooltip);
    }
    Ok(
        if let Some(CollectionAction::Mount { spell_id, .. }) = collection {
            super::spell::tooltip_for_mount_spell_id(state, spell_id)
        } else if let Some(id) = action_spell {
            tooltip_for_spell_id(state, id)
        } else if ACTIVE.uses_retail_model() {
            tooltip_for_retail_macro(state, slot)?
        } else if ACTIVE == ClientProfile::WowForever {
            tooltip_for_forever_nonspell_action(state, slot)?
        } else {
            Val::Nil
        },
    )
}

fn shared_collection_tooltip(
    state: &mut LuaState,
    action: Option<&CollectionAction>,
) -> Option<Val> {
    use crate::client_profile::ACTIVE;
    if !ACTIVE.shares_retail_12_api() {
        return None;
    }
    match action {
        // R88h183: Retail and Forever use the same toy producer.
        Some(CollectionAction::Toy(id)) => Some(tooltip_for_toy_item_id(state, *id)),
        Some(CollectionAction::Item(id)) => Some(tooltip_for_item_id(state, *id)),
        // INFERRED R88h226: reuse the known companion payload for this GUID.
        Some(CollectionAction::BattlePet(id)) => {
            Some(tooltip_for_companion_pet(state, id).unwrap_or(Val::Nil))
        }
        _ => None,
    }
}

fn equipment_set_action_tooltip_enabled() -> bool {
    use crate::client_profile::{ACTIVE, ClientProfile};
    matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    )
}

pub(super) fn c_tooltip_get_bag_item(state: &mut LuaState) -> LuaResult<u32> {
    let bag = i32::from_stack(state, 1)?;
    let slot = i32::from_stack(state, 2)?;
    let tooltip = tooltip_for_bag_item(state, bag, slot);
    state.push(tooltip);
    Ok(1)
}

pub(super) fn c_tooltip_get_currency_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let currency_id = i32::from_stack(state, 1)?;
    let amount = Option::<i32>::from_stack(state, 2)?;
    use crate::client_profile::{ACTIVE, ClientProfile};
    if ACTIVE == ClientProfile::WowForever && !currency_data::forever_has_currency_type(currency_id)
    {
        return crate::c_api::tooltip_data::unknown_getter_failure();
    }
    if ACTIVE.shares_retail_12_api() {
        let amount = currency_tooltip_amount(amount);
        let Some(tooltip) = crate::c_api::c_tooltip_info_currency::build_currency_tooltip(
            state,
            currency_id,
            amount,
        )?
        else {
            return crate::c_api::tooltip_data::unknown_getter_failure();
        };
        state.push(tooltip);
        return Ok(1);
    }
    #[cfg(feature = "client-mists")]
    let tooltip = super::mists_currency::build(state, currency_id, amount)?;
    #[cfg(not(feature = "client-mists"))]
    let tooltip = currency_data::get_currency_by_id(currency_id)
        .map(|currency| tooltip_for_currency(state, currency, amount));
    let tooltip = tooltip.unwrap_or_else(|| {
        use super::super::TOOLTIP_TYPE_CURRENCY;
        empty_tooltip(state, TOOLTIP_TYPE_CURRENCY)
    });
    state.push(tooltip);
    Ok(1)
}

fn currency_tooltip_amount(amount: Option<i32>) -> Option<i32> {
    // VERIFIED R88h222 supplement: absent display amount has a clear presence flag.
    // UNKNOWN native omitted public quantity; INFERRED preserve absence for Forever.
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
        amount
    } else {
        Some(amount.unwrap_or(0))
    }
}

pub(super) fn c_tooltip_get_currency_token(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let entry = crate::c_api::item_spell::read_currency_list_entry(state, index)?;
    push_currency_entry_tooltip(state, entry.as_ref().filter(|row| !row.is_header))
}

pub(super) fn c_tooltip_get_backpack_token(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let entry = crate::c_api::item_spell::read_backpack_currency_entry(state, index)?;
    push_currency_entry_tooltip(state, entry)
}

fn push_currency_entry_tooltip(
    state: &mut LuaState,
    entry: Option<&currency_data::CurrencyEntry>,
) -> LuaResult<u32> {
    use super::super::TOOLTIP_TYPE_CURRENCY;
    let tooltip = match entry {
        Some(entry) if cfg!(feature = "retail-12-1-5") => {
            let amount = live_currency_quantity(state, entry.currency_id)?;
            crate::c_api::c_tooltip_info_currency::build_currency_tooltip(
                state,
                entry.currency_id,
                amount,
            )?
            .unwrap_or_else(|| empty_tooltip(state, TOOLTIP_TYPE_CURRENCY))
        }
        Some(entry) if cfg!(feature = "client-wowforever") => {
            let amount = live_currency_quantity(state, entry.currency_id)?;
            tooltip_for_currency(state, entry, amount)
        }
        #[cfg(feature = "client-mists")]
        Some(entry) => super::mists_currency::build(state, entry.currency_id, None)?
            .unwrap_or_else(|| empty_tooltip(state, TOOLTIP_TYPE_CURRENCY)),
        #[cfg(not(feature = "client-mists"))]
        Some(entry) => tooltip_for_currency(state, entry, None),
        None => empty_tooltip(state, TOOLTIP_TYPE_CURRENCY),
    };
    state.push(tooltip);
    Ok(1)
}

fn live_currency_quantity(state: &LuaState, currency_id: i32) -> LuaResult<Option<i32>> {
    Ok(borrow_state(state)?
        .currency_info
        .get(&currency_id)
        .map(|info| info.quantity))
}

pub(super) fn c_tooltip_get_item(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip = tooltip_for_item_source(state, stack_val(state, 1));
    state.push(tooltip);
    Ok(1)
}

#[cfg(not(feature = "retail-12-0-5"))]
pub(super) fn c_tooltip_get_item_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = u32::from_stack(state, 1)?;
    let tooltip = tooltip_for_item_id(state, item_id);
    state.push(tooltip);
    Ok(1)
}

pub(super) fn c_tooltip_get_item_by_guid(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    let tooltip = if let Some(tooltip) = owned_guid_tooltip(state, &guid) {
        tooltip
    } else if let Some((_, _, item_id)) = parse_item_guid(&guid) {
        tooltip_for_item_id(state, item_id)
    } else {
        empty_tooltip(state, TOOLTIP_TYPE_ITEM)
    };
    let guid = create_string(state, &guid);
    table_set(state, tooltip, "guid", guid);
    state.push(tooltip);
    Ok(1)
}

fn owned_guid_tooltip(state: &mut LuaState, guid: &str) -> Option<Val> {
    #[cfg(feature = "retail-12-1-5")]
    {
        use crate::c_api::item_location::ItemSlot;
        use crate::c_api::item_spell::item_equip::{find_identity_slot, parse_owned_tooltip_guid};
        let identity = parse_owned_tooltip_guid(guid)?;
        let (slot, id) = {
            let sim = borrow_state(state).ok()?;
            let slot = find_identity_slot(&sim, identity)?;
            (slot, slot.item_id(&sim)?)
        };
        return Some(match slot {
            ItemSlot::Bag(bag, index) => tooltip_for_bag_item(state, bag, index),
            ItemSlot::Equipment(slot) => super::sources::tooltip_for_equipped_item(state, slot, id),
        });
    }
    #[cfg(not(feature = "retail-12-1-5"))]
    {
        let _ = (state, guid);
        None
    }
}

pub(super) fn c_tooltip_get_owned_item_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = u32::from_stack(state, 1)?;
    let tooltip = owned_item_tooltip(state, item_id)?;
    state.push(tooltip);
    Ok(1)
}

fn owned_item_tooltip(state: &mut LuaState, item_id: u32) -> LuaResult<Val> {
    // R88h280: the native builder/searches produce a bare item request even
    // when storage yields no object, so a known catalog item still publishes
    // its bare tooltip. An unknown catalog ID stays an empty miss.
    let sim = borrow_state(state)?;
    let bag = sim
        .bag_items
        .iter()
        .find(|(_, item)| item.item_id == item_id)
        .map(|(&(bag, slot), _)| (bag, slot));
    let equipped = sim
        .player
        .equipped_items
        .iter()
        .find(|(_, item)| item.item_id == item_id)
        .map(|(&slot, _)| slot);
    let known = sim.item_info(item_id).is_some();
    drop(sim);
    Ok(match (bag, equipped, known) {
        (Some((bag, slot)), _, _) => tooltip_for_bag_item(state, bag, slot),
        (None, Some(slot), _) => owned_equipped_tooltip(state, slot, item_id),
        (None, None, true) => tooltip_for_item_id(state, item_id),
        (None, None, false) => empty_tooltip(state, TOOLTIP_TYPE_ITEM),
    })
}

#[cfg(feature = "retail-12-1-5")]
fn owned_equipped_tooltip(state: &mut LuaState, slot: i32, item_id: u32) -> Val {
    super::sources::tooltip_for_equipped_item(state, slot, item_id)
}

#[cfg(not(feature = "retail-12-1-5"))]
fn owned_equipped_tooltip(state: &mut LuaState, _slot: i32, item_id: u32) -> Val {
    tooltip_for_item_id(state, item_id)
}

pub(super) fn c_tooltip_get_recipe_reagent_item(state: &mut LuaState) -> LuaResult<u32> {
    let recipe_id = i32::from_stack(state, 1)?;
    let reagent_index = i32::from_stack(state, 2)?;
    let tooltip = trade_skill_item_id(recipe_id, Some(reagent_index))
        .map(|item_id| tooltip_for_item_id(state, item_id))
        .unwrap_or_else(|| empty_tooltip(state, TOOLTIP_TYPE_ITEM));
    state.push(tooltip);
    Ok(1)
}

pub(super) fn c_tooltip_get_recipe_result_item(state: &mut LuaState) -> LuaResult<u32> {
    let recipe_id = i32::from_stack(state, 1)?;
    let tooltip = if let Some(item_id) = recipe_output_item(recipe_id) {
        tooltip_for_item_id(state, item_id)
    } else {
        empty_tooltip(state, TOOLTIP_TYPE_ITEM)
    };
    state.push(tooltip);
    Ok(1)
}

pub(super) fn c_tooltip_get_recipe_result_item_for_order(state: &mut LuaState) -> LuaResult<u32> {
    let recipe_id = i32::from_stack(state, 1)?;
    let tooltip = if let Some(item_id) = recipe_output_item(recipe_id) {
        tooltip_for_item_id(state, item_id)
    } else {
        empty_tooltip(state, TOOLTIP_TYPE_ITEM)
    };
    state.push(tooltip);
    Ok(1)
}

pub(super) fn c_tooltip_get_trade_skill_item(state: &mut LuaState) -> LuaResult<u32> {
    let recipe_id = i32::from_stack(state, 1)?;
    let reagent_index = Option::<i32>::from_stack(state, 2)?;
    let tooltip = trade_skill_tooltip_item(state, recipe_id, reagent_index)?
        .map(|item_id| tooltip_for_item_id(state, item_id))
        .unwrap_or_else(|| empty_tooltip(state, TOOLTIP_TYPE_ITEM));
    state.push(tooltip);
    Ok(1)
}

/// Vanilla, TBC and Wrath pass a TradeSkillFrame row, not a recipe ID.
fn trade_skill_tooltip_item(
    state: &LuaState,
    index: i32,
    reagent: Option<i32>,
) -> LuaResult<Option<u32>> {
    #[cfg(any(
        feature = "client-wrath",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    return crate::lua_api::globals::real::classic_trade_skill::tooltip_item(state, index, reagent);
    #[cfg(not(any(
        feature = "client-wrath",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    )))]
    {
        let _ = state;
        Ok(trade_skill_item_id(index, reagent))
    }
}

pub(super) fn c_tooltip_get_trade_player_item(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    let tooltip = tooltip_for_trade_player_item(state, slot);
    state.push(tooltip);
    Ok(1)
}

pub(super) fn c_tooltip_get_trade_target_item(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    let tooltip = trade_slot_item_id(state, slot, false)
        .map(|item_id| tooltip_for_item_id(state, item_id))
        .unwrap_or_else(|| empty_tooltip(state, TOOLTIP_TYPE_ITEM));
    state.push(tooltip);
    Ok(1)
}

pub(super) fn c_tooltip_get_merchant_item(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    let request = RetailSellPriceRequest::without_instance(true);
    let tooltip = merchant_item_id(state, slot)
        .map(|item_id| tooltip_for_item_id_with_request(state, item_id, request))
        .unwrap_or_else(|| empty_tooltip(state, TOOLTIP_TYPE_ITEM));
    state.push(tooltip);
    Ok(1)
}

#[cfg(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub(super) fn c_tooltip_get_talent(state: &mut LuaState) -> LuaResult<u32> {
    let first = u32::from_stack(state, 1)?;
    let second = Option::<u32>::from_stack(state, 2)
        .unwrap_or(None)
        .unwrap_or(0);
    let lines = {
        use crate::c_api::classic_talents;
        let sim = borrow_state(state)?;
        let group = classic_talents::active_group(&sim);
        classic_talents::tooltip_talent_id(&sim, first, second).and_then(|talent_id| {
            classic_talents::tooltip_lines(&sim.classic_talents, group, talent_id)
        })
    };
    let tooltip = empty_tooltip(state, TOOLTIP_TYPE_SPELL);
    let table = table_get(state, tooltip, "lines");
    for (index, line) in lines.unwrap_or_default().iter().enumerate() {
        push_plain_line(state, table, index as i64 + 1, line);
    }
    state.push(tooltip);
    Ok(1)
}

#[cfg(not(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
)))]
pub(super) fn c_tooltip_get_talent(state: &mut LuaState) -> LuaResult<u32> {
    let talent_id = u32::from_stack(state, 1)?;
    let tooltip = spell_id_for_talent_id(state, talent_id)
        .map(|spell_id| tooltip_for_spell_id(state, spell_id))
        .unwrap_or_else(|| empty_tooltip(state, TOOLTIP_TYPE_SPELL));
    state.push(tooltip);
    Ok(1)
}

#[cfg(not(feature = "retail-12-0-5"))]
pub(super) fn c_tooltip_get_mount_by_spell_id(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = u32::from_stack(state, 1)?;
    let tooltip = super::spell::tooltip_for_mount_spell_id(state, spell_id);
    state.push(tooltip);
    Ok(1)
}

pub(super) fn c_tooltip_get_companion_pet(state: &mut LuaState) -> LuaResult<u32> {
    let pet_id = Option::<String>::from_stack(state, 1)?;
    let tooltip = pet_id
        .as_deref()
        .and_then(|pet_id| tooltip_for_companion_pet(state, pet_id))
        .unwrap_or_else(|| empty_tooltip(state, TOOLTIP_TYPE_COMPANION_PET));
    state.push(tooltip);
    Ok(1)
}

fn tooltip_for_companion_pet(state: &mut LuaState, pet_id: &str) -> Option<Val> {
    let pet = {
        let sim = borrow_state(state).ok()?;
        sim.world
            .pets
            .iter()
            .find(|pet| pet.pet_id == pet_id)
            .cloned()
    }?;

    let saved_top = state.top;
    let tooltip = empty_tooltip(state, TOOLTIP_TYPE_COMPANION_PET);
    state.push(tooltip);
    stamp_data_instance(state, tooltip);
    let lines = table_get(state, tooltip, "lines");
    push_plain_line(state, lines, 1, &pet.name);
    push_plain_line(
        state,
        lines,
        2,
        &format!("Level {} Battle Pet", pet.level.max(1)),
    );
    let pet_id = create_string(state, &pet.pet_id);
    table_set(state, tooltip, "id", pet_id);
    table_set(state, tooltip, "speciesID", Val::Num(pet.species_id as f64));
    state.top = saved_top;
    Some(tooltip)
}

pub(super) fn c_tooltip_get_toy_by_item_id(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = u32::from_stack(state, 1)?;
    let tooltip = tooltip_for_toy_item_id(state, item_id);
    state.push(tooltip);
    Ok(1)
}

pub(super) fn c_tooltip_get_heirloom_by_item_id(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = u32::from_stack(state, 1)?;
    let tooltip = tooltip_for_item_id(state, item_id);
    state.push(tooltip);
    Ok(1)
}

pub(super) fn c_tooltip_get_socketed_item(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::globals::missing_surface::item_socket_info;
    let tooltip = item_socket_info::socketed_item_description(state)
        .map(|(item_id, level)| tooltip_for_socket_description(state, item_id, level))
        .unwrap_or_else(|| empty_tooltip(state, TOOLTIP_TYPE_ITEM));
    state.push(tooltip);
    Ok(1)
}

pub(super) fn c_tooltip_get_socket_gem(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::globals::missing_surface::item_socket_info;
    let index = i32::from_stack(state, 1)?;
    let tooltip = item_socket_info::new_socket_item_id(state, index)
        .map(|item_id| tooltip_for_item_id(state, item_id))
        .unwrap_or_else(|| empty_tooltip(state, TOOLTIP_TYPE_ITEM));
    state.push(tooltip);
    Ok(1)
}

pub(super) fn c_tooltip_get_existing_socket_gem(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::globals::missing_surface::item_socket_info;
    let index = i32::from_stack(state, 1)?;
    let tooltip = item_socket_info::existing_socket_item_id(state, index)
        .map(|item_id| tooltip_for_item_id(state, item_id))
        .unwrap_or_else(|| tooltip_for_empty_socket(state, index));
    state.push(tooltip);
    Ok(1)
}

// INFERRED: use the localized socket-type label for a supplied empty socket.
// Retail and Forever TooltipInfoDocumentation.lua:287 declares this getter.
fn tooltip_for_empty_socket(state: &mut LuaState, index: i32) -> Val {
    use crate::lua_api::globals::missing_surface::item_socket_info;
    use crate::lua_api::methods::val_to_string;
    if !cfg!(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever"
    )) {
        return empty_tooltip(state, TOOLTIP_TYPE_ITEM);
    }
    let Some(kind) = item_socket_info::socket_type_name(state, index) else {
        return empty_tooltip(state, TOOLTIP_TYPE_ITEM);
    };
    let key = format!("EMPTY_SOCKET_{}", kind.to_ascii_uppercase());
    let value = table_get(state, Val::Table(state.global), &key);
    let label = val_to_string(state, value);
    let tooltip = empty_tooltip(state, TOOLTIP_TYPE_ITEM);
    if let Some(text) = label {
        let saved_top = state.top;
        state.push(tooltip);
        stamp_data_instance(state, tooltip);
        let lines = table_get(state, tooltip, "lines");
        push_plain_line(state, lines, 1, &text);
        state.top = saved_top;
    }
    tooltip
}

pub(super) fn c_tooltip_get_minimap_mouseover(state: &mut LuaState) -> LuaResult<u32> {
    use super::super::TOOLTIP_TYPE_MINIMAP_MOUSEOVER;
    let (zone, subzone) = {
        let sim = borrow_state(state)?;
        (sim.world.zone_name.clone(), sim.world.sub_zone_name.clone())
    };
    let tooltip = empty_tooltip(state, TOOLTIP_TYPE_MINIMAP_MOUSEOVER);
    state.push(tooltip);
    stamp_data_instance(state, tooltip);
    let lines = table_get(state, tooltip, "lines");
    for (offset, text) in [zone, subzone]
        .iter()
        .filter(|text| !text.is_empty())
        .enumerate()
    {
        push_tooltip_line(
            state,
            lines,
            offset as i64 + 1,
            LINE_TYPE_SPELL_NAME,
            text,
            None,
            false,
        );
    }
    Ok(1)
}

pub(super) fn c_tooltip_get_upgrade_item(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip = match current_item_upgrade_location(state) {
        Some(slot @ crate::c_api::item_location::ItemSlot::Bag(bag, index)) => {
            let level =
                crate::c_api::item_upgrade_preview::preview_level(&*borrow_state(state)?, slot);
            super::sources::tooltip_for_upgrade_bag_item(state, bag, index, level)
        }
        Some(slot) => {
            let id = slot.item_id(&*borrow_state(state)?);
            match id {
                Some(id) => tooltip_for_item_id(state, id),
                None => empty_tooltip(state, TOOLTIP_TYPE_ITEM),
            }
        }
        None => empty_tooltip(state, TOOLTIP_TYPE_ITEM),
    };
    state.push(tooltip);
    Ok(1)
}

pub(super) fn c_tooltip_get_inventory_item(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let slot = i32::from_stack(state, 2)?;
    // Use the same unit/slot lookup as GetInventoryItemID. A missing item
    // leaves the original consumer responsible for the empty-slot tooltip.
    let Some(item_id) =
        crate::lua_api::globals::inventory_probes::player_equipped_item_id(state, &unit, slot)
    else {
        return Ok(0);
    };
    #[cfg(feature = "retail-12-1-5")]
    let tooltip = super::sources::tooltip_for_equipped_item(state, slot, item_id);
    #[cfg(not(feature = "retail-12-1-5"))]
    let tooltip = tooltip_for_item_id(state, item_id);
    #[cfg(feature = "retail-12-1-5")]
    {
        let cost = {
            let sim = borrow_state(state)?;
            crate::c_api::merchant_repair::equipped_repair_quote(&sim, slot)
        };
        super::sources::stamp_repair_cost(state, tooltip, cost);
    }
    state.push(tooltip);
    Ok(1)
}

pub(super) fn c_tooltip_get_tooltip_data_for_item(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip = tooltip_for_item_source(state, stack_val(state, 1));
    state.push(tooltip);
    Ok(1)
}

pub(super) fn c_tooltip_get_spell_book_item(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    // The spellbook hover passes its bank (`Blizzard_SpellBookItem.lua:489`).
    // Modern callers pass the numeric `Enum.SpellBookSpellBank`; Classic
    // callers pass the legacy string tokens `BOOKTYPE_SPELL`/`BOOKTYPE_PET`
    // ("spell"/"pet", `Classic/SpellBookFrame.lua:223`). Player-bank and
    // omitted-bank behavior matches base on every profile. The simulator
    // models only the ordered player bank; a pet-bank slot publishes the
    // empty spell tooltip instead of the player spell at the same index.
    const PET_SPELL_BANK: i32 = 1;
    let is_pet_bank = match stack_val(state, 2) {
        Val::Num(bank) => bank == PET_SPELL_BANK as f64,
        Val::Str(_) => val_to_string(state, stack_val(state, 2)).as_deref() == Some("pet"),
        _ => false,
    };
    let entry = if is_pet_bank {
        crate::lua_api::globals::real::pet_spell_book::slot_spell(state, 1)?
            .map(|spell| spell.spell_id)
    } else {
        spellbook_data::player_slot(state, slot).map(|(_, entry, _)| entry.spell_id)
    };
    let tooltip = match entry {
        Some(spell_id) => tooltip_for_spell_id(state, spell_id),
        None => empty_tooltip(state, TOOLTIP_TYPE_SPELL),
    };
    state.push(tooltip);
    Ok(1)
}

#[cfg(not(feature = "retail-12-0-5"))]
pub(super) fn c_tooltip_get_spell_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = u32::from_stack(state, 1)?;
    let dont_override = stack_val(state, 4).is_truthy();
    let is_link = stack_val(state, 6).is_truthy();
    let tooltip = super::spell::tooltip_for_spell_options(state, spell_id, dont_override, is_link);
    state.push(tooltip);
    Ok(1)
}

#[cfg(not(feature = "retail-12-0-5"))]
pub(super) fn c_tooltip_get_unit_buff(state: &mut LuaState) -> LuaResult<u32> {
    let _unit = String::from_stack(state, 1)?;
    let index = i32::from_stack(state, 2)?;
    let aura = lookup_player_aura(state, index);
    let tooltip = tooltip_for_unit_aura(state, aura);
    state.push(tooltip);
    Ok(1)
}

#[cfg(not(feature = "retail-12-0-5"))]
pub(super) fn c_tooltip_get_unit_buff_by_aura_instance_id(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let aura_instance_id = i32::from_stack(state, 2)?;
    let aura = if unit == "player" {
        lookup_player_aura_by_instance_id(state, aura_instance_id)
    } else {
        None
    };
    let tooltip = tooltip_for_unit_aura(state, aura);
    state.push(tooltip);
    Ok(1)
}

#[cfg(not(feature = "retail-12-0-5"))]
pub(super) fn c_tooltip_get_unit_debuff(state: &mut LuaState) -> LuaResult<u32> {
    let _unit = String::from_stack(state, 1)?;
    let _index = i32::from_stack(state, 2)?;
    let tooltip = empty_tooltip(state, TOOLTIP_TYPE_UNIT_AURA);
    state.push(tooltip);
    Ok(1)
}

#[cfg(not(feature = "retail-12-0-5"))]
pub(super) fn c_tooltip_get_unit_debuff_by_aura_instance_id(
    state: &mut LuaState,
) -> LuaResult<u32> {
    let _unit = String::from_stack(state, 1)?;
    let _aura_instance_id = i32::from_stack(state, 2)?;
    let tooltip = empty_tooltip(state, TOOLTIP_TYPE_UNIT_AURA);
    state.push(tooltip);
    Ok(1)
}

pub(super) fn c_tooltip_get_unit_aura(state: &mut LuaState) -> LuaResult<u32> {
    crate::c_api::unit_aura_access::require_unit_aura_access(state, "C_TooltipInfo.GetUnitAura")?;
    use crate::lua_api::globals::auras::{collect_visible_unit_auras, filter_from_str};
    let unit = String::from_stack(state, 1)?;
    let index = i32::from_stack(state, 2)?;
    let filter = String::from_stack(state, 3).unwrap_or_default();
    let aura = index.checked_sub(1).and_then(|offset| {
        let offset = usize::try_from(offset).ok()?;
        collect_visible_unit_auras(state, &unit, filter_from_str(&filter))
            .into_iter()
            .nth(offset)
    });
    let tooltip = tooltip_for_unit_aura(state, aura);
    state.push(tooltip);
    Ok(1)
}

#[cfg(not(feature = "retail-12-0-5"))]
pub(super) fn c_tooltip_get_unit_aura_by_aura_instance_id(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let aura_instance_id = i32::from_stack(state, 2)?;
    let aura = if unit == "player" {
        lookup_player_aura_by_instance_id(state, aura_instance_id)
    } else {
        None
    };
    let tooltip = tooltip_for_unit_aura(state, aura);
    state.push(tooltip);
    Ok(1)
}

pub(super) fn c_tooltip_get_hyperlink(state: &mut LuaState) -> LuaResult<u32> {
    crate::c_api::c_tooltip_info_hyperlink::get_hyperlink(state)
}

pub(super) fn c_tooltip_get_inbox_item(state: &mut LuaState) -> LuaResult<u32> {
    let message_index = i32::from_stack(state, 1)?;
    let attachment_index = Option::<i32>::from_stack(state, 2)?;
    let tooltip = inbox_attachment_item_id(state, message_index, attachment_index)
        .map(|item_id| tooltip_for_item_id(state, item_id))
        .unwrap_or_else(|| empty_tooltip(state, TOOLTIP_TYPE_ITEM));
    state.push(tooltip);
    Ok(1)
}

pub(super) fn c_tooltip_get_send_mail_item(state: &mut LuaState) -> LuaResult<u32> {
    let attachment_index = Option::<i32>::from_stack(state, 1)?;
    let tooltip = tooltip_for_send_mail_item(state, attachment_index);
    state.push(tooltip);
    Ok(1)
}

pub(super) fn c_tooltip_get_spell(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip = parse_spell_source(state, stack_val(state, 1))
        .map(|spell_id| tooltip_for_spell_id(state, spell_id))
        .unwrap_or_else(|| empty_tooltip(state, TOOLTIP_TYPE_SPELL));
    state.push(tooltip);
    Ok(1)
}

pub(super) fn c_tooltip_get_world_cursor(state: &mut LuaState) -> LuaResult<u32> {
    match tooltip_for_world_cursor(state)? {
        Some(tooltip) => state.push(tooltip),
        None => return crate::c_api::tooltip_data::unknown_getter_failure(),
    }
    Ok(1)
}

pub(super) fn c_tooltip_get_world_loot_object(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    match tooltip_for_world_loot(state, &unit)? {
        Some(tooltip) => state.push(tooltip),
        None => return crate::c_api::tooltip_data::unknown_getter_failure(),
    }
    Ok(1)
}

pub(super) fn c_tooltip_get_unit(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let tooltip = tooltip_for_unit(state, &unit);
    state.push(tooltip);
    Ok(1)
}

fn achievement_payload_enabled() -> bool {
    // VERIFIED (tooltip-326): Retail, PTR and Forever declare this
    // getter identically (number argument). On Forever/PTR this is
    // accessor-level (TooltipDataHandler) with no selected opener:
    // Forever loads Classic PetCollection (no SetAchievementByID
    // caller), and the Shared opener is not selected by this fixture
    // on PTR. INFERRED: the Mists `SetAchievementByID` method shows
    // the same rows. Other profiles keep the prior placeholder.
    matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
            | crate::client_profile::ClientProfile::Mists
    )
}

fn achievement_id_from_stack(state: &mut LuaState) -> LuaResult<i32> {
    // VERIFIED (tooltip-320): the pinned Retail Pet Journal consumer
    // stores achievement ids as digit strings
    // (Blizzard_PetCollection.lua:9-10) and passes them to
    // SetAchievementByID; the Mists consumer does the same
    // (Blizzard_PetCollection.lua:9-10, :568, :753). Only pure
    // ASCII-digit strings are accepted on Retail, PTR and Mists (no
    // trim, no sign); Forever declares number and has no selected
    // digit-string consumer, so strings keep the strict FromStack
    // error there. Native acceptance for other inputs remains UNKNOWN.
    let active = crate::client_profile::ACTIVE;
    if active.uses_retail_model() || active == crate::client_profile::ClientProfile::Mists {
        if let Val::Str(_) = stack_val(state, 1) {
            let text = String::from_stack(state, 1)?;
            let is_pure_ascii_digits =
                !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
            if is_pure_ascii_digits {
                if let Ok(id) = text.parse::<i32>() {
                    return Ok(id);
                }
            }
        }
    }
    i32::from_stack(state, 1)
}

pub(super) fn c_tooltip_get_achievement_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let achievement_id = achievement_id_from_stack(state)?;
    // VERIFIED (tooltip-326): declaring profiles share the type-12 payload.
    if achievement_payload_enabled() {
        let tooltip = crate::c_api::c_tooltip_info_hyperlink::catalog::tooltip_for_achievement_id(
            state,
            achievement_id,
        )?;
        state.push(tooltip.unwrap_or(Val::Nil));
        return Ok(1);
    }
    let name = borrow_state(state)?
        .achievements
        .get(&achievement_id)
        .map(|a| a.name.clone());
    let Some(name) = name else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let tooltip = empty_tooltip(state, TOOLTIP_TYPE_SPELL);
    state.push(tooltip);
    stamp_data_instance(state, tooltip);
    let lines = table_get(state, tooltip, "lines");
    push_plain_line(state, lines, 1, &name);
    Ok(1)
}

// VERIFIED absent natively (private-tooltipQ13-20261212/answer.md:4):
// exact GetAura-as-C_TooltipInfo-member patterns have 0 hits in the Retail
// 70688 and Forever 70707 retained trees. No profile declaration was found
// in the cached TooltipInfoDocumentation.lua for any profile (retail, ptr,
// wowforever, mists, era, anniversary). Registration removed on all
// profiles; the former c_tooltip_get_aura probe is deleted with it.

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(super) fn c_tooltip_get_guild_bank_item(state: &mut LuaState) -> LuaResult<u32> {
    crate::c_api::c_tooltip_info_item_sources::get_guild_bank_item(state)
}

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
pub(super) fn c_tooltip_get_guild_bank_item(state: &mut LuaState) -> LuaResult<u32> {
    let _tab = i32::from_stack(state, 1)?;
    let _slot = i32::from_stack(state, 2)?;
    state.push(Val::Nil);
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(super) use crate::c_api::c_tooltip_info_instance_lock::get_encounters as c_tooltip_get_instance_lock_encounters_complete;

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
pub(super) fn c_tooltip_get_instance_lock_encounters_complete(
    state: &mut LuaState,
) -> LuaResult<u32> {
    let _difficulty_id = Option::<i32>::from_stack(state, 1)?;
    let _lock_id = Option::<i32>::from_stack(state, 2)?;
    state.push(Val::Nil);
    Ok(1)
}

// VERIFIED absent (tooltip-326): GetLFGDungeon is not declared in any
// profile TooltipInfoDocumentation.lua and has no original consumer;
// its former nil probe is deleted with the registration.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(super) fn c_tooltip_get_pet_action(state: &mut LuaState) -> LuaResult<u32> {
    crate::c_api::c_tooltip_info_pet_action::get_pet_action(state)
}

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
pub(super) fn c_tooltip_get_pet_action(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    match pet_action_spell_id(state, slot) {
        Some(spell_id) => {
            let tooltip = tooltip_for_spell_id(state, spell_id);
            state.push(tooltip);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

pub(super) fn c_tooltip_get_quest_currency(state: &mut LuaState) -> LuaResult<u32> {
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        return crate::c_api::c_tooltip_info_currency::get_quest_currency(state);
    }
    let _quest_type = Option::<String>::from_stack(state, 1)?;
    let _currency_index = Option::<i32>::from_stack(state, 2)?;
    state.push(Val::Nil);
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(super) fn c_tooltip_get_quest_item(state: &mut LuaState) -> LuaResult<u32> {
    crate::c_api::c_tooltip_info_item_sources::get_quest_item(state)
}

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
pub(super) fn c_tooltip_get_quest_item(state: &mut LuaState) -> LuaResult<u32> {
    let _quest_type = Option::<String>::from_stack(state, 1)?;
    let _slot = Option::<i32>::from_stack(state, 2)?;
    state.push(Val::Nil);
    Ok(1)
}

pub(super) fn c_tooltip_get_quest_log_currency(state: &mut LuaState) -> LuaResult<u32> {
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        // PTR and Forever declare the same arguments; payload semantics follow Retail by inference.
        return crate::c_api::c_tooltip_info_currency::get_quest_log_currency(state);
    }
    let _currency_type = Option::<i32>::from_stack(state, 1)?;
    let _index = Option::<i32>::from_stack(state, 2)?;
    state.push(Val::Nil);
    Ok(1)
}

#[cfg(modern_retail_api)]
pub(super) fn c_tooltip_get_quest_log_item(state: &mut LuaState) -> LuaResult<u32> {
    crate::c_api::c_tooltip_info_item_sources::get_quest_log_item(state)
}

#[cfg(not(modern_retail_api))]
pub(super) fn c_tooltip_get_quest_log_item(state: &mut LuaState) -> LuaResult<u32> {
    let _quest_type = Option::<String>::from_stack(state, 1)?;
    let _slot = Option::<i32>::from_stack(state, 2)?;
    state.push(Val::Nil);
    Ok(1)
}

pub(super) fn c_tooltip_get_shapeshift(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    let form = {
        let sim = borrow_state(state)?;
        let zero_based = usize::try_from(slot.saturating_sub(1)).unwrap_or(usize::MAX);
        sim.shapeshift_forms.get(zero_based).cloned()
    };
    let Some(form) = form else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let tooltip = empty_tooltip(state, TOOLTIP_TYPE_SPELL);
    state.push(tooltip);
    stamp_data_instance(state, tooltip);
    super::spell::append_stance_spell_content(state, tooltip, form.spell_id, &form.name)?;
    if !crate::c_api::tooltip_data::enabled() || form.spell_id != 0 {
        table_set(state, tooltip, "id", Val::Num(form.spell_id as f64));
    }
    Ok(1)
}

// VERIFIED R88h220: Retail Macro type and token identity survive spell composition.
// INFERRED: resolve explicit spell then item names; native ambiguity is UNKNOWN.
// Bare and unresolved directives retain the macro name.
fn tooltip_for_retail_macro(state: &mut LuaState, slot: u32) -> LuaResult<Val> {
    let entry = {
        let sim = borrow_state(state)?;
        sim.action_macros.get(&slot).and_then(|&id| {
            let index = id.checked_sub(1)? as usize;
            sim.macros.get(index).map(|entry| (id, entry.clone()))
        })
    };
    let Some((id, entry)) = entry else {
        return Ok(Val::Nil);
    };
    let tooltip = if let Some(tooltip) = explicit_retail_macro_tooltip(state, &entry.body) {
        tooltip
    } else {
        let tooltip = super::compose_tooltip(state, 25.0, Some(f64::from(id)));
        super::append_line(state, tooltip, 0.0, &entry.name, None);
        return Ok(tooltip);
    };
    table_set(state, tooltip, "type", Val::Num(25.0));
    table_set(state, tooltip, "id", Val::Num(f64::from(id)));
    Ok(tooltip)
}

fn tooltip_for_forever_nonspell_action(state: &mut LuaState, slot: u32) -> LuaResult<Val> {
    let (collection, macro_entry) = {
        let sim = borrow_state(state)?;
        let entry = sim
            .action_macros
            .get(&slot)
            .and_then(|id| id.checked_sub(1))
            .and_then(|index| sim.macros.get(index as usize))
            .map(|entry| (entry.name.clone(), entry.body.clone()));
        (sim.action_collections.get(&slot).cloned(), entry)
    };
    Ok(match (collection, macro_entry) {
        (Some(CollectionAction::Item(id)), _) => tooltip_for_item_id(state, id),
        (_, Some((name, body))) => tooltip_for_macro(state, &name, &body),
        _ => Val::Nil,
    })
}

fn tooltip_for_macro(state: &mut LuaState, name: &str, body: &str) -> Val {
    if let Some(id) = macro_tooltip_spell(state, body) {
        return tooltip_for_spell_id(state, id);
    }
    // Forever TooltipInfoSharedDocumentation.lua:121 identifies Macro as 25.
    let saved_top = state.top;
    let tooltip = empty_tooltip(state, 25.0);
    state.push(tooltip);
    stamp_data_instance(state, tooltip);
    let lines = table_get(state, tooltip, "lines");
    push_plain_line(state, lines, 1, name);
    state.top = saved_top;
    tooltip
}

fn explicit_retail_macro_tooltip(state: &mut LuaState, body: &str) -> Option<Val> {
    if let Some(spell) = macro_tooltip_spell(state, body) {
        return Some(tooltip_for_spell_id(state, spell));
    }
    #[cfg(feature = "retail-12-1-5")]
    {
        let name = macro_tooltip_directive(body)?;
        // INFERRED: the name search of `GetItemInfo`, which finds only items of the player.
        let id =
            crate::c_api::item_spell::owned_item_id_by_name(&*borrow_state(state).ok()?, name)?;
        return Some(tooltip_for_item_id(state, id));
    }
    #[cfg(not(feature = "retail-12-1-5"))]
    None
}
