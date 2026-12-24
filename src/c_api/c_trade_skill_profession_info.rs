//! Retail and Forever profession catalog queries.
//!
//! Retail `TradeSkillUIDocumentation.lua:473-486` and Forever :488-501 declare one non-nil
//! `ProfessionInfo` return. The Camelot professions book reads it for each rank
//! bar (Blizzard_ProfessionsBook/Camelot/Blizzard_ProfessionsBook.lua:30). The row
//! comes from the shared profession catalogue; an unknown skill line yields the
//! catalogue's empty row (`professionID = 0`), INFERRED from the non-nil return.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::missing_surface::professions::profession_info_table;
use crate::lua_api::globals::profession_data;
use crate::lua_api::globals::profession_data::skill_lines::{SELECTS_CHILD_LINES, find_line};
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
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
fn open_recipe(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::globals::missing_surface::professions::open_trade_skill_for_skill_line;
    use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
    let id = i32::from_stack(state, 1)?;
    let Some(profession) = profession_data::get_profession_for_recipe(id) else {
        return Ok(0);
    };
    let skill_line = profession.skill_line_id;
    if borrow_state(state)?
        .crafting
        .unlearned_profession_ids
        .contains(&skill_line)
    {
        return Ok(0);
    }
    if open_trade_skill_for_skill_line(state, skill_line)? {
        let line = opened_recipe_line(id).unwrap_or(skill_line);
        dispatch_event_now(
            state,
            "OPEN_RECIPE_RESPONSE",
            &[id, skill_line, line].map(|number| Val::Num(f64::from(number))),
        )?;
    }
    Ok(0)
}

/// The line that the window must select for the recipe. INFERRED: Forever keeps the profession,
/// because its window opens with the profession.
fn opened_recipe_line(recipe_id: i32) -> Option<i32> {
    let line = profession_data::get_line_for_recipe(recipe_id)?;
    SELECTS_CHILD_LINES.then_some(line.id)
}

fn skill_line_for_gear(state: &mut LuaState) -> LuaResult<u32> {
    let value = crate::lua_bridge::stack_val(state, 1);
    let item_id = super::item_spell::parse_item_id_key(state, value);
    let sim = borrow_state(state)?;
    let skill_line = item_id
        .and_then(|id| sim.item_info(id))
        .and_then(profession_gear_skill_line);
    drop(sim);
    state.push(skill_line.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}

fn profession_gear_skill_line(item: &crate::items::ItemInfo) -> Option<u32> {
    const PROFESSION_ITEM_CLASS: u8 = 19;
    if item.item_class != Some(PROFESSION_ITEM_CLASS) {
        return None;
    }
    // INFERRED: the 14 named gear subclasses match the Profession rows
    // beginning at row 2 (Blacksmithing); row 1 is First Aid.
    let row_id = u32::from(item.item_subclass?) + 2;
    sim_data::profession_rows::PROFESSION_ROWS
        .iter()
        .find(|row| row.0 == row_id)
        .map(|row| row.1)
}
