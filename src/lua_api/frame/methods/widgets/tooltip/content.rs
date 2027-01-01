//! Tooltip content population methods.

use super::super::shared::opt_string;
use crate::c_api::c_tooltip_info_equipment_set::equipment_set_tooltip;
use crate::c_api::c_tooltip_info_hyperlink::parse::{HyperlinkRequest, parse};
use crate::c_api::merchant_repair::{bag_repair_quote, equipped_repair_quote};
use crate::client_profile::ACTIVE;
use crate::lua_api::globals::missing_surface::tooltip_info::tooltip_for_button_spell;
use crate::lua_api::globals::missing_surface::tooltip_info::trade_skill_item_tooltip;
use crate::lua_api::methods::create_string;
use crate::lua_api::methods::frame_id_from_stack;
use crate::lua_api::methods::val_to_string;
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::content::advance_secondary_compare_item;
use sim_frames::lua_api::frame::methods::widgets::tooltip::content::apply_carried_item;
use sim_frames::lua_api::frame::methods::widgets::tooltip::content::apply_spell_then_show;
use sim_frames::lua_api::frame::methods::widgets::tooltip::content::apply_then_show;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::content::apply_tooltip_lines;
use sim_frames::lua_api::frame::methods::widgets::tooltip::content::apply_tooltip_table;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::content::c_tooltip_info_method;
use sim_frames::lua_api::frame::methods::widgets::tooltip::content::equipment_set_id;
#[cfg(not(any(feature = "client-era", feature = "client-anniversary")))]
use sim_frames::lua_api::frame::methods::widgets::tooltip::content::fill_from_method;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::content::fire_tooltip_script;
use sim_frames::lua_api::frame::methods::widgets::tooltip::content::original_repair_cost;
use sim_frames::lua_api::frame::methods::widgets::tooltip::content::populate_tooltip_from_method;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::content::reset_secondary_compare_item;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::content::run_script_then_show;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::content::set_achievement_by_id;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::content::set_action;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::content::set_backpack_token;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::content::set_companion_pet;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::content::set_currency_token;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::content::set_existing_socket_gem;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::content::set_glyph;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::content::set_heirloom_by_item_id;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::content::set_inbox_item;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::content::set_item_by_id;
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::content::set_item_tooltip;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::content::set_mount_by_spell_id;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::content::set_reforge_item;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::content::set_send_mail_item;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::content::set_shapeshift;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::content::set_socket_gem;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::content::set_socketed_item;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::content::set_spell_by_id;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::content::set_talent;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::content::set_toy_by_item_id;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::content::set_trade_player_item;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::content::set_trade_target_item;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::content::set_unit_aura;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::content::set_unit_aura_by_aura_instance_id;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::content::set_unit_buff;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::content::set_unit_buff_by_aura_instance_id;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::content::set_unit_debuff;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::content::set_unit_debuff_by_aura_instance_id;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::content::set_wrath_equipment_set;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::content::show_payload;
#[cfg(not(any(feature = "client-era", feature = "client-anniversary")))]
use sim_frames::lua_api::frame::methods::widgets::tooltip::content::shown_book_spell;
use sim_frames::lua_api::frame::methods::widgets::tooltip::content::wrath_spell_lines;

pub(super) fn set_wrath_spell(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let record = crate::lua_api::globals::real::wrath_spell_slots::find_numeric_spell_slot(
        state, 2, "SetSpell",
    )?;
    if let Some(record) = record {
        let spell_id = record.spell_id;
        let lines = wrath_spell_lines(state, record)?;
        apply_tooltip_lines(state, tooltip_id, lines, Some(spell_id), true)?;
    }
    state.push(Val::Nil);
    Ok(1)
}

/// The content script of a link; the other links have none.
pub(super) fn link_script(request: &HyperlinkRequest) -> Option<&'static str> {
    match request {
        HyperlinkRequest::Item(_) => Some("OnTooltipSetItem"),
        HyperlinkRequest::Spell(_) => Some("OnTooltipSetSpell"),
        _ => None,
    }
}

pub(super) fn set_hyperlink(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    if ACTIVE.follows_mists_tooltip_rules() {
        return super::native_setters::set_hyperlink(state, tooltip_id);
    }
    let Some(link) = opt_string(state, 2) else {
        return Ok(0);
    };
    let request = parse(&link, None, None, false, 0);
    let spell_id = match &request {
        Some(HyperlinkRequest::Spell(spell)) => Some(spell.spell_id),
        _ => None,
    };
    let args = [
        create_string(state, &link),
        stack_val(state, 3),
        stack_val(state, 4),
        stack_val(state, 5),
    ];
    let has_lines =
        populate_tooltip_from_method(state, tooltip_id, "GetHyperlink", &args, spell_id)?;
    if has_lines && let Some(script) = request.as_ref().and_then(link_script) {
        fire_tooltip_script(state, tooltip_id, script);
    }
    Ok(0)
}

pub(super) fn set_bag_item(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let args = [stack_val(state, 2), stack_val(state, 3)];
    let script = Some("OnTooltipSetItem");
    apply_carried_item(state, tooltip_id, "GetBagItem", &args, script)?;
    let cost = match args {
        [Val::Num(bag), Val::Num(slot)] => original_repair_cost(state, |sim| {
            bag_repair_quote(sim, (bag as i32, slot as i32))
        })?,
        _ => Val::Nil,
    };
    state.push(Val::Bool(false));
    state.push(cost);
    Ok(2)
}

pub(super) fn set_inventory_item(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let args = [stack_val(state, 2), stack_val(state, 3)];
    // The other clients have no evidence for an item script on this setter.
    let has_lines = apply_carried_item(state, tooltip_id, "GetInventoryItem", &args, None)?;
    state.push(Val::Bool(has_lines));
    if ACTIVE.shares_retail_12_api() {
        return Ok(1);
    }
    let [unit, slot] = args;
    let is_player = val_to_string(state, unit).as_deref() == Some("player");
    let cost = match slot {
        Val::Num(slot) if is_player => {
            original_repair_cost(state, |sim| equipped_repair_quote(sim, slot as i32))?
        }
        _ => Val::Nil,
    };
    // hasItem, hasCooldown, repairCost
    state.push(Val::Bool(false));
    state.push(cost);
    Ok(3)
}

#[cfg(not(any(feature = "client-era", feature = "client-anniversary")))]
pub(super) fn set_spell_book_item(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    #[cfg(feature = "client-mists")]
    if crate::lua_api::globals::real::pet_spell_book::is_pet_book(state, 3) {
        return super::profession::set_pet_spell(state, tooltip_id);
    }
    let slot = stack_val(state, 2);
    let book_type = stack_val(state, 3);
    let spell = shown_book_spell(state, slot)?;
    let args = [slot, book_type];
    let has_lines = fill_from_method(state, tooltip_id, "GetSpellBookItem", &args, spell)?;
    if has_lines {
        run_script_then_show(state, tooltip_id, spell.map(|_| "OnTooltipSetSpell"))?;
    }
    state.push(Val::Bool(has_lines));
    Ok(1)
}

/// As `replace_with_spell_then_show`, with the rows of a button.
pub(super) fn replace_with_button_spell_then_show(
    state: &mut LuaState,
    tooltip_id: u64,
    spell_id: u32,
) -> LuaResult<bool> {
    if !crate::spell_lookup::spell_exists(spell_id) {
        return Ok(false);
    }
    let tooltip = tooltip_for_button_spell(state, spell_id);
    apply_spell_then_show(state, tooltip_id, tooltip, spell_id)
}

/// Mists `Cata/PaperDollFrame.lua:3428` passes the set ID. The method also takes the
/// set name; an unknown set keeps the old content (Mists 5.5.4, clean room answer 195).
pub(super) fn set_equipment_set(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let Some(set_id) = equipment_set_id(state, stack_val(state, 2))? else {
        return Ok(0);
    };
    if let Some(tooltip) = equipment_set_tooltip(state, set_id)? {
        let script = "OnTooltipSetEquipmentSet";
        apply_then_show(state, tooltip_id, tooltip, None, script)?;
    }
    Ok(0)
}

pub(super) fn set_trade_skill_item(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let recipe_id = i32::from_stack(state, 2)?;
    let reagent_index = Option::<i32>::from_stack(state, 3)?;
    let tooltip = trade_skill_item_tooltip(state, recipe_id, reagent_index)?;
    let args = [stack_val(state, 2), stack_val(state, 3)];
    super::shown_item::stamp_link(state, tooltip, "GetTradeSkillItem", &args)?;
    let has_lines = apply_tooltip_table(state, tooltip_id, tooltip, None)?;
    if has_lines {
        run_script_then_show(state, tooltip_id, Some("OnTooltipSetItem"))?;
    }
    Ok(0)
}
