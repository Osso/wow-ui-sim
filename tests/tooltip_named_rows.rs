//! Lua reads the rows of a tooltip from its named FontStrings.
#![cfg(not(any(feature = "client-retail", feature = "client-ptr")))]

use crate::common;

#[cfg(not(feature = "client-wowforever"))]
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
    .expect("tooltip rows");
}

/// `SetItemRef` of each client's ItemRef.lua fills ItemRefTooltip through `SetHyperlink`.
#[test]
fn item_link_text_is_readable_in_the_item_ref_tooltip() {
    let env = common::panel_fixtures::setup_env();
    env.exec(
        r#"
        local name = C_Item.GetItemInfo(6948)
        assert(name, "the item has a name")
        SetItemRef("item:6948", "|Hitem:6948|h[" .. name .. "]|h", "LeftButton")
        assert(ItemRefTooltip:IsShown(), "the link opens the tooltip")
        assert(ItemRefTooltipTextLeft1:GetText() == name, tostring(ItemRefTooltipTextLeft1:GetText()))
        assert(ItemRefTooltipTextLeft1:IsShown(), "the title row is shown")
        for row = 1, ItemRefTooltip:NumLines() do
            assert(_G["ItemRefTooltipTextLeft" .. row]:GetText(), "row " .. row .. " is readable")
        end
        "#,
    )
    .expect("ItemRefTooltip rows");
}

#[cfg(feature = "client-wowforever")]
#[test]
fn set_text_title_is_readable_on_forever() {
    let env = common::panel_fixtures::setup_env();
    env.exec(
        r#"
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        GameTooltip:SetText("Title")
        GameTooltip:AddLine("Second")
        assert(GameTooltipTextLeft1:GetText() == "Title", tostring(GameTooltipTextLeft1:GetText()))
        assert(GameTooltipTextLeft1:GetStringWidth() > 0, "QuestMapFrame.lua reads the width")
        assert(GameTooltipTextLeft2:GetText() == "Second")
        "#,
    )
    .expect("Forever tooltip title");
}
