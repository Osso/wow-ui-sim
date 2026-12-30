//! `GetItemCount` counts bank items only when the caller asks for them.
//! See `docs/specs/item-count.md`.

use crate::common;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{BagItem, EquippedItem};

const LINEN_CLOTH: u32 = 2589;
/// Ice Deflector: `ItemEffect.Charges` is -5, unstackable, in every client build.
const ICE_DEFLECTOR: u32 = 4386;
/// Flare Gun: ten positive charges, unstackable, in every client build.
const FLARE_GUN: u32 = 8051;
const COPPER_AXE: u32 = 2845;
/// Traveler's Backpack.
const SPARE_BAG: u32 = 4500;

const MODERN: bool = cfg!(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
));
/// First bank tab of the modern clients, first bank bag of the classic ones.
const BANK_BAG: i32 = if MODERN { 6 } else { 5 };
const ACCOUNT_TAB: i32 = if cfg!(any(feature = "client-ptr", feature = "client-wowforever")) {
    15
} else {
    12
};

fn stack(item_id: u32, stack_count: i32) -> BagItem {
    BagItem {
        owned_identity: None,
        item_id,
        stack_count,
        hyperlink: None,
        durability: None,
        applied_transmog: None,
    }
}

fn worn(item_id: u32) -> EquippedItem {
    EquippedItem::new(item_id)
}

/// 3 + 4 cloth in the bags, 20 in the bank and, on modern clients, 100 in the
/// account bank.
fn fill_with_cloth(env: &WowLuaEnv) {
    let state = env.state();
    let mut sim = state.borrow_mut();
    sim.bag_items.clear();
    sim.bag_items.insert((0, 1), stack(LINEN_CLOTH, 3));
    sim.bag_items.insert((4, 2), stack(LINEN_CLOTH, 4));
    sim.bag_items.insert((BANK_BAG, 1), stack(LINEN_CLOTH, 20));
    if MODERN {
        sim.bag_items
            .insert((ACCOUNT_TAB, 1), stack(LINEN_CLOTH, 100));
    }
}

fn count(env: &WowLuaEnv, arguments: &str) -> i32 {
    env.eval(&format!("return C_Item.GetItemCount({arguments})"))
        .unwrap()
}

#[test]
fn bank_items_count_only_on_request() {
    let env = WowLuaEnv::new().unwrap();
    fill_with_cloth(&env);
    let account = if MODERN { 100 } else { 0 };
    assert_eq!(count(&env, "2589"), 7);
    assert_eq!(count(&env, "2589, false, false, true, false"), 7);
    assert_eq!(count(&env, "2589, true"), 27);
    assert_eq!(count(&env, "2589, false, false, false, true"), 7 + account);
    assert_eq!(count(&env, "2589, true, false, true, true"), 27 + account);
}

/// Each bank tab name of the client's `Enum.BagIndex` counts in its own bank.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn every_named_bank_tab_counts_in_its_own_bank() {
    let env = WowLuaEnv::new().unwrap();
    let tabs: String = env
        .eval(
            "local tabs = {} \
             for name, bag in pairs(Enum.BagIndex) do \
                 local bank = name:match('^(%a+)BankTab_%d+$') \
                 if bank then tabs[#tabs + 1] = bank .. ' ' .. bag end \
             end \
             return table.concat(tabs, ',')",
        )
        .unwrap();
    let expected = if cfg!(feature = "client-retail") {
        11
    } else {
        18
    };
    assert_eq!(tabs.split(',').count(), expected, "{tabs}");
    for tab in tabs.split(',') {
        let (bank, bag) = tab.split_once(' ').unwrap();
        {
            let mut sim = env.state().borrow_mut();
            sim.bag_items.clear();
            sim.bag_items
                .insert((bag.parse().unwrap(), 1), stack(LINEN_CLOTH, 20));
        }
        let (character, account) = if bank == "Character" {
            (20, 0)
        } else {
            (0, 20)
        };
        assert_eq!(count(&env, "2589"), 0, "{tab}");
        assert_eq!(count(&env, "2589, true"), character, "{tab}");
        assert_eq!(
            count(&env, "2589, false, false, false, true"),
            account,
            "{tab}"
        );
    }
}

/// Clean-room 99: only an unstackable item that its last charge destroys counts by
/// charges. The Flare Gun keeps itself after its ten charges.
#[test]
fn uses_count_the_charges_of_a_destroyed_item() {
    let env = WowLuaEnv::new().unwrap();
    {
        let state = env.state();
        let mut sim = state.borrow_mut();
        sim.bag_items.clear();
        sim.bag_items.insert((0, 1), stack(ICE_DEFLECTOR, 1));
        sim.bag_items.insert((1, 1), stack(ICE_DEFLECTOR, 1));
        sim.bag_items.insert((0, 2), stack(LINEN_CLOTH, 6));
        sim.bag_items.insert((0, 3), stack(FLARE_GUN, 1));
    }
    assert_eq!(count(&env, "4386"), 2);
    assert_eq!(count(&env, "4386, false, true"), 10);
    assert_eq!(count(&env, "2589, false, true"), 6, "cloth has no charges");
    assert_eq!(count(&env, "8051, false, true"), 1, "positive charges");
}

/// INFERRED from clean-room 99: the charge scan does not read the bank.
#[test]
fn charges_of_a_bank_item_do_not_count() {
    let env = WowLuaEnv::new().unwrap();
    {
        let state = env.state();
        let mut sim = state.borrow_mut();
        sim.bag_items.clear();
        sim.bag_items.insert((BANK_BAG, 1), stack(ICE_DEFLECTOR, 1));
    }
    assert_eq!(count(&env, "4386, true"), 1);
    assert_eq!(count(&env, "4386, true, true"), 0);
    let state = env.state();
    let carried = stack(ICE_DEFLECTOR, 1);
    state.borrow_mut().bag_items.insert((0, 1), carried);
    assert_eq!(count(&env, "4386, true"), 2);
    assert_eq!(count(&env, "4386, true, true"), 5);
}

/// The default character wears Traveler's Backpacks: two on Retail and PTR, four on
/// the other clients.
#[test]
fn equipped_bags_count_as_carried() {
    let env = WowLuaEnv::new().unwrap();
    env.state().borrow_mut().bag_items.clear();
    let two = cfg!(any(feature = "client-retail", feature = "client-ptr"));
    assert_eq!(count(&env, "4500"), if two { 2 } else { 4 });
}

#[test]
fn worn_items_count_as_carried() {
    let env = WowLuaEnv::new().unwrap();
    {
        let state = env.state();
        let mut sim = state.borrow_mut();
        sim.bag_items.clear();
        sim.player.equipped_items.insert(16, worn(COPPER_AXE));
        sim.bag_items.insert((0, 1), stack(COPPER_AXE, 1));
    }
    assert_eq!(count(&env, "2845"), 2);
}

/// The main bank is container -1 and the keyring is container -2.
#[cfg(any(
    feature = "client-mists",
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn classic_bank_slots_and_bank_bags_are_bank_items() {
    let env = WowLuaEnv::new().unwrap();
    {
        let state = env.state();
        let mut sim = state.borrow_mut();
        sim.bag_items.clear();
        sim.bag_items.insert((-1, 1), stack(LINEN_CLOTH, 20));
        sim.bag_items.insert((-2, 1), stack(LINEN_CLOTH, 1));
        let bank_bag = sim.bag_info.get_mut(&BANK_BAG).unwrap();
        bank_bag.item_id = Some(SPARE_BAG);
    }
    assert_eq!(count(&env, "2589"), 1);
    assert_eq!(count(&env, "2589, true"), 21);
    assert_eq!(count(&env, "4500"), 4, "the four carried bags");
    assert_eq!(count(&env, "4500, true"), 5, "and the bag in the bank slot");
}

/// Wrath has no `ItemUtil`; add-ons use the global there.
#[cfg(feature = "client-wrath")]
#[test]
fn wrath_global_takes_the_bank_argument() {
    let env = WowLuaEnv::new().unwrap();
    fill_with_cloth(&env);
    let counts: (i32, i32) = env
        .eval("return GetItemCount(2589), GetItemCount(2589, true)")
        .unwrap();
    assert_eq!(counts, (7, 27));
}

/// Original `ItemUtil.GetCraftingReagentCount`: bank always, account bank unless
/// the caller wants the character's own items.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn original_crafting_reagent_count_reads_the_banks() {
    let env = WowLuaEnv::new().unwrap();
    common::load_game_startup_inventory(&env);
    fill_with_cloth(&env);
    let counts: (i32, i32) = env
        .eval(
            "return ItemUtil.GetCraftingReagentCount(2589, true), \
             ItemUtil.GetCraftingReagentCount(2589)",
        )
        .unwrap();
    // A live Forever realm has rule 211, CraftFromBankRestricted.
    let expected = if cfg!(feature = "client-wowforever") {
        (7, 7)
    } else {
        (27, if MODERN { 127 } else { 27 })
    };
    assert_eq!(counts, expected);
}
