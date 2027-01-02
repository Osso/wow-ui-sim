//! New tooltip rows: their pairs (docs/specs/tooltip-named-rows.md) and the Font object of the last
//! row on their side (docs/specs/tooltip-measured-row-heights.md). Clean room answer 391: VERIFIED on Retail,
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

/// Clean room answer 700: a left and a right FontString for each row, one hidden pair ahead.
#[test]
fn a_row_has_both_font_strings_and_the_next_pair_waits() {
    setup_full_env()
        .exec(
            r#"
            local tip = CreateFrame("GameTooltip", "RowPairTip", UIParent, "GameTooltipTemplate")
            tip:SetOwner(UIParent, "ANCHOR_NONE")
            local function pair(row) return _G["RowPairTipTextLeft" .. row], _G["RowPairTipTextRight" .. row] end
            local rows = 0
            while pair(rows + 1) do rows = rows + 1 end
            for index = 1, rows - 1 do tip:AddLine("left " .. index) end
            assert(not pair(rows + 1), "the template rows are enough")
            tip:AddLine("left " .. rows)
            local left, right = pair(rows + 1)
            assert(left and right and not pair(rows + 2), "one pair ahead")
            assert(not left:IsShown() and not right:IsShown(), "a new pair is hidden")
            tip:AddLine("next")
            assert(left:IsShown() and left:GetText() == "next", tostring(left:GetText()))
            assert(not right:IsShown() and not right:GetText(), "no right text")
            tip:ClearLines()
            assert(not left:IsShown() and not left:GetText(), "an empty row")
            for index = 1, rows + 1 do tip:AddDoubleLine("left " .. index, "right " .. index) end
            local sameLeft, sameRight = pair(rows + 1)
            assert(sameLeft == left and sameRight == right, "the same objects")
            assert(right:IsShown() and right:GetText() == "right " .. rows + 1)
            "#,
        )
        .unwrap();
}

#[test]
fn the_rows_of_a_tooltip_without_a_name_have_the_type_name() {
    setup_full_env()
        .exec(
            r#"
            local global = GameTooltipTextLeft1
            local tip = CreateFrame("GameTooltip", nil, UIParent, "GameTooltipTemplate")
            tip:SetOwner(UIParent, "ANCHOR_NONE")
            for index = 1, 40 do tip:AddLine("left " .. index) end
            local names = {}
            for _, region in ipairs({ tip:GetRegions() }) do names[region:GetName() or ""] = true end
            assert(names.GameTooltipTextLeft40 and names.GameTooltipTextRight40, "names of row 40")
            assert(GameTooltipTextLeft1 == global and global:GetParent() == GameTooltip)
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
