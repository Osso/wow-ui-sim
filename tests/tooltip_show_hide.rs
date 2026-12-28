//! `Show` hides a tooltip without an owner or without rows, and `Hide` clears it. VERIFIED on Retail
//! (WM63 L4, WM106), Mists and Forever (clean room answer 343), INFERRED on PTR, Era and
//! Anniversary. Wrath shows such a tooltip. Contract: `docs/specs/tooltip-layout-timing.md`.
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;

const FIXTURE: &str = r#"
    OWNER = CreateFrame("Frame", nil, UIParent)
    OTHER = CreateFrame("Frame", nil, UIParent)
    TIP = GameTooltip
    TIP:Hide()
    local counts = {}
    for _, script in ipairs({"OnShow", "OnHide", "OnTooltipCleared"}) do
        TIP:SetScript(script, function() counts[script] = (counts[script] or 0) + 1 end)
    end
    function ExpectScripts(what, shows, hides, clears)
        local text = ("%s: %d %d %d"):format(what, counts.OnShow or 0, counts.OnHide or 0,
            counts.OnTooltipCleared or 0)
        counts = {}
        assert(text == ("%s: %d %d %d"):format(what, shows, hides, clears), text)
    end
    function ShowRow()
        TIP:SetOwner(OWNER, "ANCHOR_NONE")
        TIP:AddLine("Row")
        TIP:Show()
        assert(TIP:IsShown() and TIP:NumLines() == 1 and TIP:GetOwner() == OWNER, "fixture")
        counts = {}
    end
    function ExpectEmpty(what)
        assert(not TIP:IsShown(), what .. ": hidden")
        assert(TIP:NumLines() == 0, what .. ": no rows")
        assert(TIP:GetOwner() == nil, what .. ": no owner")
    end
"#;

fn run(script: &str) {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(FIXTURE).expect("fixture");
    env.exec(script).unwrap();
}

#[test]
fn show_without_rows_hides_a_shown_tooltip_once() {
    run(r#"
        ShowRow()
        TIP:ClearLines()
        assert(TIP:IsShown(), "ClearLines keeps the tooltip shown")
        ExpectScripts("ClearLines", 0, 0, 1)
        TIP:Show()
        ExpectEmpty("Show")
        ExpectScripts("Show", 0, 1, 0)
    "#);
}

#[test]
fn a_rejected_show_of_a_hidden_tooltip_runs_no_visibility_script() {
    run(r#"
        TIP:SetOwner(OWNER, "ANCHOR_NONE")
        TIP:Show()
        ExpectEmpty("no rows")
        ExpectScripts("no rows", 0, 0, 0)

        TIP:AddLine("Row")
        TIP:Show()
        ExpectEmpty("no owner")
        ExpectScripts("no owner", 0, 0, 1)
    "#);
}

#[test]
fn hide_clears_the_rows_and_the_owner() {
    run(r#"
        ShowRow()
        TIP:Hide()
        ExpectEmpty("Hide")
        ExpectScripts("Hide", 0, 1, 1)
        TIP:Hide()
        ExpectScripts("second Hide", 0, 0, 0)
    "#);
}

#[test]
fn only_another_owner_hides_the_tooltip() {
    run(r#"
        ShowRow()
        TIP:SetOwner(OWNER, "ANCHOR_NONE")
        assert(TIP:IsShown() and TIP:NumLines() == 0, "the same owner only clears")
        ExpectScripts("same owner", 0, 0, 1)
        TIP:AddLine("Row")
        TIP:SetOwner(OTHER, "ANCHOR_NONE")
        assert(not TIP:IsShown() and TIP:NumLines() == 0, "another owner hides")
        assert(TIP:GetOwner() == OTHER, "the new owner stays")
        ExpectScripts("another owner", 0, 1, 1)
    "#);
}

/// Mists, Era and Anniversary do not have `SetAllowShowWithNoLines`.
#[cfg(not(classic_client_api))]
#[test]
fn a_clear_ends_the_permission_to_show_without_rows() {
    run(r#"
        TIP:SetOwner(OWNER, "ANCHOR_NONE")
        TIP:SetAllowShowWithNoLines(true)
        TIP:Show()
        assert(TIP:IsShown(), "permitted")
        TIP:ClearLines()
        TIP:Show()
        ExpectEmpty("after ClearLines")

        TIP:SetOwner(OWNER, "ANCHOR_NONE")
        TIP:SetAllowShowWithNoLines(true)
        TIP:SetOwner(OWNER, "ANCHOR_NONE")
        TIP:Show()
        ExpectEmpty("after SetOwner")

        TIP:SetAllowShowWithNoLines(true)
        TIP:Show()
        ExpectEmpty("without an owner")
    "#);
}
