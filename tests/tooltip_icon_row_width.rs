//! A wrapped tooltip row with inline icons is as wide as its text and its icons.
//! Wrath has no `GameTooltip_AddMoneyLine`.
#![cfg(all(feature = "gui", not(feature = "client-wrath")))]

mod tooltip_full_env_helpers;

use tooltip_full_env_helpers::setup_full_env;
use wow_ui_sim::render::WowFontSystem;

/// The three coins and their amounts of the stock money line stay on one line.
#[test]
fn the_stock_money_line_is_on_one_row() {
    let env = setup_full_env();
    let fonts = std::rc::Rc::new(std::cell::RefCell::new(WowFontSystem::new()));
    env.set_font_system(fonts);
    env.exec(
        r#"
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        GameTooltip:SetPoint("CENTER")
        GameTooltip_AddMoneyLine(GameTooltip, 12345)
        GameTooltip:Show()
        local row = GameTooltipTextLeft1
        assert(select(2, row:GetText():gsub("|A", "")) + select(2, row:GetText():gsub("|T", "")) == 3,
            row:GetText())
        local wrapped, width = row:GetHeight(), GameTooltip:GetWidth()
        GameTooltip:ClearLines()
        GameTooltip:AddLine("1 23 45", 1, 1, 1)
        GameTooltip:Show()
        local plain = row:GetHeight()
        assert(wrapped < 1.5 * plain, "money line " .. wrapped .. ", plain line " .. plain)
        assert(width > GameTooltip:GetWidth() + 3 * 12, "width with icons " .. width)
        "#,
    )
    .unwrap();
}
