//! What a recipe needs near or on the character, and its products by quality. See
//! `docs/specs/recipe-requirements.md`.

use crate::lua_api::globals::profession_data;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set, table_set_num,
};
use crate::lua_bridge::{FromStack, TableBuilder};
use crate::spell_requirements::tools;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// `Enum.RecipeRequirementType`.
const SPELL_FOCUS: f64 = 0.0;
const TOTEM: f64 = 1.0;

struct Requirement {
    name: &'static str,
    kind: f64,
    is_met: bool,
}

/// `C_TradeSkillUI.GetRecipeRequirements(recipeID)`: the spell focus, then the tools.
pub(super) fn requirements(state: &mut LuaState) -> LuaResult<u32> {
    let recipe_id = i32::from_stack(state, 1)?;
    let rows = requirements_of(state, recipe_id)?;
    let list = create_table(state);
    state.push(list);
    for (index, requirement) in rows.iter().enumerate() {
        let row = create_table(state);
        push_row(state, list, index, row);
        let name = create_string(state, requirement.name);
        table_set(state, row, "name", name);
        table_set(state, row, "type", Val::Num(requirement.kind));
        table_set(state, row, "met", Val::Bool(requirement.is_met));
    }
    Ok(1)
}

fn requirements_of(state: &LuaState, recipe_id: i32) -> LuaResult<Vec<Requirement>> {
    let Some(recipe) = profession_data::get_recipe(recipe_id) else {
        return Ok(Vec::new());
    };
    let sim = borrow_state(state)?;
    let focus = (!recipe.focus.is_empty()).then(|| Requirement {
        name: recipe.focus,
        kind: SPELL_FOCUS,
        is_met: sim.crafting.is_near_focus(recipe.focus),
    });
    let tools = tools(&sim, recipe_id as u32)
        .into_iter()
        .map(|need| Requirement {
            name: need.name,
            kind: TOTEM,
            is_met: need.is_met,
        });
    Ok(focus.into_iter().chain(tools).collect())
}

/// `C_TradeSkillUI.GetRecipeQualityItemIDs(recipeSpellID)`: nil without quality tiers.
pub(super) fn quality_item_ids(state: &mut LuaState) -> LuaResult<u32> {
    let recipe = profession_data::get_recipe(i32::from_stack(state, 1)?);
    let items = recipe.map_or(&[][..], |recipe| &recipe.quality_items);
    if items.is_empty() {
        state.push(Val::Nil);
        return Ok(1);
    }
    let list = create_table(state);
    state.push(list);
    for (index, &item) in items.iter().enumerate() {
        push_row(state, list, index, Val::Num(f64::from(item)));
    }
    Ok(1)
}

fn push_row(state: &mut LuaState, list: Val, index: usize, value: Val) {
    if let Val::Table(list) = list {
        table_set_num(state, list, (index + 1) as f64, value);
    }
}

/// `A_Admin.SetSpellFocusNearby(name, near)`.
fn set_spell_focus_nearby(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let is_near = bool::from_stack(state, 2)?;
    let distant = &mut borrow_state_mut(state)?.crafting.distant_spell_focuses;
    if is_near {
        distant.remove(&name);
    } else {
        distant.insert(name);
    }
    Ok(0)
}

pub(crate) fn register_admin(b: TableBuilder) -> LuaResult<TableBuilder> {
    b.set_function("SetSpellFocusNearby", set_spell_focus_nearby)?
        .set_function("OpenTradeSkillFrom", super::open_trade_skill_from)
}
