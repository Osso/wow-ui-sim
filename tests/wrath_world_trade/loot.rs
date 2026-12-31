use super::{bag_count, open_env, run};

#[test]
fn loot_window_shows_items_and_money_and_takes_both() {
    let env = open_env();
    run(
        &env,
        r#"
        A_Admin.ClearBags()
        A_Admin.SetMoney(0)
        A_Admin.ClearLoot()
        A_Admin.AddLootItem(159, 2)
        A_Admin.AddLootMoney(12345)
        A_Admin.OpenLoot(false)
        assert(LootFrame:IsVisible(), "loot window")
        assert(LootButton1Text:GetText() == "Refreshing Spring Water", LootButton1Text:GetText())
        assert(LootButton2Text:GetText():find("Gold"), LootButton2Text:GetText())
        "#,
    );
    run(
        &env,
        r#"
        LootButton1:Click()
        assert(not LootButton1:IsShown(), "taken row stays")
        LootButton2:Click()
        assert(GetMoney() == 12345, GetMoney())
        assert(not LootFrame:IsVisible(), "empty loot window stays")
        "#,
    );
    assert_eq!(bag_count(&env, 159), 2, "looted stack");
}

const EPIC_ITEM: u32 = 19019;

fn open_master_loot(env: &wow_ui_sim::lua_api::WowLuaEnv) {
    run(
        env,
        r#"
        A_Admin.ClearBags()
        A_Admin.SetPartySize(2)
        SetLootMethod("master", UnitName("player"))
        assert(GetLootMethod() == "master")
        A_Admin.ClearLoot()
        A_Admin.AddLootItem(19019, 1)
        A_Admin.OpenLoot(false)
        LootButton1:Click()
        assert(DropDownList1:IsShown(), "candidate list")
        assert(DropDownList1Button1:GetText() == UnitName("player"))
        assert(DropDownList1Button2:GetText() == UnitName("party1"))
        assert(DropDownList1Button3:GetText() == UnitName("party2"))
        "#,
    );
    assert_eq!(bag_count(env, EPIC_ITEM), 0, "not taken by the click");
}

#[test]
fn the_master_looter_gives_an_item_to_a_member() {
    let env = open_env();
    open_master_loot(&env);
    run(
        &env,
        r#"
        DropDownList1Button2:Click()
        StaticPopup1Button1:Click()
        assert(not LootFrame:IsVisible(), "given item stays")
        "#,
    );
    assert_eq!(bag_count(&env, EPIC_ITEM), 0, "the member has the item");
}

#[test]
fn the_master_looter_keeps_an_item() {
    let env = open_env();
    open_master_loot(&env);
    run(
        &env,
        "DropDownList1Button1:Click() StaticPopup1Button1:Click()",
    );
    assert_eq!(bag_count(&env, EPIC_ITEM), 1, "own item");
}
