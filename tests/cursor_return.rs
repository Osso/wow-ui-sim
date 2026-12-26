//! A canceled or replaced drag returns the held item or copper (`docs/specs/cursor-item-transfer.md`).

use std::collections::BTreeMap;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{CursorInfo, CursorItemOrigin};

/// Copper Bars in the bag and the bank, a Worn Shortsword in the bag, another worn item.
const SETUP: &str = r#"
    container = C_Container or _G
    pickupSpell = (C_Spell and C_Spell.PickupSpell) or PickupSpell
    bank = (Enum and Enum.BagIndex and Enum.BagIndex.CharacterBankTab_1) or -1
    ClearCursor()
    A_Admin.ClearBags()
    A_Admin.SetMoney(1000)
    A_Admin.EquipItem(16, 2092)
    A_Admin.AddBagItem(0, 1, 2840, 8)
    A_Admin.AddBagItem(0, 2, 25, 1)
    A_Admin.AddBagItem(bank, 1, 2840, 5)
"#;

const HELD: [&str; 5] = [
    "container.PickupContainerItem(0, 1)",
    "PickupInventoryItem(16)",
    "container.SplitContainerItem(0, 1, 3)",
    "container.PickupContainerItem(bank, 1)",
    "PickupPlayerMoney(400)",
];

const NEXT: [&str; 8] = [
    "PickupPlayerMoney(100)",
    "PickupPlayerMoney(700)",
    "pickupSpell(6603)",
    "PickupMacro(1)",
    "if C_Item and C_Item.PickupItem then C_Item.PickupItem(1728) end",
    "container.PickupContainerItem(0, 2)",
    "PickupInventoryItem(16)",
    "container.SplitContainerItem(0, 1, 3)",
];

fn supplied_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    env.exec(SETUP).unwrap();
    env
}

/// The count of each owned item and the copper of wallet and cursor. A held item is still
/// in its slot (clean room 172), so the cursor adds no item.
fn property(env: &WowLuaEnv) -> (BTreeMap<u32, i32>, i64) {
    let sim = env.state().borrow();
    let mut items = BTreeMap::new();
    let stacks = sim.bag_items.values();
    for (item, count) in stacks.map(|item| (item.item_id, item.stack_count)) {
        *items.entry(item).or_default() += count;
    }
    for item in sim.player.equipped_items.values() {
        *items.entry(item.item_id).or_default() += 1;
    }
    let mut copper = sim.player.money;
    if let Some(CursorInfo::Money { copper: held }) = &sim.cursor_item {
        copper += *held as i64;
    }
    (items, copper)
}

fn places(env: &WowLuaEnv) -> (BTreeMap<(i32, i32), (u32, i32)>, Option<u32>, i64) {
    let sim = env.state().borrow();
    let bags = sim
        .bag_items
        .iter()
        .map(|(place, item)| (*place, (item.item_id, item.stack_count)))
        .collect();
    let worn = sim.player.equipped_items.get(&16);
    (bags, worn.map(|item| item.item_id), sim.player.money)
}

fn holds_something(env: &WowLuaEnv) -> bool {
    env.state().borrow().cursor_item.is_some()
}

#[test]
fn a_held_item_stays_in_its_place_and_copper_comes_back() {
    for held in HELD {
        let env = supplied_env();
        let before = places(&env);
        env.exec(held).unwrap();
        assert!(holds_something(&env), "{held}");
        let is_copper = held.starts_with("PickupPlayerMoney");
        assert_eq!(places(&env) != before, is_copper, "{held}");
        env.exec("ClearCursor()").unwrap();
        assert!(!holds_something(&env), "{held}");
        assert_eq!(places(&env), before, "{held}");
    }
}

#[test]
fn a_new_pickup_with_a_full_cursor_loses_and_doubles_nothing() {
    for held in HELD {
        for next in NEXT {
            let env = supplied_env();
            let before = property(&env);
            for step in [held, next, "ClearCursor()"] {
                env.exec(step).unwrap();
                assert_eq!(property(&env), before, "{held}; {next}: after {step}");
            }
        }
    }
}

#[test]
fn a_displaced_item_goes_to_the_slot_of_the_dropped_item() {
    let env = supplied_env();
    env.exec("container.PickupContainerItem(0, 1); container.PickupContainerItem(0, 2)")
        .unwrap();
    assert!(!holds_something(&env));
    let (bags, ..) = places(&env);
    assert_eq!(bags[&(0, 1)], (25, 1));
    assert_eq!(bags[&(0, 2)], (2840, 8));
}

#[test]
fn delete_cursor_item_still_destroys_the_held_part() {
    let env = supplied_env();
    env.exec("container.SplitContainerItem(0, 1, 3); DeleteCursorItem(); ClearCursor()")
        .unwrap();
    assert!(!holds_something(&env));
    assert_eq!(places(&env).0[&(0, 1)], (2840, 5));
}

#[test]
fn delete_cursor_item_keeps_held_copper() {
    let env = supplied_env();
    let before = property(&env);
    env.exec("PickupPlayerMoney(400); DeleteCursorItem()")
        .unwrap();
    assert!(holds_something(&env));
    assert_eq!(property(&env), before);
}

#[test]
fn each_copper_pickup_sends_one_money_event() {
    let env = supplied_env();
    env.exec(
        r#"
        local events = 0
        local watcher = CreateFrame("Frame")
        watcher:RegisterEvent("PLAYER_MONEY")
        watcher:SetScript("OnEvent", function() events = events + 1 end)
        PickupPlayerMoney(400)
        assert(events == 1 and GetMoney() == 600, events)
        PickupPlayerMoney(100)
        assert(events == 2 and GetMoney() == 900, events)
        "#,
    )
    .unwrap();
}

/// INFERRED: `SetTradeCurrency` leaves the copper in the wallet until the trade.
#[test]
fn copper_from_a_trade_offer_is_not_doubled() {
    let env = supplied_env();
    {
        let mut sim = env.state().borrow_mut();
        let trade = sim.active_trade.insert(Default::default());
        (trade.player_money, trade.deposited_money) = (100, 30);
        sim.player.money = 970;
    }
    env.exec(
        "local pickup = (C_TradeInfo and C_TradeInfo.PickupTradeMoney) or PickupTradeMoney; \
         pickup(40); assert(GetCursorMoney() == 40); ClearCursor()",
    )
    .unwrap();
    let sim = env.state().borrow();
    let trade = sim.active_trade.as_ref().unwrap();
    assert_eq!((trade.player_money, trade.deposited_money), (60, 0));
    assert_eq!(sim.player.money, 1000);
}

/// Era and Anniversary select no Blizzard_GuildBankUI TOC and register no guild bank globals.
/// An addon cannot place an action in combat.
#[cfg(not(feature = "client-wrath"))]
const REFUSED_PLACE: &str = r#"
    A_Admin.SetInCombat(true)
    function place() PlaceAction(1) end
    debug.setobjecttaint(place, "Addon")
    place()
"#;

#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_refused_action_place_returns_held_copper() {
    let env = supplied_env();
    let before = property(&env);
    env.exec("PickupPlayerMoney(400)").unwrap();
    assert!(holds_something(&env));
    env.exec(REFUSED_PLACE).unwrap();
    assert!(!holds_something(&env));
    assert_eq!(property(&env), before);
}

#[cfg(not(vanilla_client_api))]
mod guild_bank {
    use super::*;

    /// Nine Copper Bars in the first slot of an open guild bank; the cursor takes four.
    fn split_env() -> WowLuaEnv {
        let env = supplied_env();
        env.exec(
            r#"
            A_Admin.ClearGuildBank()
            A_Admin.ClearGuildBankTabs()
            A_Admin.AddGuildBankTab("Supplies", "", true, false, 4, 4, false)
            A_Admin.AddGuildBankItem(1, 1, 2840, 9)
            "#,
        )
        .unwrap();
        env.state().borrow_mut().guild_bank_frame_open = true;
        env.exec("SplitGuildBankItem(1, 1, 4)").unwrap();
        env
    }

    #[test]
    fn a_canceled_split_returns_to_its_slot() {
        let env = split_env();
        {
            let sim = env.state().borrow();
            assert_eq!(sim.guild_bank_items[&(1, 1)].stack_count, 5);
            assert_eq!(sim.guild_bank_tabs[0].remaining_withdrawals, 3);
        }
        env.exec("ClearCursor()").unwrap();
        assert!(!holds_something(&env));
        let sim = env.state().borrow();
        assert_eq!(sim.guild_bank_items[&(1, 1)].stack_count, 9);
        assert_eq!(sim.guild_bank_tabs[0].remaining_withdrawals, 4);
    }

    /// INFERRED: the refused call clears the cursor (clean room answer 315, A) as `ClearCursor` does,
    /// so the part of the stack goes back.
    #[cfg(not(feature = "client-wrath"))]
    #[test]
    fn a_refused_action_place_returns_the_split() {
        let env = split_env();
        env.exec(REFUSED_PLACE).unwrap();
        assert!(!holds_something(&env));
        assert_eq!(
            env.state().borrow().guild_bank_items[&(1, 1)].stack_count,
            9
        );
    }

    /// INFERRED: the cursor keeps an item that has no place to go back to.
    #[test]
    fn a_split_without_a_free_place_stays_on_the_cursor() {
        let env = split_env();
        env.exec("A_Admin.AddGuildBankItem(1, 1, 25, 1)").unwrap();
        let before = property(&env);
        for call in [
            "ClearCursor()",
            "PickupPlayerMoney(100)",
            "pickupSpell(6603)",
        ] {
            env.exec(call).unwrap();
            assert_eq!(property(&env), before, "{call}");
            let held = env.state().borrow().cursor_item.clone();
            assert!(
                matches!(
                    held,
                    Some(CursorInfo::Item {
                        item_id: 2840,
                        stack_count: 4,
                        ..
                    })
                ),
                "{call}"
            );
        }
    }
}

#[test]
fn an_item_put_in_the_backpack_keeps_its_link_and_durability() {
    let env = supplied_env();
    let supplied = {
        let mut sim = env.state().borrow_mut();
        let item = sim.bag_items.get_mut(&(0, 2)).unwrap();
        item.hyperlink = Some("|cffffffff|Hitem:25:911|h[Worn Shortsword]|h|r".into());
        item.durability = Some((7, 20));
        (item.hyperlink.clone(), item.durability)
    };
    env.exec("container.PickupContainerItem(0, 2)").unwrap();
    assert!(holds_something(&env));
    env.exec("PutItemInBackpack()").unwrap();
    assert!(!holds_something(&env));
    let sim = env.state().borrow();
    let mut stacks = sim.bag_items.values();
    let sword = stacks.find(|item| item.item_id == 25).unwrap();
    assert_eq!((sword.hyperlink.clone(), sword.durability), supplied);
}

const DROPS: [&str; 7] = [
    "PutItemInBackpack()",
    "PutItemInBag(20)",
    "container.PickupContainerItem(0, 5)",
    "container.PickupContainerItem(0, 1)",
    "PickupInventoryItem(16)",
    "PickupInventoryItem(17)",
    "EquipCursorItem(17)",
];

/// INFERRED: an offer is not paid yet, so a drop without a purchase gives no item.
#[test]
fn a_drop_of_a_merchant_offer_gives_no_free_item() {
    for drop in DROPS {
        let env = supplied_env();
        let before = property(&env);
        env.state().borrow_mut().cursor_item = Some(CursorInfo::Item {
            owned_identity: None,
            item_id: 2092,
            stack_count: 1,
            origin: CursorItemOrigin::Merchant { index: 1 },
            applied_transmog: None,
        });
        for step in [drop, "ClearCursor()"] {
            env.exec(step).unwrap();
            assert_eq!(property(&env), before, "{drop}: after {step}");
        }
    }
}

/// INFERRED: an item that waits for the equip confirmation is still in its slot.
#[cfg(feature = "client-retail")]
#[test]
fn a_drop_of_a_staged_item_does_not_double_it() {
    use wow_ui_sim::c_api::item_spell::item_equip::OwnedItemEquipInputs;
    for drop in DROPS {
        let env = supplied_env();
        let before = property(&env);
        {
            let mut sim = env.state().borrow_mut();
            sim.bag_items.get_mut(&(0, 2)).unwrap().owned_identity = Some(41);
            let conversion = OwnedItemEquipInputs {
                account_conversion: true,
                // A bound item asks no binding question before the conversion.
                bound_marker: 1,
                ..Default::default()
            };
            sim.item_equip.inputs.insert(41, conversion);
        }
        env.exec("C_Item.EquipItemByName(25)").unwrap();
        assert!(holds_something(&env));
        env.exec(drop).unwrap();
        env.exec("ClearCursor()").unwrap();
        assert_eq!(property(&env), before, "{drop}");
    }
}
