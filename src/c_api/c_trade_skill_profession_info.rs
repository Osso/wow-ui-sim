//! Retail and Forever profession catalog queries.
//!
//! Retail `TradeSkillUIDocumentation.lua:473-486` and Forever :488-501 declare one non-nil
//! `ProfessionInfo` return. The Camelot professions book reads it for each rank
//! bar (Blizzard_ProfessionsBook/Camelot/Blizzard_ProfessionsBook.lua:30). The row
//! comes from the shared profession catalogue; an unknown skill line yields the
//! catalogue's empty row (`professionID = 0`), INFERRED from the non-nil return.

use crate::client_profile::ACTIVE;
use crate::lua_api::globals::missing_surface::professions::{
    ensure_professions_frame_loaded, opened_line, profession_info_table, show_professions_frame,
};
use crate::lua_api::globals::profession_data::skill_lines::find_line;
use crate::lua_api::globals::profession_data::{self, ProfessionInfo};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state_types::crafting::{CraftingState, DataSourceChange};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !ACTIVE.shares_retail_12_api() {
        return Ok(());
    }
    let namespace = super::ensure_namespace(state, "C_TradeSkillUI")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetProfessionInfoBySkillLineID",
        profession_info_by_skill_line_id,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "IsRecipeProfessionLearned",
        profession_learned_for_recipe,
    )?;
    // Retail TradeSkillUIDocumentation.lua:843; Forever:858–870.
    table_set_rust_fn_static(state, namespace, "GetSkillLineForGear", skill_line_for_gear)?;
    table_set_rust_fn_static(state, namespace, "OpenRecipe", open_recipe)?;
    Ok(())
}

fn profession_info_by_skill_line_id(state: &mut LuaState) -> LuaResult<u32> {
    let skill_line_id = i32::from_stack(state, 1)?;
    let table = profession_info_table(state, find_line(skill_line_id));
    state.push(table);
    Ok(1)
}

fn profession_learned_for_recipe(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let learned = {
        let sim = borrow_state(state)?;
        profession_data::get_profession_for_recipe(id).is_some_and(|profession| {
            !sim.crafting
                .unlearned_profession_ids
                .contains(&profession.skill_line_id)
        })
    };
    state.push(Val::Bool(learned));
    Ok(1)
}

// Retail TradeSkillUIDocumentation.lua:1073,1242: the original frame listens
// for the recipe response and selects its own schematic.
// VERIFIED (clean-room answer 230, Q1, Retail): a recipe without both lines sends no event, and a
// recipe of the open profession sends only the response.
fn open_recipe(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let lines = profession_data::opened_recipe_lines(id);
    let base = profession_data::get_profession_for_recipe(id);
    let (Some((profession, expansion)), Some(base)) = (lines, base) else {
        return Ok(0);
    };
    let open = {
        let crafting = &borrow_state(state)?.crafting;
        if crafting
            .unlearned_profession_ids
            .contains(&base.skill_line_id)
        {
            return Ok(0);
        }
        crafting.active_base_profession_id == Some(base.skill_line_id)
    };
    if !open {
        switch_data_source(state, base)?;
    }
    let arguments = [id, profession, expansion].map(|number| Val::Num(f64::from(number)));
    dispatch_event_now(state, "OPEN_RECIPE_RESPONSE", &arguments)?;
    Ok(0)
}

/// Open another profession for a recipe. The base changes in the call and `TRADE_SKILL_SHOW` goes
/// out; `advance_data_source_change` changes the child line on a later tick. The original window
/// keeps the response until the list update (Blizzard_ProfessionsFrame.lua, "Defer handling").
/// VERIFIED for a window open on another profession (clean-room answer 230, Q1, Retail).
/// INFERRED: the same for a closed window, and on PTR and Forever.
fn switch_data_source(state: &mut LuaState, base: &ProfessionInfo) -> LuaResult<()> {
    {
        let mut sim = borrow_state_mut(state)?;
        if ACTIVE.uses_retail_model() {
            sim.recipe_rank_tooltip_cache.clear();
        }
        // VERIFIED (clean-room answer 231, Q1): with no profession open there is no child line.
        if sim.crafting.active_base_profession_id.is_none() {
            sim.crafting.selected_profession_id = Some(0);
        }
        sim.crafting.data_source_change = Some(DataSourceChange {
            from: sim.crafting.listed_profession_id(),
            announced: false,
        });
        sim.crafting.active_base_profession_id = Some(base.skill_line_id);
    }
    ensure_professions_frame_loaded(state);
    show_professions_frame(state);
    fire_named_event_state(state, "TRADE_SKILL_SHOW", &[]);
    Ok(())
}

/// One step of a pending change for each tick (clean-room answer 230, Q1): first
/// `..._CHANGING`; then the new child line, `..._CHANGED` and the list update.
/// INFERRED: the next frame and the later client tick are two OnUpdate passes.
pub(crate) fn advance_data_source_change(state: &mut LuaState) -> LuaResult<()> {
    let Some(change) = borrow_state(state)?.crafting.data_source_change else {
        return Ok(());
    };
    if change.announced {
        select_opened_line(&mut borrow_state_mut(state)?.crafting);
        fire_named_event_state(state, "TRADE_SKILL_DATA_SOURCE_CHANGED", &[]);
        fire_named_event_state(state, "TRADE_SKILL_LIST_UPDATE", &[]);
        return Ok(());
    }
    borrow_state_mut(state)?.crafting.data_source_change = Some(DataSourceChange {
        announced: true,
        ..change
    });
    fire_named_event_state(state, "TRADE_SKILL_DATA_SOURCE_CHANGING", &[]);
    Ok(())
}

/// VERIFIED on Retail (clean-room answer 231, Q4): the counter goes up after `..._CHANGING` and
/// before the handlers of `..._CHANGED`.
fn select_opened_line(crafting: &mut CraftingState) {
    crafting.data_source_change = None;
    crafting.source_counter += 1;
    let base = crafting.active_base_profession_id;
    if let Some(base) = base.and_then(profession_data::get_profession) {
        crafting.selected_profession_id = Some(opened_line(crafting, base));
    }
}

/// VERIFIED on Retail and Forever (clean-room answer 271): the class and subclass of the item select
/// the line, and the player needs a skill value above 0 in it. Without a line the result is one nil.
/// An ItemLocation, nil, a boolean or no argument is an argument error. PTR: INFERRED.
fn skill_line_for_gear(state: &mut LuaState) -> LuaResult<u32> {
    const API: &str = "C_TradeSkillUI.GetSkillLineForGear";
    const USAGE: &str = "Usage: local skillLineID = C_TradeSkillUI.GetSkillLineForGear(itemInfo)";
    let value = super::tooltip_getter_args::allowed_when_untainted(state, 1, API)?;
    if !matches!(value, Val::Num(_) | Val::Str(_)) {
        return Err(super::helpers::bad_argument(
            1,
            "GetSkillLineForGear",
            USAGE,
        ));
    }
    let item_id = super::item_spell::parse_item_id_key(state, value);
    let sim = borrow_state(state)?;
    let skill_line = item_id
        .and_then(|id| sim.item_info(id))
        .and_then(profession_gear_skill_line)
        .filter(|&line| super::c_prof_specs_reminders::is_learned(&sim, line));
    drop(sim);
    state.push(skill_line.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}

fn profession_gear_skill_line(item: &crate::items::ItemInfo) -> Option<u32> {
    const PROFESSION_ITEM_CLASS: u8 = 19;
    if item.item_class != Some(PROFESSION_ITEM_CLASS) {
        return None;
    }
    // VERIFIED (clean-room answer 271): subclasses 0-13 are the Profession rows from row 2
    // (Blacksmithing). Row 1, First Aid, never matches. Forever has no rows for subclasses 11-13;
    // it also has no item of this class.
    let row_id = u32::from(item.item_subclass?) + 2;
    sim_data::profession_rows::PROFESSION_ROWS
        .iter()
        .find(|row| row.0 == row_id)
        .map(|row| row.1)
}
