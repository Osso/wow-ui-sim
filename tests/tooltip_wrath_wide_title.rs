//! Wrath: a wrapped row takes the width of a wider row above it. See `docs/specs/wrath-tooltip-attachment.md`.
#![cfg(feature = "client-wrath")]

use crate::common::panel_fixtures::setup_env;

#[test]
fn a_wrapped_row_below_a_wide_title_takes_the_width_of_the_title() {
    setup_env()
        .exec(
            r#"
            local TITLE = ("Wide title "):rep(6)
            local TEXT = ("many words "):rep(40)
            local tip = GameTooltip
            local function Size(text, wrap)
                tip:Hide()
                tip:SetOwner(UIParent, "ANCHOR_NONE")
                tip:SetPoint("TOPLEFT", 10, -10)
                tip:AddLine(TITLE)
                tip:AddLine(text, 1, 1, 1, wrap)
                tip:Show()
                return tip:GetWidth(), tip:GetHeight()
            end
            local function Near(a, b, what)
                assert(math.abs(a - b) < 0.1, what .. ": " .. a .. ", expected " .. b)
            end

            local titleWidth, oneRow = Size("x", false)
            local content = GameTooltipTextLeft1:GetWidth()
            assert(content > 230.4, "the title is wider than the wrap limit")
            local longWidth = Size(TEXT, false)
            local textWidth = longWidth - (titleWidth - content)
            local rows = math.ceil(textWidth / content)
            assert(rows > 1)

            local width, height = Size(TEXT, true)
            Near(width, titleWidth, "tooltip width")
            Near(GameTooltipTextLeft2:GetWidth(), content, "width of the wrapped text")
            local _, size = GameTooltipTextLeft2:GetFont()
            assert(height >= oneRow + (rows - 1) * (size - 1), "height " .. height .. " for " .. rows .. " rows")

            tip:Show()
            Near(tip:GetWidth(), width, "width after a second Show")
            Near(tip:GetHeight(), height, "height after a second Show")
            "#,
        )
        .unwrap();
}

/// The stock `GameTooltip_ShowCompareItem` moves a tooltip that has no space for the comparison.
#[test]
fn a_long_item_name_keeps_the_tooltip_beside_its_comparison() {
    setup_env()
        .exec(
            r#"
            A_Admin.EquipItem(16, 17182) -- Sulfuras, Hand of Ragnaros
            GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
            GameTooltip:SetPoint("TOPLEFT", 10, -10)
            GameTooltip:SetHyperlink("item:19019") -- Thunderfury, Blessed Blade of the Windseeker
            GameTooltip_ShowCompareItem(GameTooltip)

            assert(GameTooltip:IsVisible() and GameTooltip:GetNumPoints() == 1)
            assert(GameTooltip:GetLeft() >= 0 and GameTooltip:GetRight() <= GetScreenWidth())
            assert(ShoppingTooltip1:IsVisible())
            assert(ShoppingTooltip1:GetLeft() >= GameTooltip:GetRight() - 0.1)
            "#,
        )
        .unwrap();
}
