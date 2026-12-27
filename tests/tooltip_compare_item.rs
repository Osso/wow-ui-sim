//! The comparison tooltips of the stock `GameTooltip_ShowCompareItem`: clean room answer 339,
//! VERIFIED on Mists, INFERRED on Era, Anniversary and Wrath. See `docs/specs/classic-item-tooltips.md`.
#![cfg(any(classic_client_api, feature = "client-wrath"))]

use crate::common;
use wow_ui_sim::c_api::item_tooltip::{ItemTooltipInput, ItemTooltipStat};
use wow_ui_sim::items::get_item;
use wow_ui_sim::lua_api::WowLuaEnv;

const HELPERS: &str = r#"
    FIRST, SECOND = ShoppingTooltip1, ShoppingTooltip2
    RUNED_RING, FREEZING_BAND, DEFIAS_RING = 862, 942, 1076
    MAIN_HAND_SWORD, ONE_HAND_SWORD, BUCKLER, TWO_HAND_SWORD = 25, 727, 1166, 2489
    for slot = 1, 19 do A_Admin.UnequipItem(slot) end

    function Rows(tooltip)
        local rows = {}
        for index = 1, tooltip:NumLines() do
            rows[index] = _G[tooltip:GetName() .. "TextLeft" .. index]:GetText()
        end
        return rows
    end
    function Change(sign, amount)
        if not TOOLTIP_ITEM_COMPARE_FORMAT then -- Wrath
            return (sign == "+" and "|cff1aff1a" or "|cffff1a1a") .. sign .. amount .. "|r Stamina"
        end
        local color = sign == "+" and INCREASE_STAT_COLOR or DECREASE_STAT_COLOR
        return TOOLTIP_ITEM_COMPARE_FORMAT:format(
            color:GenerateHexColor(), sign:byte(), tostring(amount), "Stamina")
    end
    function Compare(id)
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        GameTooltip:SetPoint("CENTER")
        GameTooltip:SetHyperlink("item:" .. id)
        GameTooltip_ShowCompareItem(GameTooltip)
    end
    -- The worn item of a tooltip and its rows of changes; no change means no rows.
    function ExpectWorn(tooltip, id, ...)
        local rows, tail = Rows(tooltip), { ... }
        local text = table.concat(rows, " / ")
        assert(tooltip:IsVisible() and rows[1] == CURRENTLY_EQUIPPED, text)
        assert(rows[2] == GetItemInfo(id), text)
        for index, row in ipairs(tail) do
            assert(rows[#rows - #tail + index] == row, text .. " without " .. row)
        end
        if #tail == 0 then
            assert(not text:find(ITEM_DELTA_DESCRIPTION, 1, true), text)
            local combined = ITEM_DELTA_MULTIPLE_COMPARISON_DESCRIPTION
            assert(not combined or not text:find(combined, 1, true), text)
        end
    end
    function ExpectHidden(tooltip)
        assert(not tooltip:IsShown(), table.concat(Rows(tooltip), " / "))
    end
"#;

/// The stamina that the host supplies for each item.
const STAMINA: [(u32, i32); 7] = [
    (862, 5),
    (942, 9),
    (1076, 7),
    (25, 3),
    (727, 10),
    (1166, 4),
    (2489, 6),
];

fn env() -> WowLuaEnv {
    let env = common::panel_fixtures::setup_env();
    for (id, amount) in STAMINA {
        let level = get_item(id).expect("item").item_level;
        let stat = ItemTooltipStat {
            label: "Stamina".to_owned(),
            amount,
        };
        let input = ItemTooltipInput {
            stats: vec![stat],
            ..Default::default()
        };
        let state = env.state();
        state
            .borrow_mut()
            .item_tooltip_inputs
            .insert((id, level), input);
    }
    env.exec(HELPERS).expect("install the helpers");
    env
}

#[test]
fn a_ring_compares_with_each_worn_ring() {
    env()
        .exec(
            r#"
            A_Admin.EquipItem(11, RUNED_RING)
            Compare(DEFIAS_RING)
            ExpectWorn(FIRST, RUNED_RING, " ", ITEM_DELTA_DESCRIPTION, Change("+", 2))
            ExpectHidden(SECOND)

            A_Admin.EquipItem(12, FREEZING_BAND)
            Compare(DEFIAS_RING)
            ExpectWorn(FIRST, FREEZING_BAND, " ", ITEM_DELTA_DESCRIPTION, Change("-", 2))
            ExpectWorn(SECOND, RUNED_RING, " ", ITEM_DELTA_DESCRIPTION, Change("+", 2))
            "#,
        )
        .unwrap();
}

#[test]
fn an_item_without_a_change_has_no_change_rows() {
    env()
        .exec(
            r#"
            A_Admin.EquipItem(11, RUNED_RING)
            Compare(RUNED_RING)
            ExpectWorn(FIRST, RUNED_RING)
            "#,
        )
        .unwrap();
}

#[test]
fn a_two_hander_compares_with_both_hands() {
    env()
        .exec(
            r#"
            A_Admin.EquipItem(16, MAIN_HAND_SWORD)
            A_Admin.EquipItem(17, BUCKLER)
            Compare(TWO_HAND_SWORD)
            if ITEM_DELTA_MULTIPLE_COMPARISON_DESCRIPTION then
                ExpectWorn(FIRST, MAIN_HAND_SWORD,
                    " ", ITEM_DELTA_MULTIPLE_COMPARISON_DESCRIPTION, Change("-", 1))
                ExpectWorn(SECOND, BUCKLER)
            else -- Wrath: each tooltip has the change for its own item.
                ExpectWorn(FIRST, MAIN_HAND_SWORD, " ", ITEM_DELTA_DESCRIPTION, Change("+", 3))
                ExpectWorn(SECOND, BUCKLER, " ", ITEM_DELTA_DESCRIPTION, Change("+", 2))
            end

            A_Admin.UnequipItem(16)
            Compare(TWO_HAND_SWORD)
            ExpectWorn(FIRST, BUCKLER, " ", ITEM_DELTA_DESCRIPTION, Change("+", 2))
            ExpectHidden(SECOND)
            "#,
        )
        .unwrap();
}

#[test]
fn a_hand_item_compares_with_the_hands_that_can_hold_it() {
    env()
        .exec(
            r#"
            A_Admin.EquipItem(16, ONE_HAND_SWORD)
            A_Admin.EquipItem(17, BUCKLER)
            Compare(MAIN_HAND_SWORD)
            ExpectWorn(FIRST, ONE_HAND_SWORD, " ", ITEM_DELTA_DESCRIPTION, Change("-", 7))
            ExpectHidden(SECOND)

            A_Admin.EquipItem(16, MAIN_HAND_SWORD)
            A_Admin.LearnSpell(674)
            Compare(ONE_HAND_SWORD)
            ExpectWorn(FIRST, MAIN_HAND_SWORD, " ", ITEM_DELTA_DESCRIPTION, Change("+", 7))
            ExpectWorn(SECOND, BUCKLER, " ", ITEM_DELTA_DESCRIPTION, Change("+", 6))

            -- A worn two-hander is replaced also by an off hand item.
            A_Admin.UnequipItem(17)
            A_Admin.EquipItem(16, TWO_HAND_SWORD)
            Compare(BUCKLER)
            ExpectWorn(FIRST, TWO_HAND_SWORD, " ", ITEM_DELTA_DESCRIPTION, Change("-", 2))
            ExpectHidden(SECOND)
            "#,
        )
        .unwrap();
}

#[test]
fn nothing_worn_gives_no_comparison_and_keeps_the_tooltips() {
    env()
        .exec(
            r#"
            Compare(DEFIAS_RING)
            ExpectHidden(FIRST)
            ExpectHidden(SECOND)

            FIRST:SetOwner(UIParent, "ANCHOR_NONE")
            FIRST:SetText("Old text")
            if FIRST.SetCompareItem then
                local first, second = FIRST:SetCompareItem(SECOND, GameTooltip)
                assert(first == false and second == false)
            else
                local _, link = GameTooltip:GetItem()
                assert(FIRST:SetHyperlinkCompareItem(link, 1, 1, GameTooltip) == false)
            end
            assert(FIRST:IsShown() and Rows(FIRST)[1] == "Old text")

            -- A bag is not worn in a compared slot, also with a two-hander in hand.
            A_Admin.EquipItem(16, TWO_HAND_SWORD)
            Compare(4500)
            ExpectHidden(FIRST)
            "#,
        )
        .unwrap();
}

#[cfg(classic_client_api)]
#[test]
fn the_item_script_runs_once_before_the_change_rows() {
    env()
        .exec(
            r#"
            A_Admin.EquipItem(11, RUNED_RING)
            Compare(DEFIAS_RING)
            local seen = {}
            FIRST:HookScript("OnTooltipSetItem", function(self)
                seen[#seen + 1] = self:NumLines()
                assert(select(2, self:GetItem()) == GetInventoryItemLink("player", 11))
            end)
            assert(FIRST:SetCompareItem(SECOND, GameTooltip) == true)
            assert(#seen == 1 and FIRST:NumLines() == seen[1] + 3, seen[1])
            assert(FIRST:GetOwner() == GameTooltip)
            "#,
        )
        .unwrap();
}

#[cfg(classic_client_api)]
#[test]
fn the_arguments_must_be_tooltips() {
    env()
        .exec(
            r#"
            local usage = "Usage: ShoppingTooltip1:SetCompareItem(shoppingTooltipTwo, primaryMouseover)"
            local function fails(...)
                local ok, message = pcall(FIRST.SetCompareItem, FIRST, ...)
                assert(not ok)
                return message
            end
            assert(fails():find(usage, 1, true))
            assert(fails(SECOND):find(usage, 1, true))
            assert(fails("ShoppingTooltip2", GameTooltip):find(usage, 1, true))
            fails(SECOND, UIParent)
            "#,
        )
        .unwrap();
}
