//! Craft globals of the Era and Anniversary `CraftFrame` (enchanting).
//!
//! Enchantments list without headers, so the expand and collapse globals have
//! nothing to change. Beast training is not modeled.

use super::classic_crafting;
use super::classic_profession_values::Global;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_items::lua_api::globals::real::classic_craft::UNUSED_BY_FRAME;
use sim_items::lua_api::globals::real::classic_craft::close_craft;
use sim_items::lua_api::globals::real::classic_craft::get_button_token;
use sim_items::lua_api::globals::real::classic_craft::get_craft_info;
use sim_items::lua_api::globals::real::classic_craft::get_craft_name;
use sim_items::lua_api::globals::real::classic_craft::get_description;
use sim_items::lua_api::globals::real::classic_craft::get_icon;
use sim_items::lua_api::globals::real::classic_craft::get_item_link;
use sim_items::lua_api::globals::real::classic_craft::get_num_crafts;
use sim_items::lua_api::globals::real::classic_craft::get_num_reagents;
use sim_items::lua_api::globals::real::classic_craft::get_pet_training_points;
use sim_items::lua_api::globals::real::classic_craft::get_reagent_info;
use sim_items::lua_api::globals::real::classic_craft::get_reagent_item_link;
use sim_items::lua_api::globals::real::classic_craft::get_selection_index;
use sim_items::lua_api::globals::real::classic_craft::get_skill_line;
use sim_items::lua_api::globals::real::classic_craft::get_spell_focus;
use sim_items::lua_api::globals::real::classic_craft::no_headers;
use sim_items::lua_api::globals::real::classic_craft::recipe_argument;
pub(crate) use sim_items::lua_api::globals::real::classic_craft::recipe_at;
use sim_items::lua_api::globals::real::classic_craft::select_craft;

const GLOBALS: &[Global] = &[
    ("GetNumCrafts", get_num_crafts),
    ("GetCraftInfo", get_craft_info),
    ("GetCraftName", get_craft_name),
    ("GetCraftButtonToken", get_button_token),
    ("GetCraftDisplaySkillLine", get_skill_line),
    ("GetCraftSelectionIndex", get_selection_index),
    ("SelectCraft", select_craft),
    ("GetCraftIcon", get_icon),
    ("GetCraftDescription", get_description),
    ("GetCraftNumReagents", get_num_reagents),
    ("GetCraftReagentInfo", get_reagent_info),
    ("GetCraftItemLink", get_item_link),
    ("GetCraftReagentItemLink", get_reagent_item_link),
    ("GetCraftSpellFocus", get_spell_focus),
    ("GetPetTrainingPoints", get_pet_training_points),
    ("DoCraft", do_craft),
    ("CloseCraft", close_craft),
    ("ExpandCraftSkillLine", no_headers),
    ("CollapseCraftSkillLine", no_headers),
];

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    for (name, function) in [GLOBALS, UNUSED_BY_FRAME].into_iter().flatten() {
        table_set_rust_fn_static(state, state.global, name, *function)?;
    }
    Ok(())
}

fn do_craft(state: &mut LuaState) -> LuaResult<u32> {
    if let Some(recipe) = recipe_argument(state)? {
        classic_crafting::craft(state, recipe, 1, "CRAFT_UPDATE")?;
    }
    Ok(0)
}
