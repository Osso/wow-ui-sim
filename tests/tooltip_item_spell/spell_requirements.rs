//! The rows for tools, worn items, form and reagents. See `docs/specs/tooltip-spell-requirements.md`.

use super::item_detail_lines::{has, rows_of, tooltip_env};
use super::*;

const BACKSTAB: u32 = 53;
const SHRED: u32 = 5221;
const ENCHANT_BRACER: u32 = 7418;
const ROGUE: i32 = 4;
const DRUID: i32 = 11;
/// Retail and PTR changed the name of the tool category.
const ROD: &str = if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
    "Runed Enchanting Rod"
} else {
    "Runed Copper Rod"
};
const REAGENTS_IN_TOOLTIP: bool = cfg!(any(
    feature = "client-mists",
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
));

fn spell_rows(env: &WowLuaEnv, spell: u32) -> Vec<String> {
    rows_of(env, &format!("C_TooltipInfo.GetSpellByID({spell})"))
}

#[test]
fn the_row_of_the_weapon_is_red_until_the_player_wears_one() {
    let env = tooltip_env(ROGUE, 90);
    env.state().borrow_mut().player.equipped_items.clear();
    let rows = spell_rows(&env, BACKSTAB);
    assert!(has(&rows, "!Requires Daggers"), "{rows:?}");
    env.exec("A_Admin.EquipItem(16, 2139)").unwrap();
    let rows = spell_rows(&env, BACKSTAB);
    assert!(has(&rows, "Requires Daggers"), "{rows:?}");
}

#[test]
fn a_spell_that_needs_a_form_names_it_in_red_outside_of_it() {
    let rows = spell_rows(&tooltip_env(DRUID, 90), SHRED);
    assert!(has(&rows, "!Requires Cat Form"), "{rows:?}");
}

/// The color of the name in the tool row. Retail and PTR keep the color code in the text; the
/// tooltip data of the other clients has color segments.
fn tool_is_red(env: &WowLuaEnv) -> bool {
    env.eval(&format!(
        r#"
        for _, line in ipairs(C_TooltipInfo.GetSpellByID({ENCHANT_BRACER}).lines) do
            if line.leftText:find("^Tools: ") then
                assert(line.leftText:find("{ROD}", 1, true), line.leftText)
                for _, segment in ipairs(line.leftColorSegments or {{}}) do
                    if segment.text == "{ROD}" then return segment.color.g < 0.2 end
                end
                return line.leftText:find("|cffff%x%x%x%x{ROD}|r") ~= nil
            end
        end
        error("no tools row")
        "#
    ))
    .unwrap()
}

#[test]
fn an_enchantment_names_its_tool_and_no_worn_item() {
    let env = tooltip_env(ROGUE, 90);
    // The older clients declare the color in Lua, and this environment has no stock files.
    env.exec("RED_FONT_COLOR = RED_FONT_COLOR or { r = 1, g = 0.1, b = 0.1 }")
        .unwrap();
    env.exec("A_Admin.ClearBags()").unwrap();
    let rows = spell_rows(&env, ENCHANT_BRACER);
    assert!(
        !rows.iter().any(|row| row.starts_with("Requires")),
        "{rows:?}"
    );
    assert!(tool_is_red(&env), "{rows:?}");

    env.exec("A_Admin.AddBagItem(0, 1, 6218)").unwrap();
    assert!(!tool_is_red(&env));
    let rows = spell_rows(&env, ENCHANT_BRACER);
    assert!(has(&rows, &format!("Tools: {ROD}")), "{rows:?}");
}

#[test]
fn only_the_clients_with_a_reagent_row_name_the_reagents() {
    let env = tooltip_env(ROGUE, 90);
    env.exec("A_Admin.ClearBags() A_Admin.AddBagItem(0, 1, 10940, 1)")
        .unwrap();
    let shows: bool = env
        .eval(&format!(
            r#"
            for _, line in ipairs(C_TooltipInfo.GetSpellByID({ENCHANT_BRACER}).lines) do
                if line.leftText == SPELL_REAGENTS .. "Strange Dust" then return true end
            end
            return false
            "#
        ))
        .unwrap();
    assert_eq!(shows, REAGENTS_IN_TOOLTIP);
}
