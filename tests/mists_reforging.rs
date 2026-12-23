//! The Mists `Blizzard_ReforgingUI` over supplied item stats.
#![cfg(feature = "client-mists")]

use crate::common;
use common::panel_fixtures::{clear_recorded_lua_errors, recorded_lua_errors, setup_env};

/// Gnoll Casting Gloves with 200 Spirit and 100 Critical Strike in the slot.
const SETUP: &str = r#"
    A_Admin.ClearBags()
    A_Admin.SetMoney(100000)
    A_Admin.AddBagItem(0, 1, 892, 1)
    A_Admin.SetReforgeItemStat(892, 6, 200)
    A_Admin.SetReforgeItemStat(892, 32, 100)
    A_Admin.OpenReforge()
    assert(ReforgingFrame and ReforgingFrame:IsShown(), "reforging did not open")
    C_Container.PickupContainerItem(0, 1)
    ReforgingFrameItemButton:Click()
"#;

fn run(script: &'static str) {
    common::with_timeout(120, move || {
        let env = setup_env();
        clear_recorded_lua_errors(&env);
        env.exec(SETUP).unwrap();
        env.exec(script).unwrap();
        let errors = recorded_lua_errors(&env);
        assert!(
            errors.is_empty(),
            "ReforgingUI errors: {}",
            errors.join("\n")
        );
    });
}

#[test]
fn a_placed_item_lists_its_stats_and_the_missing_ones() {
    run(r#"
        assert(ReforgingFrameItemButton.name:GetText() == "Gnoll Casting Gloves")
        assert(ReforgingFrameLeftStat1.text:GetText() == "+200 Spirit")
        assert(ReforgingFrameLeftStat2.text:GetText() == "+100 Critical Strike")
        local sources = C_Reforge.GetSourceReforgeStats()
        assert(#sources == 2 and sources[1].statReduction == 80 and sources[2].statReduction == 40)
        local targets = C_Reforge.GetDestinationReforgeStats(32, 40)
        assert(#targets == 6 and C_Reforge.GetNumReforgeOptions() == 12)
        -- Spirit holds options 0..5, Critical Strike 6..11.
        assert(targets[1].stat == 13 and targets[1].reforgeID == 6)
        assert(GetContainerItemID(0, 1) == 892, "item left the bag")
        GameTooltip:SetOwner(ReforgingFrameItemButton, "ANCHOR_RIGHT")
        GameTooltip:SetReforgeItem()
        assert(GameTooltipTextLeft1:GetText() == "Gnoll Casting Gloves")
        assert(not ReforgingFrameReforgeButton:IsEnabled())
    "#);
}

#[test]
fn reforging_charges_the_fee_and_restoring_is_free() {
    run(r#"
        -- The gloves sell for 939: the fee is 1 gold.
        assert(select(6, C_Reforge.GetReforgeItemInfo()) == 10000)
        ReforgingFrameLeftStat2:Click()
        ReforgingFrameRightStat1:Click()
        assert(ReforgingFrameReforgeButton:IsEnabled())
        ReforgingFrameReforgeButton:Click()
        assert(C_Reforge.GetReforgeItemInfo() == 6, C_Reforge.GetReforgeItemInfo())
        assert(GetMoney() == 90000, GetMoney())
        local source, _, taken, target, _, added = C_Reforge.GetReforgeOptionInfo(6)
        assert(source == "Critical Strike" and target == "Dodge")
        assert(taken == 40 and added == 40)
        assert(#C_Reforge.GetSourceReforgeStats() == 0)
        C_Reforge.ReforgeItem(-1)
        assert(C_Reforge.GetReforgeItemInfo() == -1)
        assert(GetMoney() == 90000)
        C_Reforge.ReforgeItem(0)
        assert(C_Reforge.GetReforgeItemInfo() == 0 and GetMoney() == 80000)
        local first, _, amount, destination = C_Reforge.GetReforgeOptionInfo(0)
        assert(first == "Spirit" and destination == "Dodge" and amount == 80)
        HideUIPanel(ReforgingFrame)
        assert(select('#', C_Reforge.GetReforgeItemInfo()) == 0)
    "#);
}

/// Ruby Slippers sell for 36045; the Hearthstone has no vendor price.
#[test]
fn the_fee_is_the_vendor_price_or_ten_gold_without_one() {
    run(r#"
        local function fee(slot, item)
            A_Admin.AddBagItem(0, slot, item, 1)
            A_Admin.SetReforgeItemStat(item, 6, 200)
            A_Admin.SetReforgeItemStat(item, 32, 100)
            C_Container.PickupContainerItem(0, slot)
            C_Reforge.SetReforgeFromCursorItem()
            return select(6, C_Reforge.GetReforgeItemInfo())
        end
        assert(fee(2, 28585) == 36045)
        assert(fee(3, 6948) == 100000)
    "#);
}
