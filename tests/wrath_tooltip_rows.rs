//! Lua reads the rows of a Wrath tooltip from its named FontStrings.
#![cfg(feature = "client-wrath")]

use crate::common;

#[test]
fn tooltip_rows_are_readable_and_do_not_stay_after_new_content() {
    let env = common::panel_fixtures::setup_env();
    env.exec(
        r#"
        local function left(row) return _G["GameTooltipTextLeft" .. row]:GetText() end
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        GameTooltip:SetText("Title")
        GameTooltip:AddLine("Second")
        GameTooltip:AddLine("Third")
        assert(left(1) == "Title" and left(2) == "Second" and left(3) == "Third")

        GameTooltip:SetText("Only")
        assert(left(1) == "Only" and left(2) == nil and left(3) == nil, "old rows are empty")
        assert(not GameTooltipTextLeft2:IsShown(), "an empty row is hidden")

        local name = GetItemInfo(GetInventoryItemLink("player", 16))
        assert(name, "the main hand item has a name")
        GameTooltip:SetInventoryItem("player", 16)
        assert(left(1) == name, "item name: " .. tostring(left(1)))
        for row = 1, GameTooltip:NumLines() do
            assert(left(row), "item row " .. row .. " is readable")
        end

        GameTooltip:SetUnit("player")
        assert(left(1):find(UnitName("player"), 1, true), "unit name")

        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        assert(left(1) == nil, "a new owner empties the rows")
        "#,
    )
    .expect("Wrath tooltip rows");
}
