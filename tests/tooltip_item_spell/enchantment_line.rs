//! The enchantment row of an item tooltip. See `docs/specs/tooltip-item-enchantment.md`.

use super::item_detail_lines::{item_rows, rows_of, tooltip_env};
use super::*;

const LINK: &str = "C_TooltipInfo.GetHyperlink('item:19019:1900')";
const THUNDERFURY: u32 = 19019;

const ROW: &str = if cfg!(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wrath"
)) {
    "Crusader"
} else {
    "Enchanted: Crusader"
};

fn place(rows: &[String], start: &str) -> usize {
    let found = rows.iter().position(|row| row.starts_with(start));
    found.unwrap_or_else(|| panic!("no row {start}: {rows:?}"))
}

#[test]
fn the_enchantment_of_a_link_has_a_green_row_after_the_resistances() {
    let env = tooltip_env(1, 90);
    let rows = rows_of(&env, LINK);
    let enchantment = place(&rows, ROW);
    assert!(place(&rows, "Chance on hit: ") > enchantment, "{rows:?}");
    let script = format!(
        r#"
        for _, line in ipairs({LINK}.lines) do
            if line.leftText == "{ROW}" then
                local color = line.leftColor
                return line.type == 15 and color.g > 0.9 and color.r < 0.2
            end
        end
        "#
    );
    assert!(env.eval::<bool>(&script).unwrap());
}

#[test]
fn an_item_without_an_enchantment_has_no_row() {
    let rows = item_rows(&tooltip_env(1, 90), THUNDERFURY);
    assert!(!rows.iter().any(|row| row.contains("Crusader")), "{rows:?}");
}

#[test]
fn a_worn_item_shows_the_enchantment_of_its_link() {
    let env = tooltip_env(1, 90);
    env.exec("A_Admin.EquipItem(16, 19019)").unwrap();
    let mut sim = env.state().borrow_mut();
    let worn = sim.player.equipped_items.get_mut(&16).unwrap();
    worn.hyperlink = Some("|Hitem:19019:1900|h[Thunderfury]|h".to_string());
    drop(sim);
    place(
        &rows_of(&env, "C_TooltipInfo.GetInventoryItem('player', 16)"),
        ROW,
    );
}

/// Answer 660: the spell in front of a token has the amount. A spell that the client does not have leaves the token as it
/// is: Retail and PTR have no spell 7593.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-mists"
))]
#[test]
fn an_enchantment_shows_the_amount_of_its_spell() {
    let env = tooltip_env(1, 90);
    let (enchantment, text) = if cfg!(feature = "client-mists") {
        (847, "+1 All Stats")
    } else {
        (191, "+$7593s1 Beast Slaying")
    };
    let link = format!("C_TooltipInfo.GetHyperlink('item:19019:{enchantment}')");
    let rows = rows_of(&env, &link);
    place(&rows, &format!("Enchanted: {text}"));
}
