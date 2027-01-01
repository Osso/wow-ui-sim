//! The color of the name row of a unit tooltip. See `docs/specs/tooltip-identity.md`.
#![cfg(modern_retail_api)]

use crate::common::panel_fixtures::setup_env;

/// The stock `TooltipDataRules.UnitName` reads the unit of the name row and gives the name its
/// reaction color: `GameTooltip_UnitColor`.
#[test]
fn the_name_of_a_hostile_creature_has_its_reaction_color() {
    let env = setup_env();
    env.exec(
        r#"
        A_Admin.SetTarget("Hogger", 11, 1, true)
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        GameTooltip:SetUnit("target")
        local r, g, b = GameTooltipTextLeft1:GetTextColor()
        local er, eg, eb = GameTooltip_UnitColor("target")
        local text = ("%.2f %.2f %.2f, expected %.2f %.2f %.2f"):format(r, g, b, er, eg, eb)
        assert(er > eg and er > eb, text)
        assert(math.abs(r - er) + math.abs(g - eg) + math.abs(b - eb) < .02, text)
        "#,
    )
    .unwrap();
}
