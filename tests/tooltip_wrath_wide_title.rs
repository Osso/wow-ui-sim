//! Wrath: a wrapped row takes the width of a wider row above it. See `docs/specs/wrath-tooltip-attachment.md`.
#![cfg(feature = "client-wrath")]

use std::cell::RefCell;
use std::rc::Rc;

use crate::common::panel_fixtures::setup_env;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::render::WowFontSystem;

/// `GetWidth` measures with the fonts of the environment, and the Wrath layout with
/// `WowFontSystem::new`. Without these fonts `GetWidth` only estimates.
fn setup_env_with_fonts() -> WowLuaEnv {
    let env = setup_env();
    env.set_font_system(Rc::new(RefCell::new(WowFontSystem::new())));
    env
}

#[test]
fn a_wrapped_row_below_a_wide_title_takes_the_width_of_the_title() {
    setup_env_with_fonts()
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
            assert(content > 230.4, "title width " .. content .. " is not above the wrap limit")
            local longWidth = Size(TEXT, false)
            local textWidth = longWidth - (titleWidth - content)
            local rows = math.ceil(textWidth / content)
            assert(rows > 1, "rows " .. rows)

            local width, height = Size(TEXT, true)
            Near(width, titleWidth, "tooltip width")
            Near(GameTooltipTextLeft2:GetWidth(), content, "width of the wrapped text")
            local _, size = GameTooltipTextLeft2:GetFont()
            assert(height >= oneRow + (rows - 1) * (size - 1), "height " .. height .. " for " .. rows .. " rows")

            tip:Show()
            Near(tip:GetWidth(), width, "width after a second Show")
            Near(tip:GetHeight(), height, "height after a second Show")

            local wideAgain, oneRowAgain = Size(TEXT, false)
            Near(wideAgain, longWidth, "width without wrap")
            Near(oneRowAgain, oneRow, "height without wrap")
            local second = GameTooltipTextLeft2
            assert(second:GetWidth() >= second:GetStringWidth() - 0.1,
                "row width " .. second:GetWidth() .. " below text width " .. second:GetStringWidth())
            "#,
        )
        .unwrap();
}

/// `SetText` on a shown tooltip replaces its rows without `ClearLines`.
#[test]
fn a_new_text_without_wrap_does_not_keep_the_width_of_the_wrapped_text() {
    setup_env_with_fonts()
        .exec(
            r#"
            local left = GameTooltipTextLeft1
            GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
            GameTooltip:SetPoint("TOPLEFT", 10, -10)
            GameTooltip:SetText(("many words "):rep(40), 1, 1, 1, 1, true)
            local wrapped = left:GetWidth()
            assert(wrapped <= 230.5, "wrapped width " .. wrapped)

            GameTooltip:SetText(("Wide title "):rep(6))
            assert(left:GetStringWidth() > 230.5, "title width " .. left:GetStringWidth())
            assert(left:GetWidth() >= left:GetStringWidth() - 0.1,
                "row width " .. left:GetWidth() .. " below text width " .. left:GetStringWidth())
            assert(GameTooltip:GetWidth() > left:GetWidth(),
                "tooltip width " .. GameTooltip:GetWidth() .. ", row width " .. left:GetWidth())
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

/// Stock `ItemRef.xml` calls `SetPadding(16)` for the close button. The value makes the tooltip
/// wider, not its rows, and `ClearLines` and `SetOwner` keep it.
#[test]
fn set_padding_makes_the_tooltip_wider_and_not_its_rows() {
    setup_env_with_fonts()
        .exec(
            r#"
            local tip = ItemRefTooltip
            local function Size()
                tip:SetOwner(UIParent, "ANCHOR_NONE")
                tip:SetPoint("TOPLEFT", 10, -10)
                tip:ClearLines()
                tip:AddLine(("Wide title "):rep(6))
                tip:AddLine(("many words "):rep(40), 1, 1, 1, true)
                tip:Show()
                return tip:GetWidth(), tip:GetHeight(), ItemRefTooltipTextLeft2:GetWidth()
            end
            local function Near(a, b, what)
                assert(math.abs(a - b) < 0.1, what .. ": " .. a .. ", expected " .. b)
            end

            local stockWidth, stockHeight, stockRow = Size()
            tip:SetPadding(0)
            local width, height, row = Size()
            Near(stockWidth, width + 16, "width with the stock padding")
            Near(stockHeight, height, "height with the stock padding")
            Near(stockRow, row, "row width with the stock padding")
            "#,
        )
        .unwrap();
}
