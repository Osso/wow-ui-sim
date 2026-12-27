//! `GameTooltip:IsUnit` on Wrath, Mists, Era and Anniversary, and the stock handler that reads it.
//! See `docs/specs/tooltip-identity.md`.
#![cfg(any(classic_client_api, feature = "client-wrath"))]

use crate::common::panel_fixtures::setup_env;

const HELPERS: &str = r#"
    A_Admin.SetTarget("Practice target", 20, 1, true)
    function ShowUnit(unit)
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        assert(GameTooltip:SetUnit(unit), unit)
    end
"#;

#[test]
fn is_unit_names_the_shown_unit() {
    let env = setup_env();
    env.exec(HELPERS).unwrap();
    env.exec(
        r#"
        GameTooltip:Hide()
        assert(GameTooltip:IsUnit("target") == false, "no unit")
        ShowUnit("target")
        assert(GameTooltip:IsUnit("target") == true)
        assert(GameTooltip:IsUnit("player") == false and GameTooltip:IsUnit("mouseover") == false)
        ShowUnit("player")
        assert(GameTooltip:IsUnit("player") == true and GameTooltip:IsUnit("target") == false)
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        assert(GameTooltip:IsUnit("player") == false, "new owner")
        "#,
    )
    .unwrap();
}

/// `Hide` clears the tooltip on every client but Wrath (clean room answer 343, part 1d).
#[cfg(classic_client_api)]
#[test]
fn is_unit_is_false_after_hide() {
    let env = setup_env();
    env.exec(HELPERS).unwrap();
    env.exec(
        r#"
        ShowUnit("player")
        assert(GameTooltip:IsUnit("player") == true)
        GameTooltip:Hide()
        assert(GameTooltip:IsUnit("player") == false, "hidden")
        "#,
    )
    .unwrap();
}

/// `GameTooltip_OnTooltipSetUnit` (`Classic/GameTooltip.lua:498`; Wrath `GameTooltip.xml:15`)
/// calls `IsUnit` first; an error there ends the script before a hook on it runs.
#[test]
fn a_hook_after_the_stock_unit_handler_runs() {
    let env = setup_env();
    env.exec(HELPERS).unwrap();
    env.exec(
        r#"
        local runs = 0
        GameTooltip:HookScript("OnTooltipSetUnit", function() runs = runs + 1 end)
        ShowUnit("target")
        assert(runs == 1, runs)
        "#,
    )
    .unwrap();
}
