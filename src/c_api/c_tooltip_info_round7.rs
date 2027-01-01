//! Round 7 `C_TooltipInfo` getters. Native-miss paths stay empty until the
//! simulator has the state needed by the decoded producer.

use crate::c_api::c_tooltip_info_hyperlink::parse::KeystoneLink;
use crate::c_api::item_spell::item_guid_for_bag_slot;
use crate::c_api::tooltip_getter_args;
use crate::client_profile::ACTIVE;
use crate::items::ItemInfo;
use crate::lua_api::globals::missing_surface::tooltip_info::build_unresolved_conversion_item_tooltip;
use crate::lua_api::globals::missing_surface::tooltip_info::name_by_guid;
use crate::lua_api::globals::missing_surface::tooltip_info::named_color;
use crate::lua_api::globals::missing_surface::tooltip_info::tooltip_for_button_spell;
use crate::lua_api::globals::missing_surface::tooltip_info::tooltip_for_item_context;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::table_set;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};
pub use sim_base::c_api::c_tooltip_info_round7::ItemInteractionTooltipInput;
pub use sim_base::c_api::c_tooltip_info_round7::ItemInteractionTooltipLine;
pub use sim_base::c_api::c_tooltip_info_round7::SlottedKeystoneKeyFloor;
pub use sim_base::c_api::c_tooltip_info_round7::SlottedKeystoneTooltipInput;
use sim_items::c_api::c_tooltip_info_round7::ITEM_INTERACTION_CLEANSE_KIND;
use sim_items::c_api::c_tooltip_info_round7::ITEM_INTERACTION_CONVERSION_KIND;
use sim_items::c_api::c_tooltip_info_round7::LFG_REWARD_USAGE;
use sim_items::c_api::c_tooltip_info_round7::LFG_SHORTAGE_USAGE;
use sim_items::c_api::c_tooltip_info_round7::POSSESSION_USAGE;
use sim_items::c_api::c_tooltip_info_round7::QUEST_SPECIAL_USAGE;
use sim_items::c_api::c_tooltip_info_round7::RECIPE_RANK_USAGE;
use sim_items::c_api::c_tooltip_info_round7::RUNEFORGE_USAGE;
use sim_items::c_api::c_tooltip_info_round7::append_keystone_affix_rows;
use sim_items::c_api::c_tooltip_info_round7::append_keystone_row;
use sim_items::c_api::c_tooltip_info_round7::append_selected_keystone_rows;
use sim_items::c_api::c_tooltip_info_round7::build_linked_keystone_plan;
use sim_items::c_api::c_tooltip_info_round7::cleansing_item_interaction_tooltip;
use sim_items::c_api::c_tooltip_info_round7::empty_item_interaction_tooltip;
use sim_items::c_api::c_tooltip_info_round7::find_owned_quest_item;
use sim_items::c_api::c_tooltip_info_round7::find_quest_special_item_object;
use sim_items::c_api::c_tooltip_info_round7::first_possession_spell_id;
use sim_items::c_api::c_tooltip_info_round7::has_unsupported_runeforge_customization;
use sim_items::c_api::c_tooltip_info_round7::item_for_owned_guid;
use sim_items::c_api::c_tooltip_info_round7::item_interaction_source_is_owned;
use sim_items::c_api::c_tooltip_info_round7::keystone_item_matches;
use sim_items::c_api::c_tooltip_info_round7::lfg_reward_profile_enabled;
use sim_items::c_api::c_tooltip_info_round7::lfg_tooltip_reward;
use sim_items::c_api::c_tooltip_info_round7::no_values;
use sim_items::c_api::c_tooltip_info_round7::publish_quest_party_progress;
use sim_items::c_api::c_tooltip_info_round7::quest_cache_lookup_for_index;
use sim_items::c_api::c_tooltip_info_round7::register_getters;
use sim_items::c_api::c_tooltip_info_round7::replace_linked_keystone_header;
use sim_items::c_api::c_tooltip_info_round7::selected_keystone;
use sim_items::c_api::c_tooltip_info_round7::selected_keystone_item;

pub(crate) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    crate::c_api::c_tooltip_info_azerite_essence::register_essence(state, namespace)?;
    crate::c_api::c_tooltip_info_azerite_essence::register_slot(state, namespace)?;
    register_lfg_rewards(state, namespace)?;
    register_getters(
        state,
        namespace,
        &[
            ("GetItemInteractionItem", get_item_interaction_item),
            ("GetPossession", get_possession),
            ("GetQuestLogSpecialItem", publish_quest_log_special_item),
            ("GetQuestPartyProgress", publish_quest_party_progress),
            ("GetRecipeRankInfo", get_recipe_rank_info),
            ("GetRuneforgeResultItem", get_runeforge_result_item),
            ("GetSlottedKeystone", get_slotted_keystone),
        ],
    )
}

fn get_item_interaction_item(state: &mut LuaState) -> LuaResult<u32> {
    // INFERRED for Forever: its selected consumer uses the shared supplied input model.
    let Some(input) = borrow_state(state)?.item_interaction_tooltip_input.clone() else {
        return no_values();
    };
    let Some(kind) = input.object_kind else {
        return no_values();
    };
    let Some(tooltip) = item_interaction_tooltip_for_kind(state, kind, &input)? else {
        return no_values();
    };
    state.push(tooltip);
    Ok(1)
}

fn item_interaction_tooltip_for_kind(
    state: &mut LuaState,
    kind: i32,
    input: &ItemInteractionTooltipInput,
) -> LuaResult<Option<Val>> {
    match kind {
        ITEM_INTERACTION_CLEANSE_KIND => cleansing_item_interaction_tooltip(state, input),
        ITEM_INTERACTION_CONVERSION_KIND => conversion_item_interaction_tooltip(state, input),
        _ => Ok(Some(empty_item_interaction_tooltip(state))),
    }
}

fn conversion_item_interaction_tooltip(
    state: &mut LuaState,
    input: &ItemInteractionTooltipInput,
) -> LuaResult<Option<Val>> {
    if !item_interaction_source_is_owned(state, input) {
        return Ok(None);
    }
    conversion_output_tooltip(state, input)
}

fn conversion_output_tooltip(
    state: &mut LuaState,
    input: &ItemInteractionTooltipInput,
) -> LuaResult<Option<Val>> {
    let Some(output_item_id) = input.conversion_output_item_id else {
        return Ok(None);
    };
    if output_item_id == 0 {
        return Ok(Some(build_unresolved_conversion_item_tooltip(state)));
    }
    let Some(output_item) = borrow_state(state)?.item_info(output_item_id).cloned() else {
        return Ok(None);
    };
    Ok(Some(tooltip_for_item_context(
        state,
        output_item_id,
        Some(&output_item),
    )))
}

fn register_lfg_rewards(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    // VERIFIED (tooltip-326): Retail, PTR and Forever docs declare both
    // reward getters identically. Register on every declaring profile;
    // modeled misses still return no values below.
    table_set_rust_fn_static(
        state,
        namespace,
        "GetLFGDungeonReward",
        get_lfg_dungeon_reward,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetLFGDungeonShortageReward",
        get_lfg_dungeon_shortage_reward,
    )
}

fn get_lfg_dungeon_reward(state: &mut LuaState) -> LuaResult<u32> {
    let dungeon_id = tooltip_getter_args::signed(state, 1, LFG_REWARD_USAGE)?;
    let reward_index = tooltip_getter_args::signed(state, 2, LFG_REWARD_USAGE)?;
    if !lfg_reward_profile_enabled() {
        return no_values();
    }
    let Some(reward) = lfg_tooltip_reward(state, dungeon_id, reward_index, None) else {
        return no_values();
    };
    publish_lfg_tooltip_reward(state, reward)
}

fn get_lfg_dungeon_shortage_reward(state: &mut LuaState) -> LuaResult<u32> {
    let dungeon_id = tooltip_getter_args::signed(state, 1, LFG_SHORTAGE_USAGE)?;
    let severity = tooltip_getter_args::signed(state, 2, LFG_SHORTAGE_USAGE)?;
    let reward_index = tooltip_getter_args::signed(state, 3, LFG_SHORTAGE_USAGE)?;
    if !lfg_reward_profile_enabled() {
        return no_values();
    }
    let tier = severity.wrapping_sub(1) as u8;
    if tier > 2 {
        return no_values();
    }
    let Some(reward) = lfg_tooltip_reward(state, dungeon_id, reward_index, Some(tier)) else {
        return no_values();
    };
    publish_lfg_tooltip_reward(state, reward)
}

fn publish_lfg_tooltip_reward(
    state: &mut LuaState,
    reward: crate::lua_api::state::LfgTooltipReward,
) -> LuaResult<u32> {
    let tooltip = if reward.is_currency {
        let Ok(currency_id) = i32::try_from(reward.reward_id) else {
            return no_values();
        };
        let Some(currency) =
            crate::lua_api::globals::currency_data::get_currency_by_id(currency_id)
        else {
            return no_values();
        };
        crate::lua_api::globals::missing_surface::tooltip_info::tooltip_for_currency(
            state,
            currency,
            Some(reward.quantity),
        )
    } else {
        // Native item-quantity effects are UNKNOWN; the shared sim item builder has no
        // quantity input.
        let Some(item) = crate::lua_api::methods::borrow_state(state)
            .ok()
            .and_then(|sim| sim.item_info(reward.reward_id).cloned())
        else {
            return no_values();
        };
        tooltip_for_item_context(state, reward.reward_id, Some(&item))
    };
    state.push(tooltip);
    Ok(1)
}

fn get_possession(state: &mut LuaState) -> LuaResult<u32> {
    let slot = tooltip_getter_args::signed(state, 1, POSSESSION_USAGE)?;
    let Some(slot_index) = slot.checked_sub(1) else {
        return no_values();
    };
    // INFERRED for Forever: its pinned docs declare GetPossession at line 694.
    if slot_index != 0 {
        return no_values();
    }
    let Some(spell_id) = first_possession_spell_id(state)? else {
        return no_values();
    };
    if !crate::spell_lookup::spell_exists(spell_id) {
        return no_values();
    }
    let tooltip = tooltip_for_button_spell(state, spell_id);
    state.push(tooltip);
    Ok(1)
}

fn publish_quest_log_special_item(state: &mut LuaState) -> LuaResult<u32> {
    // Retail TooltipInfoDocumentation.lua:817; host inputs separate quest-ID
    // context, cache IDs and the selected object because native writers are unknown.
    // INFERRED for Forever: its declared getter shape can use these supplied records.
    let quest_index = tooltip_getter_args::signed(state, 1, QUEST_SPECIAL_USAGE)?;
    if !ACTIVE.shares_retail_12_api() {
        return no_values();
    }
    let Some((quest_id, is_not_ready)) = quest_cache_lookup_for_index(state, quest_index) else {
        return publish_supplied_quest_special_item(state, quest_index);
    };
    if is_not_ready {
        borrow_state_mut(state)?
            .quest_log_entries
            .quest_special_item_inputs
            .save_quest_record_callback(quest_id);
        // INFERRED (R88u.u3/u4): no TooltipData is returned before record readiness.
        return no_values();
    }
    publish_ready_quest_special_item(state, quest_id)
}

fn publish_supplied_quest_special_item(state: &mut LuaState, quest_index: i32) -> LuaResult<u32> {
    use crate::c_api::c_quest_log::{QuestLogIndexKind, classify_quest_log_index};
    let item = {
        let sim = borrow_state(state)?;
        let log = &sim.quest_log_entries;
        if !matches!(
            classify_quest_log_index(log, quest_index),
            Some(QuestLogIndexKind::Quest(_))
        ) {
            return no_values();
        }
        let Some(&id) = log
            .quest_special_item_inputs
            .special_item_ids_by_log_index
            .get(&quest_index)
        else {
            return no_values();
        };
        find_owned_quest_item(&sim, id)
    };
    let Some(item) = item else {
        return no_values();
    };
    publish_owned_quest_item(state, item)
}

fn publish_ready_quest_special_item(state: &mut LuaState, quest_id: i32) -> LuaResult<u32> {
    let Some(selected_object) = find_quest_special_item_object(state, quest_id) else {
        return no_values();
    };
    publish_owned_quest_item(state, selected_object)
}

fn publish_owned_quest_item(
    state: &mut LuaState,
    selected_object: crate::c_api::quest_special_item::QuestSpecialItemObject,
) -> LuaResult<u32> {
    let guid = item_guid_for_bag_slot(
        selected_object.bag,
        selected_object.slot,
        selected_object.item_id,
    );
    let Some((item_id, item)) = item_for_owned_guid(state, &guid) else {
        return no_values();
    };
    let data = tooltip_for_item_context(state, item_id, Some(item));
    name_by_guid(state, data, &guid);
    state.push(data);
    Ok(1)
}

fn get_recipe_rank_info(state: &mut LuaState) -> LuaResult<u32> {
    let recipe_id = tooltip_getter_args::signed(state, 1, RECIPE_RANK_USAGE)?;
    let rank = tooltip_getter_args::signed(state, 2, RECIPE_RANK_USAGE)?;
    // INFERRED for Forever: its declared getter shape can use the supplied cache.
    if !ACTIVE.shares_retail_12_api() {
        return no_values();
    }
    let Some(data) =
        crate::lua_api::globals::missing_surface::tooltip_info::build_recipe_rank_info(
            state, recipe_id, rank,
        )?
    else {
        return no_values();
    };
    state.push(data);
    Ok(1)
}

fn get_runeforge_result_item(state: &mut LuaState) -> LuaResult<u32> {
    let guid = tooltip_getter_args::round7_guid(state, 1, RUNEFORGE_USAGE)?;
    let level = tooltip_getter_args::signed(state, 2, RUNEFORGE_USAGE)?;
    if has_unsupported_runeforge_customization(state)? {
        return no_values();
    }
    let Some((item_id, item)) = item_for_owned_guid(state, &guid) else {
        return no_values();
    };
    let Some(data) = build_runeforge_result_data(state, &guid, item_id, item, level) else {
        return no_values();
    };
    state.push(data);
    Ok(1)
}

fn build_runeforge_result_data(
    state: &mut LuaState,
    guid: &str,
    item_id: u32,
    item: &ItemInfo,
    level: i32,
) -> Option<Val> {
    let mut displayed_item = item.clone();
    if level != 0 {
        // The shared builder stores a u16 item level. Do not invent conversion
        // behavior for native int32 values that this representation cannot hold.
        displayed_item.item_level = u16::try_from(level).ok()?;
    }
    let data = tooltip_for_item_context(state, item_id, Some(&displayed_item));
    name_by_guid(state, data, guid);
    if level != 0 {
        table_set(state, data, "overrideItemLevel", Val::Num(f64::from(level)));
    }
    Some(data)
}

fn get_slotted_keystone(state: &mut LuaState) -> LuaResult<u32> {
    if !ACTIVE.uses_retail_model() {
        return no_values();
    }
    let Some((guid, selected_item_id, input)) = selected_keystone(state)? else {
        return no_values();
    };
    let Some((item_id, item)) = selected_keystone_item(state, &guid, selected_item_id) else {
        return no_values();
    };
    let tooltip = tooltip_for_item_context(state, item_id, Some(&item));
    append_selected_keystone_rows(state, tooltip, item_id, &item, input)?;
    name_by_guid(state, tooltip, &guid);
    state.push(tooltip);
    Ok(1)
}

// VERIFIED R88h234: chat supplies level, affixes and resilience directly. It
// does not use the selected receptacle's modifiers or its owner-derived floor.
pub(crate) fn append_linked_keystone_rows(
    state: &mut LuaState,
    tooltip: Val,
    item: &ItemInfo,
    link: &KeystoneLink,
) -> LuaResult<()> {
    if !keystone_item_matches(item) {
        return Ok(());
    }
    let saved_top = state.top;
    state.push(tooltip);
    let result = compose_linked_keystone_rows(state, tooltip, link);
    state.top = saved_top;
    result
}

fn compose_linked_keystone_rows(
    state: &mut LuaState,
    tooltip: Val,
    link: &KeystoneLink,
) -> LuaResult<()> {
    let Some(plan) = build_linked_keystone_plan(state, link)? else {
        return Ok(());
    };
    // INFERRED: replace the modeled item header but retain its metadata and footer.
    replace_linked_keystone_header(state, tooltip, &plan);
    if let Some(text) = plan.resilient_level.as_deref()
        && let Some(color) = named_color(state, "NORMAL_FONT_COLOR")
    {
        append_keystone_row(state, tooltip, text, color, None);
    }
    append_keystone_affix_rows(state, tooltip, &plan, |id| {
        i32::try_from(id)
            .ok()
            .and_then(super::c_mythic_plus::affix_name)
    })
}

#[cfg(all(test, modern_retail_api))]
mod tests {
    use crate::lua_api::state_types::{AzeriteEssenceInfo, AzeriteEssenceMilestoneInfo};

    #[test]
    fn populated_azerite_selection_misses_without_rank_spell_data() {
        let env = crate::lua_api::WowLuaEnv::new().unwrap();
        {
            let mut sim = env.state().borrow_mut();
            sim.azerite_essence.essences.insert(
                241,
                AzeriteEssenceInfo {
                    id: 241,
                    name: "Round Seven Essence".to_string(),
                    rank: 3,
                    icon: 1,
                    unlocked: true,
                    valid: true,
                    access_rank: 3,
                    has_never_activated: false,
                },
            );
            sim.azerite_essence
                .milestones
                .push(AzeriteEssenceMilestoneInfo {
                    id: 1,
                    required_level: 1,
                    slot: Some(0),
                    unlocked: true,
                    can_unlock: false,
                    is_major_slot: true,
                    swirl_scale: 1.0,
                    requires_only_aura: false,
                    spell_id: 1,
                    rank: None,
                    active_essence_id: Some(241),
                });
        }
        env.exec(
            r#"
                assert(C_AzeriteEssence.GetEssenceInfo(241).rank == 3)
                assert(C_AzeriteEssence.GetMilestoneEssence(1) == 241)
                assert(select('#', C_TooltipInfo.GetAzeriteEssence(241)) == 0)
                assert(select('#', C_TooltipInfo.GetAzeriteEssenceSlot(0)) == 0)
            "#,
        )
        .unwrap();
    }
}
