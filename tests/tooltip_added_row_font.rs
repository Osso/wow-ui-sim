//! A new tooltip row takes the Font object of the last row on its side
//! (docs/specs/tooltip-measured-row-heights.md). Clean room answer 391: VERIFIED on Retail,
//! Forever and Mists, INFERRED on the other clients.
#![cfg(feature = "gui")]

mod tooltip_full_env_helpers;

use tooltip_full_env_helpers::setup_full_env;

/// A changed Font object of the last row goes to the next row. A local `SetFont` does not.
#[test]
fn a_new_row_takes_the_changed_font_object_of_the_last_row() {
    setup_full_env()
        .exec(
            r#"
            local tip = CreateFrame("GameTooltip", "RowFontTip", UIParent, "GameTooltipTemplate")
            tip:SetOwner(UIParent, "ANCHOR_NONE")
            local rows = 0
            while _G["RowFontTipTextLeft" .. rows + 1] do rows = rows + 1 end
            assert(rows >= 2, "template rows " .. rows)
            local left, right = _G["RowFontTipTextLeft" .. rows], _G["RowFontTipTextRight" .. rows]
            left:SetFontObject(GameFontNormalHuge)
            left:SetFont("Fonts\\ARIALN.TTF", 7, "")
            right:SetFontObject(GameFontHighlightSmall)
            for index = 1, rows + 2 do tip:AddDoubleLine("left " .. index, "right " .. index) end
            tip:Show()
            local _, height = GameFontNormalHuge:GetFont()
            for index = rows + 1, rows + 2 do
                local newLeft = _G["RowFontTipTextLeft" .. index]
                assert(newLeft:GetFontObject() == GameFontNormalHuge, "left row " .. index)
                assert(math.abs(select(2, newLeft:GetFont()) - height) < 0.01, "size of left row " .. index)
                local newRight = _G["RowFontTipTextRight" .. index]
                assert(newRight:GetFontObject() == GameFontHighlightSmall, "right row " .. index)
            end
            "#,
        )
        .unwrap();
}

/// The Mists `ShoppingTooltip1` has four rows with small fonts.
#[cfg(feature = "client-mists")]
#[test]
fn row_five_of_the_shopping_tooltip_is_small() {
    setup_full_env()
        .exec(
            r#"
            ShoppingTooltip1:SetOwner(UIParent, "ANCHOR_NONE")
            assert(ShoppingTooltip1TextLeft4 and not ShoppingTooltip1TextLeft5, "four template rows")
            for index = 1, 6 do ShoppingTooltip1:AddDoubleLine("left " .. index, "right " .. index) end
            ShoppingTooltip1:Show()
            for index = 5, 6 do
                local left = _G["ShoppingTooltip1TextLeft" .. index]:GetFontObject()
                local right = _G["ShoppingTooltip1TextRight" .. index]:GetFontObject()
                assert(left == GameTooltipTextSmall, "left row " .. index)
                assert(right == GameFontHighlightSmall, "right row " .. index)
            end
            "#,
        )
        .unwrap();
}
