//! The worn items and the bag items of `C_TooltipComparison.GetItemComparisonInfo`: clean room answer
//! 392, b. See `docs/specs/tooltip-comparison.md`.
#![cfg(modern_retail_api)]

use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

const HELPERS: &str = r#"
    CHEST, OTHER_CHEST = 60, 193
    SILVER_RING, IRON_RING, THIRD_RING = 1116, 1319, 1449
    MAIN_HAND_SWORD, DAGGER, CUTLASS, SHIELD = 25, 2092, 851, 2362
    TWO_HAND_SWORD, BOW, HEARTHSTONE = 2489, 2504, 6948

    A_Admin.SetPlayerClass(2) -- a Paladin holds one two-hand weapon only
    A_Admin.SetPlayerLevel(60)
    A_Admin.ClearBags()
    for slot = 1, 19 do A_Admin.UnequipItem(slot) end

    function SetDualWield(allowed)
        A_Admin.SetGlobalObservations('{"dualWieldAllowed":' .. tostring(allowed) .. '}')
    end
    -- The method, the worn item and the additional items for a shown item.
    function Selected(shown)
        local info = C_TooltipComparison.GetItemComparisonInfo(shown)
        if not info then return "nothing" end
        local parts = { info.method .. ":" }
        table.insert(parts, info.item.hyperlink:match("item:(%d+)"))
        for _, item in ipairs(info.additionalItems) do
            table.insert(parts, item.hyperlink:match("item:(%d+)"))
        end
        return table.concat(parts, " ")
    end
    function Expect(shown, method, ...)
        if type(shown) == "number" then shown = { hyperlink = "item:" .. shown } end
        local expected = table.concat({ method .. ":", ... }, " ")
        local actual = Selected(shown)
        assert(actual == expected, actual .. " is not " .. expected)
    end
    function ExpectNothing(shown)
        local actual = Selected({ hyperlink = "item:" .. shown })
        assert(actual == "nothing", actual)
    end
    SINGLE, BOTH_HANDS, BAG_MAIN_HAND, BAG_OFF_HAND = 0, 1, 2, 3
"#;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(HELPERS).expect("install the helpers");
    env
}

#[test]
fn armor_and_jewelry_compare_with_the_worn_items_of_their_slots() {
    env()
        .exec(
            r#"
            ExpectNothing(CHEST)
            ExpectNothing(HEARTHSTONE)
            A_Admin.EquipItem(5, CHEST)
            Expect(OTHER_CHEST, SINGLE, CHEST)

            A_Admin.EquipItem(11, SILVER_RING)
            Expect(THIRD_RING, SINGLE, SILVER_RING)
            A_Admin.EquipItem(12, IRON_RING)
            Expect(THIRD_RING, SINGLE, IRON_RING, SILVER_RING)
            "#,
        )
        .unwrap();
}

/// The slots of the two professions are 20-22 and 23-25. WoW Forever has no such item types.
#[cfg(not(feature = "client-wowforever"))]
#[test]
fn a_profession_item_compares_with_the_worn_items_of_its_profession() {
    env()
        .exec(
            r#"
            local HAMMER, OTHER_HAMMER, PICK = 5956, 136350, 778
            local TOOLBOX, OTHER_TOOLBOX, HELMET = 191230, 191235, 198243
            for slot = 20, 30 do A_Admin.UnequipItem(slot) end
            ExpectNothing(OTHER_HAMMER)
            A_Admin.EquipItem(23, PICK)
            A_Admin.EquipItem(24, HELMET)
            ExpectNothing(OTHER_HAMMER)
            ExpectNothing(TOOLBOX)

            A_Admin.EquipItem(20, HAMMER)
            Expect(OTHER_HAMMER, SINGLE, HAMMER)
            ExpectNothing(TOOLBOX)
            A_Admin.EquipItem(21, TOOLBOX)
            Expect(OTHER_TOOLBOX, SINGLE, TOOLBOX)
            A_Admin.EquipItem(22, OTHER_TOOLBOX)
            Expect(TOOLBOX, SINGLE, OTHER_TOOLBOX, TOOLBOX)
            "#,
        )
        .unwrap();
}

#[test]
fn a_hand_item_compares_with_the_hands_that_can_hold_it() {
    env()
        .exec(
            r#"
            A_Admin.EquipItem(16, MAIN_HAND_SWORD)
            SetDualWield(false)
            Expect(DAGGER, SINGLE, MAIN_HAND_SWORD)
            ExpectNothing(SHIELD)
            A_Admin.EquipItem(17, SHIELD)
            Expect(DAGGER, SINGLE, MAIN_HAND_SWORD)
            Expect(SHIELD, SINGLE, SHIELD)
            SetDualWield(true)
            Expect(DAGGER, SINGLE, MAIN_HAND_SWORD, SHIELD)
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
            Expect(TWO_HAND_SWORD, BOTH_HANDS, MAIN_HAND_SWORD)
            A_Admin.EquipItem(17, SHIELD)
            Expect(TWO_HAND_SWORD, BOTH_HANDS, MAIN_HAND_SWORD, SHIELD)
            A_Admin.UnequipItem(16)
            Expect(TWO_HAND_SWORD, SINGLE, SHIELD)
            A_Admin.UnequipItem(17)
            A_Admin.EquipItem(16, TWO_HAND_SWORD)
            A_Admin.AddBagItem(0, 1, SHIELD)
            Expect(TWO_HAND_SWORD, SINGLE, TWO_HAND_SWORD)
            "#,
        )
        .unwrap();
}

#[test]
fn a_worn_two_hander_is_replaced_together_with_the_bag_items_for_the_other_hand() {
    env()
        .exec(
            r#"
            A_Admin.EquipItem(16, TWO_HAND_SWORD)
            SetDualWield(false)
            Expect(DAGGER, SINGLE, TWO_HAND_SWORD)
            Expect(SHIELD, SINGLE, TWO_HAND_SWORD)

            A_Admin.AddBagItem(0, 1, MAIN_HAND_SWORD)
            A_Admin.AddBagItem(0, 2, SHIELD)
            A_Admin.AddBagItem(0, 3, CUTLASS)
            A_Admin.AddBagItem(0, 4, TWO_HAND_SWORD)
            A_Admin.AddBagItem(0, 5, HEARTHSTONE)
            Expect(DAGGER, BAG_OFF_HAND, TWO_HAND_SWORD, SHIELD)
            Expect(SHIELD, BAG_MAIN_HAND, TWO_HAND_SWORD, CUTLASS, MAIN_HAND_SWORD)
            SetDualWield(true)
            Expect(DAGGER, BAG_MAIN_HAND, TWO_HAND_SWORD, CUTLASS, MAIN_HAND_SWORD, SHIELD)

            A_Admin.SetPlayerLevel(1) -- too low for the cutlass
            Expect(SHIELD, BAG_MAIN_HAND, TWO_HAND_SWORD, MAIN_HAND_SWORD)
            "#,
        )
        .unwrap();
}

#[test]
fn a_shown_bag_item_is_not_its_own_partner() {
    env()
        .exec(
            r#"
            SetDualWield(true)
            A_Admin.EquipItem(16, TWO_HAND_SWORD)
            A_Admin.AddBagItem(0, 1, DAGGER)
            local shown = { guid = C_Item.GetItemGUID({ bagID = 0, slotIndex = 1 }) }
            Expect(shown, SINGLE, TWO_HAND_SWORD)
            A_Admin.AddBagItem(0, 2, DAGGER)
            Expect(shown, BAG_MAIN_HAND, TWO_HAND_SWORD, DAGGER)
            "#,
        )
        .unwrap();
}

#[test]
fn a_bow_compares_with_the_ranged_slot_of_forever_and_the_main_hand_of_retail() {
    let env = env();
    let has_ranged_slot = matches!(ACTIVE, ClientProfile::WowForever);
    env.exec("A_Admin.EquipItem(16, MAIN_HAND_SWORD)").unwrap();
    if has_ranged_slot {
        env.exec("ExpectNothing(BOW); A_Admin.EquipItem(18, BOW); Expect(BOW, SINGLE, BOW)")
            .unwrap();
    } else {
        env.exec("Expect(BOW, BOTH_HANDS, MAIN_HAND_SWORD)")
            .unwrap();
    }
}

/// The stock manager shows the worn item with `C_TooltipInfo.GetItemByGUID(item.guid)`. A worn item is
/// bound, so it does not show the binding text of its template.
#[test]
fn the_selected_items_name_the_worn_and_the_carried_copy() {
    env()
        .exec(
            r#"
            local function ShowsSoulbound(item)
                for _, line in ipairs(C_TooltipInfo.GetItemByGUID(item.guid).lines) do
                    assert(line.leftText ~= ITEM_BIND_ON_PICKUP, "template text")
                    if line.leftText == ITEM_SOULBOUND then return true end
                end
            end
            -- Conservator Helm (bound when picked up) and Lionheart Helm: every client here has them.
            A_Admin.EquipItem(1, 12018)
            local head = C_TooltipComparison.GetItemComparisonInfo({ hyperlink = "item:12640" }).item
            assert(head.guid == C_Item.GetItemGUID({ equipmentSlotIndex = 1 }), tostring(head.guid))
            assert(ShowsSoulbound(head))

            SetDualWield(true)
            A_Admin.EquipItem(16, TWO_HAND_SWORD)
            A_Admin.AddBagItem(0, 2, DAGGER)
            local info = C_TooltipComparison.GetItemComparisonInfo({ hyperlink = "item:" .. DAGGER })
            local partner = C_Item.GetItemGUID({ bagID = 0, slotIndex = 2 })
            assert(info.additionalItems[1].guid == partner, tostring(info.additionalItems[1].guid))
            "#,
        )
        .unwrap();
}

/// A descriptor can carry the GUID that the host supplied for a worn item.
#[test]
fn a_supplied_guid_of_a_worn_item_names_that_item() {
    env()
        .exec(
            r#"
            local compare = C_TooltipComparison.GetItemComparisonInfo
            A_Admin.EquipItem(1, 12018)
            A_Admin.SetEquippedItemGUID(1, "Host-Head")
            local worn = compare({ hyperlink = "item:12640" }).item
            assert(worn.guid == "Host-Head", tostring(worn.guid))
            -- The link is of a chest: the GUID goes first.
            local shown = compare({ guid = "Host-Head", hyperlink = "item:" .. CHEST })
            assert(shown and shown.item.guid == "Host-Head", "the head slot")
            assert(not pcall(compare, { guid = "Host-Other" }))
            "#,
        )
        .unwrap();
}

/// The record of the worn item keeps the bonuses of its link, here a socket, for the change rows.
#[cfg(not(feature = "client-wowforever"))]
#[test]
fn the_bonuses_of_the_worn_copy_count_in_the_changes() {
    let env = env();
    env.exec("A_Admin.EquipItem(16, 206448)").unwrap();
    crate::common::load_color_globals(&env);
    let with_socket = Some("item:206448::::::::80:70:::1:523".to_owned());
    {
        let mut state = env.state().borrow_mut();
        let sword = state.player.equipped_items.get_mut(&16);
        sword.expect("worn sword").hyperlink = with_socket;
    }
    env.exec(
            r#"
            local shown = { hyperlink = "item:206448::::::::80:70:::" }
            local worn = C_TooltipComparison.GetItemComparisonInfo(shown).item
            local byCopy = C_TooltipComparison.GetItemComparisonDelta(shown, worn)
            local byLink = C_TooltipComparison.GetItemComparisonDelta(shown, { hyperlink = worn.hyperlink })
            assert(#byLink > 0 and table.concat(byCopy, "/") == table.concat(byLink, "/"),
                table.concat(byCopy, "/") .. " is not " .. table.concat(byLink, "/"))
            "#,
        )
        .unwrap();
}

/// 4130 has 12 dodge rating, which Forever shows as 1.0%; 10659 has none.
#[cfg(feature = "client-wowforever")]
#[test]
fn a_rating_of_forever_has_a_percent_row() {
    let env = WowLuaEnv::new().expect("Lua environment");
    crate::common::load_color_globals(&env);
    env.exec(
        r##"
        local dodge, other = {hyperlink = "item:4130"}, {hyperlink = "item:10659"}
        local function has(color, sign, ...)
            local wanted = TOOLTIP_ITEM_COMPARE_FORMAT_PERCENTAGE:format(
                color:GenerateHexColor(), sign:byte(), "1.0", ITEM_MOD_DODGE_RATING_SHORT)
            local rows = C_TooltipComparison.GetItemComparisonDelta(...)
            assert(tContains(rows, wanted), wanted .. " in " .. table.concat(rows, " / "))
        end
        has(INCREASE_STAT_COLOR, "+", dodge, other)
        has(DECREASE_STAT_COLOR, "-", other, dodge)
        "##,
    )
    .expect("the percent rows");
}
