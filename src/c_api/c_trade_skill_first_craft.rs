//! `C_TradeSkillUI.IsRecipeFirstCraft` (WM88, Retail 12.1.5 build 70688).

use crate::lua_api::globals::profession_data;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const USAGE: &str = "Usage: local result = C_TradeSkillUI.IsRecipeFirstCraft(recipeID)";

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !publishes_first_craft() {
        return Ok(());
    }
    let namespace = super::ensure_namespace(state, "C_TradeSkillUI")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "IsRecipeFirstCraft",
        is_recipe_first_craft,
    )
}

/// PTR 70493 ProfessionsRecipeSchematicForm.lua:661 consumes this API; same
/// contract as Retail WM88, INFERRED for PTR pending native evidence. Forever
/// 70707 documents it (TradeSkillUIDocumentation.lua:971-983) and the same
/// selected SchematicForm line calls it; Forever parity is INFERRED.
fn publishes_first_craft() -> bool {
    use crate::client_profile::{ACTIVE, ClientProfile};
    let modern_retail = matches!(ACTIVE, ClientProfile::Retail | ClientProfile::Ptr)
        && cfg!(feature = "retail-12-1-5");
    modern_retail || ACTIVE == ClientProfile::WowForever
}

/// EMULATED (WM88): the simulator has no SkillLineAbility, SpellEffect or
/// CraftingData export, so a catalog recipe stands for a resolved ability with
/// first-craft metadata. No ability relation is native false.
pub(crate) fn is_first_craft(
    crafting: &crate::lua_api::state_types::crafting::CraftingState,
    recipe_id: i32,
) -> bool {
    profession_data::get_recipe(recipe_id).is_some()
        && !crafting.completed_recipe_ids.contains(&recipe_id)
}

fn is_recipe_first_craft(state: &mut LuaState) -> LuaResult<u32> {
    let recipe_id =
        super::helpers::read_untainted_signed32_argument(state, 1, "IsRecipeFirstCraft", USAGE)?;
    let first = is_first_craft(
        &crate::lua_api::methods::borrow_state(state)?.crafting,
        recipe_id,
    );
    state.push(Val::Bool(first));
    Ok(1)
}
