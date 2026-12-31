//! Trade skill tooltips by recipe ID. The Classic clients pass a row of the open window:
//! `classic_profession_panels` and `mists_trade_skill_api` test it.
#![cfg(modern_retail_api)]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn c_tooltip_info_recipe_items_give_the_output_and_the_reagent() {
    let env = WowLuaEnv::new().expect("should create WowLuaEnv");
    // Copper Bar has only its name before the rows of its own.
    let rows = |result: &str, reagent: &str| -> (String, String, String) {
        env.eval(&format!(
            r#"
            local result, reagent = {result}, {reagent}
            return result.lines[1].leftText, result.lines[2].leftText, reagent.lines[1].leftText
            "#
        ))
        .unwrap()
    };
    let recipe = rows(
        "C_TooltipInfo.GetRecipeResultItem(2662)",
        "C_TooltipInfo.GetRecipeReagentItem(2662, 1)",
    );
    let items = rows(
        "C_TooltipInfo.GetItemByID(2852)",
        "C_TooltipInfo.GetItemByID(2840)",
    );
    assert_eq!(recipe, items);
}
