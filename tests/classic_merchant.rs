//! Offers and purchases at the original MerchantFrame of Mists, Era and Anniversary.
#![cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use crate::classic_bags_bank::classic_env;
use crate::common::panel_fixtures::recorded_lua_errors;

const HEARTHSTONE: u32 = 6948;

#[test]
fn a_money_offer_is_shown_and_bought_with_a_right_click() {
    let env = classic_env();
    env.exec(&format!(
        r#"
        A_Admin.SetMoney(1000)
        A_Admin.SetMerchantItems({{{HEARTHSTONE}}})
        A_Admin.SetMerchantOfferCost(1, 100)
        A_Admin.OpenMerchant()
        assert(MerchantFrame:IsShown(), 'the merchant opens')
        assert(select('#', GetMerchantItemInfo(1)) == 9)
        local name, _, price, stack, available, purchasable, usable, extended, currency =
            GetMerchantItemInfo(1)
        assert(name == 'Hearthstone' and price == 100 and stack == 1 and available == -1)
        assert(purchasable and usable and extended == false and currency == nil)
        assert(GetMerchantItemInfo(2) == nil and GetMerchantItemID(2) == nil)
        assert(GetMerchantItemID(1) == {HEARTHSTONE})
        assert(MerchantItem1Name:GetText() == 'Hearthstone')
        assert(not CanMerchantRepair() and not MerchantRepairAllButton:IsShown())

        local count = C_Item.GetItemCount({HEARTHSTONE})
        MerchantItem1ItemButton:Click('RightButton')
        assert(GetMoney() == 900, GetMoney())
        assert(C_Item.GetItemCount({HEARTHSTONE}) == count + 1)

        A_Admin.OpenMerchant(true)
        assert(CanMerchantRepair())
        "#
    ))
    .unwrap();
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}

/// Clean room answer 116. `CurrencyTypes.Flags_0` bit 8 is set for Justice Points (395) and
/// not for the Darkmoon Prize Ticket (515).
#[cfg(feature = "client-mists")]
mod currency_offers {
    use super::*;
    use wow_ui_sim::lua_api::WowLuaEnv;

    const JUSTICE: i32 = 395;
    const DARKMOON_TICKET: i32 = 515;

    fn set_balance(env: &WowLuaEnv, id: i32, stored: i32) {
        let mut sim = env.state().borrow_mut();
        sim.currency_info.get_mut(&id).unwrap().quantity = stored;
    }

    fn balance(env: &WowLuaEnv, id: i32) -> i32 {
        env.state().borrow().currency_info[&id].quantity
    }

    #[test]
    fn a_scaled_price_is_shown_in_units_and_compared_and_paid_in_hundredths() {
        let env = classic_env();
        set_balance(&env, JUSTICE, 25_099);
        env.exec(&format!(
            r#"
            A_Admin.SetMerchantItems({{{HEARTHSTONE}}})
            A_Admin.SetMerchantOfferCost(1, 0, nil, {{{{{JUSTICE}, 12500}}}})
            A_Admin.OpenMerchant()
            assert(select(8, GetMerchantItemInfo(1)) == true, 'extended cost')
            assert(select(2, GetMerchantItemCostItem(1, 1)) == 125)
            assert(MerchantItem1AltCurrencyFrameItem1:GetText() == '125')

            local count = C_Item.GetItemCount({HEARTHSTONE})
            MerchantItem1ItemButton:Click('RightButton')
            assert(C_Item.GetItemCount({HEARTHSTONE}) == count, 'not before the confirmation')
            assert(StaticPopup_FindVisible('CONFIRM_PURCHASE_TOKEN_ITEM')):GetButton1():Click()
            assert(C_Item.GetItemCount({HEARTHSTONE}) == count + 1)
            assert(C_CurrencyInfo.GetCurrencyInfo({JUSTICE}).quantity == 125)
            "#
        ))
        .unwrap();
        assert_eq!(balance(&env, JUSTICE), 12_599);
        assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
    }

    #[test]
    fn a_balance_below_the_stored_price_buys_nothing() {
        let env = WowLuaEnv::new().unwrap();
        env.exec(&format!(
            "A_Admin.SetMerchantItems({{{HEARTHSTONE}}})
            A_Admin.SetMerchantOfferCost(1, 0, nil, {{{{{JUSTICE}, 12500}}}})"
        ))
        .unwrap();
        for (stored, affordable, left) in [(12_499, false, 12_499), (12_500, true, 0)] {
            set_balance(&env, JUSTICE, stored);
            env.exec(&format!(
                "assert(CanAffordMerchantItem(1) == {affordable})
                BuyMerchantItem(1)"
            ))
            .unwrap();
            assert_eq!(balance(&env, JUSTICE), left);
        }
    }

    #[test]
    fn a_price_without_the_flag_is_shown_and_paid_as_stored() {
        let env = WowLuaEnv::new().unwrap();
        set_balance(&env, DARKMOON_TICKET, 250);
        env.exec(&format!(
            "A_Admin.SetMerchantItems({{{HEARTHSTONE}}})
            A_Admin.SetMerchantOfferCost(1, 0, nil, {{{{{DARKMOON_TICKET}, 200}}}})
            assert(select(2, GetMerchantItemCostItem(1, 1)) == 200)
            BuyMerchantItem(1)
            assert(C_CurrencyInfo.GetCurrencyInfo({DARKMOON_TICKET}).quantity == 50)"
        ))
        .unwrap();
        assert_eq!(balance(&env, DARKMOON_TICKET), 50);
    }
}
