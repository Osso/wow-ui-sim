use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::create_string;
use crate::lua_bridge::FromStack;
use crate::spell_description_resolver::resolve_spell_description;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_items::lua_api::globals::missing_surface::professions::professions_legacy_craft::CraftGlobal;
use sim_items::lua_api::globals::missing_surface::professions::professions_legacy_craft::LEGACY_CRAFT_ACTION_GLOBALS;
use sim_items::lua_api::globals::missing_surface::professions::professions_legacy_craft::LEGACY_CRAFT_FRAME_GLOBALS;
use sim_items::lua_api::globals::missing_surface::professions::professions_legacy_craft::get_craft_cooldown;
use sim_items::lua_api::globals::missing_surface::professions::professions_legacy_craft::get_craft_icon;
use sim_items::lua_api::globals::missing_surface::professions::professions_legacy_craft::get_craft_info;
use sim_items::lua_api::globals::missing_surface::professions::professions_legacy_craft::get_craft_item_link;
use sim_items::lua_api::globals::missing_surface::professions::professions_legacy_craft::get_craft_num_made;
use sim_items::lua_api::globals::missing_surface::professions::professions_legacy_craft::get_craft_num_reagents;
use sim_items::lua_api::globals::missing_surface::professions::professions_legacy_craft::get_craft_reagent_info;
use sim_items::lua_api::globals::missing_surface::professions::professions_legacy_craft::get_craft_reagent_item_link;
use sim_items::lua_api::globals::missing_surface::professions::professions_legacy_craft::get_craft_recipe_link;
use sim_items::lua_api::globals::missing_surface::professions::professions_legacy_craft::get_craft_spell_focus;
use sim_items::lua_api::globals::missing_surface::professions::professions_legacy_craft::get_num_crafts;
use sim_items::lua_api::globals::missing_surface::professions::professions_legacy_craft::legacy_craft_recipe;
use sim_items::lua_api::globals::missing_surface::professions::professions_legacy_craft::register_globals;

pub(super) fn register_legacy_craft_globals(state: &mut LuaState) -> LuaResult<()> {
    register_globals(state, LEGACY_CRAFT_FRAME_GLOBALS)?;
    register_globals(state, LEGACY_CRAFT_RECIPE_GLOBALS)?;
    register_globals(state, LEGACY_CRAFT_ACTION_GLOBALS)
}

const LEGACY_CRAFT_RECIPE_GLOBALS: &[CraftGlobal] = &[
    ("GetCraftCooldown", get_craft_cooldown),
    ("GetCraftDescription", get_craft_description),
    ("GetCraftIcon", get_craft_icon),
    ("GetCraftInfo", get_craft_info),
    ("GetCraftItemLink", get_craft_item_link),
    ("GetCraftNumMade", get_craft_num_made),
    ("GetCraftNumReagents", get_craft_num_reagents),
    ("GetCraftReagentInfo", get_craft_reagent_info),
    ("GetCraftReagentItemLink", get_craft_reagent_item_link),
    ("GetCraftRecipeLink", get_craft_recipe_link),
    ("GetCraftSpellFocus", get_craft_spell_focus),
    ("GetNumCrafts", get_num_crafts),
];

fn get_craft_description(state: &mut LuaState) -> LuaResult<u32> {
    let craft_index = i32::from_stack(state, 1)?;
    let spell_id =
        legacy_craft_recipe(craft_index).and_then(|recipe| u32::try_from(recipe.recipe_id).ok());
    let description = match spell_id {
        Some(spell_id) => resolve_spell_description(&*borrow_state(state)?, spell_id),
        None => String::new(),
    };

    let description = if description.is_empty() {
        Val::Nil
    } else {
        create_string(state, &description)
    };
    state.push(description);
    Ok(1)
}
