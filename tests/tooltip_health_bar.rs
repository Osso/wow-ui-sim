//! `GameTooltip:SetUnit` drives `GameTooltipStatusBar` on the Classic clients: clean room answer 339,
//! VERIFIED on Mists, INFERRED on Era, Anniversary and Wrath. See `docs/specs/tooltip-identity.md`.
#![cfg(any(classic_client_api, feature = "client-wrath"))]

use crate::common;
use wow_ui_sim::lua_api::WowLuaEnv;

const HELPERS: &str = r#"
    BAR = GameTooltipStatusBar
    function ShowUnit(unit)
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        GameTooltip:SetPoint("CENTER")
        assert(GameTooltip:SetUnit(unit), "no tooltip for " .. unit)
    end
    function ExpectBar(shown, value, maximum, what)
        local low, high = BAR:GetMinMaxValues()
        local text = ("%s: %s %s-%s %s"):format(what, tostring(BAR:IsShown()), low, high, BAR:GetValue())
        assert(not BAR:IsShown() == not shown, text)
        assert(low == 0 and high == maximum and BAR:GetValue() == value, text)
    end
    A_Admin.SetTarget("Practice target", 20, 1, true)
    A_Admin.SetTargetHealth(300, 400)
"#;

fn env_with_target() -> WowLuaEnv {
    let env = common::panel_fixtures::setup_env();
    env.exec(HELPERS).expect("install the helpers");
    env
}

#[test]
fn the_bar_is_ready_before_the_lines_and_follows_the_health_of_the_unit() {
    let env = env_with_target();
    env.exec(
        r#"
        local steps = {}
        BAR:HookScript("OnValueChanged", function(_, value)
            steps[#steps + 1] = "value " .. value .. " lines " .. GameTooltip:NumLines()
        end)
        GameTooltip:HookScript("OnTooltipSetUnit", function(self)
            assert(BAR:IsShown() and self:NumLines() > 0, "bar and lines before the script")
            steps[#steps + 1] = "unit"
        end)
        ShowUnit("target")
        assert(table.concat(steps, ", ") == "value 300 lines 0, unit", table.concat(steps, ", "))
        ExpectBar(true, 300, 400, "SetUnit")
        assert(BAR:IsVisible(), "the tooltip shows its bar")

        A_Admin.SetTargetHealth(100, 400)
        ExpectBar(true, 100, 400, "health")
        A_Admin.SetTargetHealth(100, 200)
        ExpectBar(true, 100, 200, "maximum")
        A_Admin.SetPlayerHealth(7, 9)
        ExpectBar(true, 100, 200, "the health of another unit")
        BAR:Hide()
        A_Admin.SetTargetHealth(60, 200)
        ExpectBar(false, 60, 200, "an update does not show the bar")
        ShowUnit("player")
        ExpectBar(true, 7, 9, "player")
        "#,
    )
    .unwrap();
}

#[test]
fn a_dead_unit_has_an_empty_bar() {
    let env = env_with_target();
    env.exec(
        r#"
        ShowUnit("target")
        A_Admin.SetTargetHealth(0, 400)
        ExpectBar(true, 0, 400, "death")
        ShowUnit("player")
        ShowUnit("target")
        ExpectBar(true, 0, 400, "SetUnit of a dead unit")
        "#,
    )
    .unwrap();
}

#[test]
fn each_clear_hides_the_bar_and_ends_the_updates() {
    let env = env_with_target();
    env.exec(
        r#"
        local function check(what, clear)
            A_Admin.SetTargetHealth(300, 400)
            ShowUnit("target")
            ExpectBar(true, 300, 400, what .. ", before")
            clear()
            A_Admin.SetTargetHealth(100, 400)
            ExpectBar(false, 300, 400, what)
        end
        check("ClearLines", function() GameTooltip:ClearLines() end)
        check("SetText", function() GameTooltip:SetText("Title") end)
        check("SetHyperlink", function() GameTooltip:SetHyperlink("item:6948") end)
        check("SetOwner", function()
            GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
            assert(GameTooltip:GetUnit() == nil, "a new owner clears the unit")
        end)
        "#,
    )
    .unwrap();
}

/// Clean room answer 343, part 3a: `OnHide` of a visible bar runs before `OnTooltipCleared`.
#[test]
fn a_clear_hides_the_bar_before_the_cleared_script() {
    let env = env_with_target();
    env.exec(
        r#"
        local steps = {}
        local function expect(what, text)
            local found = table.concat(steps, ", ")
            assert(found == text, what .. ": " .. found)
            steps = {}
        end
        BAR:HookScript("OnHide", function() steps[#steps + 1] = "bar" end)
        ShowUnit("target")
        GameTooltip:HookScript("OnTooltipCleared", function() steps[#steps + 1] = "cleared" end)
        steps = {}
        GameTooltip:ClearLines()
        expect("a visible bar", "bar, cleared")

        ShowUnit("target")
        BAR:Hide()
        steps = {}
        GameTooltip:ClearLines()
        expect("a hidden bar", "cleared")
        "#,
    )
    .unwrap();
}

/// Clean room answer 343, part 3a. The Wrath client hides the bar at each clear.
#[cfg(classic_client_api)]
#[test]
fn a_clear_without_a_unit_leaves_the_bar() {
    let env = env_with_target();
    env.exec(
        r#"
        ShowUnit("target")
        GameTooltip:ClearLines()
        BAR:Show()
        GameTooltip:AddLine("Row")
        GameTooltip:ClearLines()
        assert(BAR:IsShown(), "no unit")
        "#,
    )
    .unwrap();
}

/// Clean room answer 343, part 3b.
#[test]
fn a_new_maximum_applies_the_old_health_again() {
    let env = env_with_target();
    env.exec(
        r#"
        ShowUnit("target")
        local steps = {}
        local function expect(what, text)
            local found = table.concat(steps, ", ")
            assert(found == text, what .. ": " .. found)
            steps = {}
        end
        BAR:HookScript("OnMinMaxChanged", function(_, low, high)
            steps[#steps + 1] = "range " .. low .. "-" .. high
        end)
        BAR:HookScript("OnValueChanged", function(_, value) steps[#steps + 1] = "value " .. value end)
        A_Admin.SetTargetHealth(300, 500)
        expect("a higher maximum", "range 0-500")
        A_Admin.SetTargetHealth(100, 200)
        expect("a maximum below the old health", "range 0-200, value 200, value 100")
        A_Admin.SetTargetHealth(100, 200)
        expect("the same health", "")
        "#,
    )
    .unwrap();
}

/// The client looks for a StatusBar with the global name once, when it makes the tooltip.
#[test]
fn a_tooltip_uses_only_the_named_status_bar_that_exists_when_it_is_made() {
    let env = env_with_target();
    env.exec(
        r#"
        local function bar(kind, name)
            local frame = CreateFrame(kind, name .. "StatusBar")
            frame:Hide()
            return frame
        end
        local function show(tip)
            tip:SetOwner(UIParent, "ANCHOR_NONE")
            assert(tip:SetUnit("target"), tip:GetName())
        end
        local early = bar("StatusBar", "EarlyBarTip")
        show(CreateFrame("GameTooltip", "EarlyBarTip"))
        assert(early:IsShown() and early:GetValue() == 300, "a bar that is not a child")

        local wrong = bar("Frame", "WrongBarTip")
        show(CreateFrame("GameTooltip", "WrongBarTip"))
        assert(not wrong:IsShown(), "a frame that is no StatusBar")

        local tip = CreateFrame("GameTooltip", "LateBarTip")
        show(tip)
        local late = bar("StatusBar", "LateBarTip")
        show(tip)
        assert(not late:IsShown(), "a later bar")

        show(CreateFrame("GameTooltip", "TemplateBarTip", UIParent, "GameTooltipTemplate"))
        assert(TemplateBarTipStatusBar:IsShown(), "the bar of the template")
        assert(TemplateBarTipStatusBar:GetValue() == 300, "the value of the template bar")
        "#,
    )
    .unwrap();
}
