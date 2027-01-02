//! A purchased or crafted item fills its stacks and then free slots (spec bag-placement).

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::BagItem;

const HEARTHSTONE: u32 = 6948;
const SPRING_WATER: u32 = 159;
const MONEY: i64 = 1_000_000;

type Slots = Vec<((i32, i32), u32, i32)>;

/// Bags with a Hearthstone in the first slot and one million copper.
fn env_with_hearthstone() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(&format!(
        "A_Admin.ClearBags()
        A_Admin.AddBagItem(0, 1, {HEARTHSTONE}, 1)
        A_Admin.SetMoney({MONEY})"
    ))
    .unwrap();
    env
}

/// Puts a Hearthstone into each free slot of the five general bags.
fn fill_bags(env: &WowLuaEnv) {
    let mut sim = env.state().borrow_mut();
    let sim = &mut *sim;
    for bag in 0..=4 {
        let last_slot = sim.bag_info.get(&bag).map_or(0, |info| info.num_slots);
        for slot in 1..=last_slot {
            sim.bag_items.entry((bag, slot)).or_insert(BagItem {
                item_id: HEARTHSTONE,
                stack_count: 1,
                hyperlink: None,
                durability: None,
                applied_transmog: None,
                owned_identity: None,
            });
        }
    }
}

fn bag_contents(env: &WowLuaEnv) -> Slots {
    let sim = env.state().borrow();
    let rows = sim.bag_items.iter();
    let mut slots: Slots = rows
        .map(|(&slot, item)| (slot, item.item_id, item.stack_count))
        .collect();
    slots.sort_unstable();
    slots
}

fn stack_limit(env: &WowLuaEnv, item_id: u32) -> i32 {
    let sim = env.state().borrow();
    let limit = sim.item_info(item_id).unwrap().stackable as i32;
    assert!(limit > 1, "item {item_id} must stack");
    limit
}

fn money(env: &WowLuaEnv) -> i64 {
    env.state().borrow().player.money
}

fn open_water_merchant(env: &WowLuaEnv) {
    env.exec(&format!(
        "A_Admin.SetMerchantItems({{{SPRING_WATER}}})
        A_Admin.SetMerchantOfferCost(1, 1, {{}}, {{}})
        A_Admin.OpenMerchant(false)"
    ))
    .unwrap();
}

#[test]
fn a_merchant_purchase_above_the_limit_makes_several_stacks() {
    let env = env_with_hearthstone();
    open_water_merchant(&env);
    let limit = stack_limit(&env, SPRING_WATER);
    env.exec(&format!(
        "A_Admin.AddBagItem(0, 2, {SPRING_WATER}, {})
        BuyMerchantItem(1, {})",
        limit - 3,
        limit + 4
    ))
    .unwrap();
    let expected = vec![
        ((0, 1), HEARTHSTONE, 1),
        ((0, 2), SPRING_WATER, limit),
        ((0, 3), SPRING_WATER, limit),
        ((0, 4), SPRING_WATER, 1),
    ];
    assert_eq!(bag_contents(&env), expected);
    assert_eq!(money(&env), MONEY - i64::from(limit + 4));
}

/// Listens to `UI_ERROR_MESSAGE`. `Errors` has a mark for each error with the text and, except
/// on Wrath, the number of a full inventory.
const ERROR_LISTENER: &str = r##"
    Errors = ""
    local frame = CreateFrame("Frame")
    frame:RegisterEvent("UI_ERROR_MESSAGE")
    frame:SetScript("OnEvent", function(_, _, ...)
        local text = select(select("#", ...), ...)
        local number = select("#", ...) == 2 and ... or LE_GAME_ERR_INV_FULL
        local isFull = text == ERR_INV_FULL and number == LE_GAME_ERR_INV_FULL
        Errors = Errors .. (isFull and "full " or "other ")
    end)
"##;

fn errors(env: &WowLuaEnv) -> String {
    env.eval("return Errors").unwrap()
}

#[test]
fn a_merchant_purchase_without_room_changes_nothing() {
    let env = env_with_hearthstone();
    open_water_merchant(&env);
    let limit = stack_limit(&env, SPRING_WATER);
    env.exec(&format!(
        "A_Admin.AddBagItem(0, 2, {SPRING_WATER}, {})",
        limit - 3
    ))
    .unwrap();
    fill_bags(&env);
    let before = bag_contents(&env);
    env.exec(ERROR_LISTENER).unwrap();
    env.exec("BuyMerchantItem(1, 4)").unwrap();
    assert_eq!(errors(&env), "full ");
    assert_eq!(bag_contents(&env), before);
    assert_eq!(money(&env), MONEY);
}

/// INFERRED: a full bag and a used slot refuse a held offer with the error of the server.
#[test]
fn a_dropped_offer_without_room_is_refused_with_an_error() {
    let env = env_with_hearthstone();
    open_water_merchant(&env);
    fill_bags(&env);
    let before = bag_contents(&env);
    env.exec(
        r##"
        Errors = {}
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("UI_ERROR_MESSAGE")
        frame:SetScript("OnEvent", function(_, _, ...)
            Errors[#Errors + 1] = select(select("#", ...), ...)
        end)
        local pickup = C_Container and C_Container.PickupContainerItem or PickupContainerItem
        PickupMerchantItem(1)
        assert(GetCursorInfo() == "merchant")
        PutItemInBackpack()
        assert(#Errors == 1 and Errors[1] == ERR_BAG_FULL, tostring(Errors[1]))
        assert(GetCursorInfo() == nil, "the cursor is empty")
        PickupMerchantItem(1)
        pickup(0, 1)
        assert(#Errors == 2 and Errors[2] == ERR_CANT_STACK, tostring(Errors[2]))
        "##,
    )
    .unwrap();
    assert_eq!(bag_contents(&env), before);
    assert_eq!(money(&env), MONEY);
}

/// Container -1 is the keyring on Forever and a bank on the other clients.
const BANK_CONTAINER: i32 = if cfg!(feature = "client-wowforever") {
    6
} else {
    -1
};

#[test]
fn stock_in_a_closed_bank_does_not_pay_an_item_cost() {
    let env = env_with_hearthstone();
    open_water_merchant(&env);
    env.exec(&format!(
        "A_Admin.SetMerchantOfferCost(1, 1, {{{{{HEARTHSTONE}, 2}}}}, {{}})"
    ))
    .unwrap();
    let stock = BagItem {
        item_id: HEARTHSTONE,
        stack_count: 5,
        hyperlink: None,
        durability: None,
        applied_transmog: None,
        owned_identity: None,
    };
    let bank_slot = (BANK_CONTAINER, 1);
    env.state().borrow_mut().bag_items.insert(bank_slot, stock);
    let before = bag_contents(&env);
    env.exec("BuyMerchantItem(1, 1)").unwrap();
    assert_eq!(bag_contents(&env), before);
    assert_eq!(money(&env), MONEY);

    // One more carried item pays; the bank keeps its stock.
    env.exec(&format!(
        "A_Admin.AddBagItem(0, 2, {HEARTHSTONE}, 1) BuyMerchantItem(1, 1)"
    ))
    .unwrap();
    let mut expected = vec![(bank_slot, HEARTHSTONE, 5), ((0, 3), SPRING_WATER, 1)];
    expected.sort_unstable();
    assert_eq!(bag_contents(&env), expected);
    assert_eq!(money(&env), MONEY - 1);
}

#[cfg(any(modern_retail_api, feature = "client-mists"))]
mod commodities {
    use super::*;

    const MOONCLOTH: u32 = 14342;
    const RUNECLOTH: u32 = 14047;

    /// Buys the commodity at 1 copper for each unit; returns the reply and the bags of `BAG_UPDATE`.
    fn buy(env: &WowLuaEnv, item_id: u32, quantity: i32) -> (String, String) {
        env.eval(&format!(
            r#"
            A_Admin.AddAuctionCommoditySearchResult({item_id}, {quantity}, 1, 301, "Seller")
            local reply, bags = "", ""
            local frame = CreateFrame("Frame")
            frame:RegisterEvent("BAG_UPDATE")
            frame:RegisterEvent("COMMODITY_PURCHASE_SUCCEEDED")
            frame:RegisterEvent("COMMODITY_PURCHASE_FAILED")
            frame:SetScript("OnEvent", function(_, event, bag)
                if event == "BAG_UPDATE" then bags = bags .. bag else reply = reply .. event end
            end)
            C_AuctionHouse.StartCommoditiesPurchase({item_id}, {quantity})
            C_AuctionHouse.ConfirmCommoditiesPurchase({item_id}, {quantity})
            return reply, bags
            "#
        ))
        .unwrap()
    }

    #[test]
    fn a_commodity_purchase_above_the_limit_makes_several_stacks() {
        let env = env_with_hearthstone();
        let limit = stack_limit(&env, MOONCLOTH);
        let reply = buy(&env, MOONCLOTH, limit + 4);
        assert_eq!(reply, ("COMMODITY_PURCHASE_SUCCEEDED".into(), "0".into()));
        let expected = vec![
            ((0, 1), HEARTHSTONE, 1),
            ((0, 2), MOONCLOTH, limit),
            ((0, 3), MOONCLOTH, 4),
        ];
        assert_eq!(bag_contents(&env), expected);
        assert_eq!(money(&env), MONEY - i64::from(limit + 4));
    }

    #[test]
    fn a_second_commodity_keeps_the_first_one() {
        let env = env_with_hearthstone();
        assert!(stack_limit(&env, RUNECLOTH) >= 3);
        buy(&env, MOONCLOTH, 2);
        buy(&env, RUNECLOTH, 3);
        let expected = vec![
            ((0, 1), HEARTHSTONE, 1),
            ((0, 2), MOONCLOTH, 2),
            ((0, 3), RUNECLOTH, 3),
        ];
        assert_eq!(bag_contents(&env), expected);
        assert_eq!(money(&env), MONEY - 5);
    }

    /// The refusal is a choice of the simulator. VERIFIED on Retail (clean room answer 287):
    /// the inventory error comes without `COMMODITY_PURCHASE_FAILED`, and the quote stays.
    #[test]
    fn a_commodity_purchase_without_room_costs_nothing() {
        let env = env_with_hearthstone();
        fill_bags(&env);
        let before = bag_contents(&env);
        env.exec(ERROR_LISTENER).unwrap();
        let reply = buy(&env, MOONCLOTH, 2);
        assert_eq!(reply, (String::new(), String::new()));
        assert_eq!(errors(&env), "full ");
        assert!(env.state().borrow().commodity_purchase_quote.is_some());
        assert_eq!(bag_contents(&env), before);
        assert_eq!(money(&env), MONEY);
    }
}

#[cfg(trade_skill_ui_api)]
mod crafting {
    use super::*;

    /// A recipe of the client, and its output item, which does not stack.
    const RECIPE: (i32, u32) = if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
        (450224, 222433)
    } else {
        (3323, 3472)
    };

    fn stacks_of(env: &WowLuaEnv, item_id: u32) -> Vec<i32> {
        let rows = bag_contents(env).into_iter();
        rows.filter(|&(_, item, _)| item == item_id)
            .map(|(_, _, count)| count)
            .collect()
    }

    fn craft(env: &WowLuaEnv, recipe: i32, count: i32) -> bool {
        env.eval(&format!(
            "return C_TradeSkillUI.CraftRecipe({recipe}, {count})"
        ))
        .unwrap()
    }

    fn seed_reagents(env: &WowLuaEnv, recipe: i32, count: i32) {
        env.exec(&format!(
            "assert(A_Admin.SeedReagentsForRecipe({recipe}, {count}))"
        ))
        .unwrap();
    }

    #[test]
    fn each_crafted_item_without_stacks_takes_a_slot() {
        let env = env_with_hearthstone();
        let (recipe, output) = RECIPE;
        env.exec(&format!("A_Admin.AddBagItem(0, 2, {output}, 1)"))
            .unwrap();
        seed_reagents(&env, recipe, 2);
        assert!(craft(&env, recipe, 2));
        assert_eq!(stacks_of(&env, output), [1, 1, 1]);
        assert_eq!(stacks_of(&env, HEARTHSTONE), [1]);
    }

    /// Silver Skeleton Key (19666) makes two items for one craft.
    #[cfg(not(feature = "retail-12-1-5"))]
    #[test]
    fn a_crafted_stack_respects_the_limit() {
        let env = env_with_hearthstone();
        let limit = stack_limit(&env, 15869);
        let crafts = limit / 2 + 2;
        seed_reagents(&env, 19666, crafts);
        assert!(craft(&env, 19666, crafts));
        assert_eq!(stacks_of(&env, 15869), [limit, crafts * 2 - limit]);
    }

    /// The reagents and the other items stay. The refusal is INFERRED; the native result is
    /// UNKNOWN.
    #[test]
    fn a_craft_without_room_keeps_the_reagents() {
        let env = env_with_hearthstone();
        let (recipe, _) = RECIPE;
        seed_reagents(&env, recipe, 1);
        fill_bags(&env);
        let before = bag_contents(&env);
        env.exec(ERROR_LISTENER).unwrap();
        assert!(!craft(&env, recipe, 1));
        assert_eq!(errors(&env), "full ");
        assert_eq!(bag_contents(&env), before);
    }
}
