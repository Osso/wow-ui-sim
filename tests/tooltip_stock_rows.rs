//! Stock frames that sit on tooltip rows stay at their row and inside the tooltip
//! (docs/specs/tooltip-attachments.md). Consumers: `SetTooltipMoney`,
//! `GameTooltip_ShowProgressBar` through `GameTooltip_InsertFrame`, and `ItemRefTooltip`.
#![cfg(all(feature = "gui", not(feature = "client-wrath")))]

mod tooltip_full_env_helpers;

use tooltip_full_env_helpers::setup_full_env;

#[test]
fn stock_money_and_progress_frames_stay_on_their_rows() {
    let env = setup_full_env();
    env.exec(
        r#"
        local tip = GameTooltip
        tip:SetOwner(UIParent, "ANCHOR_NONE")
        tip:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 100, -100)
        tip:AddLine("Title")
        tip:AddLine("Above the money")
        SetTooltipMoney(tip, 12345)
        local moneyRow = tip:NumLines()
        tip:AddLine("Below the money")
        local above = tip:NumLines()
        GameTooltip_ShowProgressBar(tip, 0, 100, 40, "40%")
        tip:AddLine("Below the bar")
        local below = tip:NumLines()
        tip:Show()

        local function inside(frame, label)
            local left = frame:GetLeft() - tip:GetLeft()
            assert(math.abs(left - 10) < 0.05, label .. " left " .. left)
            assert(frame:GetRight() <= tip:GetRight() - 10, label .. " is wider than the rows")
        end
        local function line(index) return _G["GameTooltipTextLeft" .. index] end

        local money = GameTooltipMoneyFrame1
        inside(money, "money")
        local _, moneyY = money:GetCenter()
        assert(moneyY < line(moneyRow - 1):GetBottom(), "money below the row above it")
        assert(moneyY > line(moneyRow + 1):GetTop(), "money above the row below it")

        local bar = tip.insertedFrames[#tip.insertedFrames]
        inside(bar, "bar")
        assert(bar:GetTop() <= line(above):GetBottom(), "bar below the row above it")
        assert(bar:GetBottom() >= line(below):GetTop() - 1, "bar above the row below it")
        "#,
    )
    .unwrap();
}

/// `ItemRef.xml` calls `SetPadding(16, 0)` for its close button. Retail, PTR and Forever have
/// `blizzard_item_ref_close_button_spacer_reserves_outward_right`.
#[cfg(classic_client_api)]
#[test]
fn the_item_ref_title_leaves_room_for_the_close_button() {
    let env = setup_full_env();
    // The measured text widths make the room.
    let fonts = wow_ui_sim::render::font::WowFontSystem::new();
    env.set_font_system(std::rc::Rc::new(std::cell::RefCell::new(fonts)));
    env.exec(
        r#"
        SetItemRef("item:19019", "[Thunderfury]", "LeftButton")
        assert(ItemRefTooltip:IsShown() and ItemRefTooltip:NumLines() > 0)
        local room = ItemRefTooltip:GetRight() - ItemRefTooltipTextLeft1:GetRight()
        assert(room >= 10 + 16, "room at the right of the title: " .. room)
        "#,
    )
    .unwrap();
}
