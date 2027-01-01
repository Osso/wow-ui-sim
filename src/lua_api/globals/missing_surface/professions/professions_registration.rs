use sim_items::lua_api::globals::missing_surface::professions::professions_registration::NamespaceMethod;
use sim_items::lua_api::globals::missing_surface::professions::professions_registration::VANILLA_TRADE_SKILL_METHODS;
pub(super) use sim_items::lua_api::globals::missing_surface::professions::professions_registration::register_crafting_order_namespace;
use sim_items::lua_api::globals::missing_surface::professions::professions_registration::register_namespace_methods;
use sim_items::lua_api::globals::missing_surface::professions::professions_registration::stub_empty_table;
use sim_items::lua_api::globals::missing_surface::professions::professions_registration::stub_false;
use sim_items::lua_api::globals::missing_surface::professions::professions_registration::stub_nil;
use sim_items::lua_api::globals::missing_surface::professions::professions_registration::stub_true;
use sim_items::lua_api::globals::missing_surface::professions::professions_registration::stub_zero;
use super::TRADE_SKILL_NAMESPACE;
use super::c_trade_skill_ui_close_trade_skill;
use super::c_trade_skill_ui_craft_recipe;
use super::c_trade_skill_ui_get_all_profession_trade_skill_lines;
use super::c_trade_skill_ui_get_all_recipe_ids;
use super::c_trade_skill_ui_get_base_profession_info;
use super::c_trade_skill_ui_get_categories;
use super::c_trade_skill_ui_get_category_info;
use super::c_trade_skill_ui_get_child_profession_info;
use super::c_trade_skill_ui_get_child_profession_infos;
use super::c_trade_skill_ui_get_crafting_order_count;
use super::c_trade_skill_ui_get_dependent_reagents;
use super::c_trade_skill_ui_get_num_recipes;
use super::c_trade_skill_ui_get_num_trade_skills;
use super::c_trade_skill_ui_get_profession_by_inventory_slot;
use super::c_trade_skill_ui_get_profession_info_by_recipe_id;
use super::c_trade_skill_ui_get_profession_inventory_slots;
use super::c_trade_skill_ui_get_profession_skill_line_id;
use super::c_trade_skill_ui_get_profession_slots;
use super::c_trade_skill_ui_get_professions;
use super::c_trade_skill_ui_get_recipe_description;
use super::c_trade_skill_ui_get_recipe_info;
use super::c_trade_skill_ui_get_recipe_item_link;
use super::c_trade_skill_ui_get_recipe_num_reagents;
use super::c_trade_skill_ui_get_recipe_output_item_data;
use super::c_trade_skill_ui_get_recipe_reagent_info;
use super::c_trade_skill_ui_get_recipe_reagent_item_link;
use super::c_trade_skill_ui_get_recipe_schematic;
use super::c_trade_skill_ui_get_recipes_tracked;
use super::c_trade_skill_ui_get_trade_skill_display_name;
use super::c_trade_skill_ui_get_trade_skill_list_link;
use super::c_trade_skill_ui_get_trade_skill_texture;
use super::c_trade_skill_ui_is_data_source_changing;
use super::c_trade_skill_ui_is_npc_crafting;
use super::c_trade_skill_ui_is_recipe_craftable;
use super::c_trade_skill_ui_is_recipe_in_skill_line;
use super::c_trade_skill_ui_is_recipe_learned;
use super::c_trade_skill_ui_is_recipe_tracked;
use super::c_trade_skill_ui_is_runeforging;
use super::c_trade_skill_ui_is_trade_skill_guild;
use super::c_trade_skill_ui_is_trade_skill_guild_member;
use super::c_trade_skill_ui_is_trade_skill_ready;
use super::c_trade_skill_ui_open_trade_skill;
use super::c_trade_skill_ui_set_profession_child_skill_line_id;
use super::c_trade_skill_ui_set_recipe_tracked;
use super::ensure_namespace;
use super::is_trade_skill_linked;
use super::recipe_needs;
use rilua::vm::state::LuaState;
use rilua::LuaResult;

const TRADE_SKILL_METHODS: &[NamespaceMethod] = &[
    (
        "GetAllProfessionTradeSkillLines",
        c_trade_skill_ui_get_all_profession_trade_skill_lines,
    ),
    ("GetAllRecipeIDs", c_trade_skill_ui_get_all_recipe_ids),
    (
        "GetBaseProfessionInfo",
        c_trade_skill_ui_get_base_profession_info,
    ),
    ("GetCategoryInfo", c_trade_skill_ui_get_category_info),
    (
        "GetChildProfessionInfo",
        c_trade_skill_ui_get_child_profession_info,
    ),
    (
        "GetChildProfessionInfos",
        c_trade_skill_ui_get_child_profession_infos,
    ),
    #[cfg(trade_skill_ui_api)]
    (
        "GetConcentrationCurrencyID",
        super::concentration::currency_id,
    ),
    (
        "GetCraftingOrderCount",
        c_trade_skill_ui_get_crafting_order_count,
    ),
    (
        "GetDependentReagents",
        c_trade_skill_ui_get_dependent_reagents,
    ),
    (
        "GetCraftableCount",
        crate::c_api::crafting_plan::get_craftable_count,
    ),
    ("GetRecraftRemovalWarnings", stub_empty_table),
    ("GetRemainingRecasts", stub_zero),
    ("IsRecraftItemEquipped", stub_false),
    ("RecraftLimitCategoryValid", stub_true),
    ("CanStoreEnchantInItem", stub_false),
    ("CanTradeSkillListLink", stub_false),
    ("GetCategories", c_trade_skill_ui_get_categories),
    (
        "GetProfessionInfoByRecipeID",
        c_trade_skill_ui_get_profession_info_by_recipe_id,
    ),
    (
        "GetProfessionByInventorySlot",
        c_trade_skill_ui_get_profession_by_inventory_slot,
    ),
    (
        "GetProfessionInventorySlots",
        c_trade_skill_ui_get_profession_inventory_slots,
    ),
    (
        "GetProfessionSkillLineID",
        c_trade_skill_ui_get_profession_skill_line_id,
    ),
    ("GetProfessionSlots", c_trade_skill_ui_get_profession_slots),
    ("GetProfessions", c_trade_skill_ui_get_professions),
    ("GetNumRecipes", c_trade_skill_ui_get_num_recipes),
    ("GetNumTradeSkills", c_trade_skill_ui_get_num_trade_skills),
    (
        "GetRecipeDescription",
        c_trade_skill_ui_get_recipe_description,
    ),
    ("GetRecipeInfo", c_trade_skill_ui_get_recipe_info),
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    (
        "GetRecipeInfoForSkillLineAbility",
        super::recipe_info_for_ability,
    ),
    ("GetRecipeItemLink", c_trade_skill_ui_get_recipe_item_link),
    (
        "GetRecipeOutputItemData",
        c_trade_skill_ui_get_recipe_output_item_data,
    ),
    ("GetRecipeQualityItemIDs", recipe_needs::quality_item_ids),
    (
        "GetRecipeNumReagents",
        c_trade_skill_ui_get_recipe_num_reagents,
    ),
    ("GetRecipeRequirements", recipe_needs::requirements),
    (
        "GetRecipeReagentInfo",
        c_trade_skill_ui_get_recipe_reagent_info,
    ),
    (
        "GetRecipeReagentItemLink",
        c_trade_skill_ui_get_recipe_reagent_item_link,
    ),
    ("GetRecipeSchematic", c_trade_skill_ui_get_recipe_schematic),
    ("GetRecipesTracked", c_trade_skill_ui_get_recipes_tracked),
    (
        "GetTradeSkillDisplayName",
        c_trade_skill_ui_get_trade_skill_display_name,
    ),
    (
        "GetTradeSkillListLink",
        c_trade_skill_ui_get_trade_skill_list_link,
    ),
    // No recipe of the table has another product for the other faction.
    ("GetFactionSpecificOutputItem", stub_nil),
    (
        "GetTradeSkillTexture",
        c_trade_skill_ui_get_trade_skill_texture,
    ),
    (
        "IsDataSourceChanging",
        c_trade_skill_ui_is_data_source_changing,
    ),
    ("IsNPCCrafting", c_trade_skill_ui_is_npc_crafting),
    ("IsRecipeCraftable", c_trade_skill_ui_is_recipe_craftable),
    (
        "IsRecipeInSkillLine",
        c_trade_skill_ui_is_recipe_in_skill_line,
    ),
    ("IsRecipeLearned", c_trade_skill_ui_is_recipe_learned),
    ("IsRecipeTracked", c_trade_skill_ui_is_recipe_tracked),
    ("IsRuneforging", c_trade_skill_ui_is_runeforging),
    ("IsTradeSkillGuild", c_trade_skill_ui_is_trade_skill_guild),
    (
        "IsTradeSkillGuildMember",
        c_trade_skill_ui_is_trade_skill_guild_member,
    ),
    ("IsTradeSkillLinked", is_trade_skill_linked),
    ("IsTradeSkillReady", c_trade_skill_ui_is_trade_skill_ready),
    ("OpenTradeSkill", c_trade_skill_ui_open_trade_skill),
    ("CloseTradeSkill", c_trade_skill_ui_close_trade_skill),
    (
        "SetProfessionChildSkillLineID",
        c_trade_skill_ui_set_profession_child_skill_line_id,
    ),
    ("SetRecipeTracked", c_trade_skill_ui_set_recipe_tracked),
    ("CraftRecipe", c_trade_skill_ui_craft_recipe),
];

pub(super) fn register_trade_skill_namespace(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, TRADE_SKILL_NAMESPACE)?;
    let methods = if crate::client_profile::ACTIVE.is_vanilla_client() {
        VANILLA_TRADE_SKILL_METHODS
    } else {
        TRADE_SKILL_METHODS
    };
    register_namespace_methods(state, table_ref, methods)?;
    Ok(())
}
