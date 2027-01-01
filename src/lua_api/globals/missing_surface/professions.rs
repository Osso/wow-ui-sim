pub(crate) use sim_base::lua_api::globals::missing_surface::professions::abandon_profession_impl;
pub(crate) use sim_base::lua_api::globals::missing_surface::professions::publish_profession_change;
pub(super) use sim_items::lua_api::globals::missing_surface::professions::TRADE_SKILL_NAMESPACE;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_close_trade_skill;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_craft_recipe;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_get_all_profession_trade_skill_lines;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_get_all_recipe_ids;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_get_base_profession_info;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_get_categories;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_get_category_info;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_get_child_profession_info;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_get_child_profession_infos;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_get_crafting_order_count;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_get_dependent_reagents;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_get_num_recipes;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_get_num_trade_skills;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_get_profession_by_inventory_slot;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_get_profession_info_by_recipe_id;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_get_profession_inventory_slots;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_get_profession_skill_line_id;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_get_profession_slots;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_get_professions;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_get_recipe_info;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_get_recipe_item_link;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_get_recipe_num_reagents;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_get_recipe_output_item_data;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_get_recipe_reagent_info;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_get_recipe_reagent_item_link;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_get_recipe_schematic;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_get_trade_skill_display_name;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_get_trade_skill_list_link;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_get_trade_skill_texture;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_is_data_source_changing;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_is_npc_crafting;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_is_recipe_craftable;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_is_recipe_in_skill_line;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_is_runeforging;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_is_trade_skill_guild;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_is_trade_skill_guild_member;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_is_trade_skill_ready;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_open_trade_skill;
use sim_items::lua_api::globals::missing_surface::professions::c_trade_skill_ui_set_profession_child_skill_line_id;
use sim_items::lua_api::globals::missing_surface::professions::get_profession_info_global;
use sim_items::lua_api::globals::missing_surface::professions::get_professions_global;
pub(crate) use sim_items::lua_api::globals::missing_surface::professions::is_trade_skill_linked;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use sim_items::lua_api::globals::missing_surface::professions::recipe_info_for_ability;
pub(crate) use sim_items::lua_api::globals::missing_surface::professions::view_guild_recipes;
#[cfg(trade_skill_ui_api)]
pub(crate) mod concentration;
#[cfg(feature = "client-mists")]
#[path = "professions_legacy_craft.rs"]
mod professions_legacy_craft;
mod professions_registration;
mod professions_tracking;
#[path = "professions_recipe_needs.rs"]
mod recipe_needs;

use super::ensure_namespace;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::create_string;
use crate::lua_bridge::FromStack;
use crate::lua_bridge::table_set_rust_fn_static;
use crate::spell_description_resolver::resolve_spell_description;
#[cfg(feature = "client-mists")]
use professions_legacy_craft::register_legacy_craft_globals;
use professions_registration::{register_crafting_order_namespace, register_trade_skill_namespace};
use professions_tracking::{
    c_trade_skill_ui_get_recipes_tracked, c_trade_skill_ui_is_recipe_learned,
    c_trade_skill_ui_is_recipe_tracked, c_trade_skill_ui_set_recipe_tracked,
};
pub(crate) use recipe_needs::register_admin;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(super) fn register_profession_surface(state: &mut LuaState) -> LuaResult<()> {
    register_trade_skill_namespace(state)?;
    crate::c_api::c_trade_skill_filter::register(state)?;
    register_crafting_order_namespace(state)?;
    table_set_rust_fn_static(
        state,
        state.global,
        "GetProfessions",
        get_professions_global,
    )?;
    table_set_rust_fn_static(
        state,
        state.global,
        "GetProfessionInfo",
        get_profession_info_global,
    )?;
    table_set_rust_fn_static(state, state.global, "AbandonSkill", abandon_skill)?;
    register_window_globals(state)?;
    register_profile_trainer_globals(state)?;
    Ok(())
}

/// Globals of the TradeSkillFrame and CraftFrame that these clients still use.
fn register_window_globals(state: &mut LuaState) -> LuaResult<()> {
    #[cfg(feature = "client-mists")]
    register_legacy_craft_globals(state)?;
    #[cfg(any(
        feature = "client-wrath",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    {
        crate::lua_api::globals::real::classic_trade_skill::register(state)?;
        crate::lua_api::globals::real::classic_trainer::register(state)?;
    }
    #[cfg(any(feature = "client-era", feature = "client-anniversary"))]
    crate::lua_api::globals::real::classic_craft::register(state)?;
    let _ = state;
    Ok(())
}

fn register_profile_trainer_globals(state: &mut LuaState) -> LuaResult<()> {
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        crate::lua_api::globals::real::trainer_services::register_legacy_globals(state)?;
    }
    #[cfg(ptr_forever_api)]
    {
        let namespace = ensure_namespace(state, "C_Trainer")?;
        crate::c_api::trainer_service::register_trainer_namespace(state, namespace)?;
    }
    Ok(())
}

fn abandon_skill(state: &mut LuaState) -> LuaResult<u32> {
    let argument = i32::from_stack(state, 1)?;
    if let Some(skill_line_id) = abandoned_line(state, argument)? {
        abandon_profession_impl(state, skill_line_id);
        publish_profession_change(state);
    }
    Ok(0)
}

/// The skill window passes a row of its list (`wrath/FrameXML/StaticPopup.lua:2179`,
/// `Classic/GameDialogDefs.lua:1335`).
#[cfg(any(feature = "client-wrath", vanilla_client_api))]
fn abandoned_line(state: &LuaState, row: i32) -> LuaResult<Option<i32>> {
    use crate::lua_api::globals::real::legacy_skills::profession_at;
    Ok(profession_at(&*borrow_state(state)?, row))
}

/// The professions page passes the skill line.
#[cfg(not(any(feature = "client-wrath", vanilla_client_api)))]
fn abandoned_line(_state: &LuaState, skill_line_id: i32) -> LuaResult<Option<i32>> {
    Ok(Some(skill_line_id))
}

fn c_trade_skill_ui_get_recipe_description(state: &mut LuaState) -> LuaResult<u32> {
    let recipe_id = i32::from_stack(state, 1)?;
    let description = match u32::try_from(recipe_id) {
        Ok(spell_id) => resolve_spell_description(&*borrow_state(state)?, spell_id),
        Err(_) => String::new(),
    };
    let description = create_string(state, &description);
    state.push(description);
    Ok(1)
}
