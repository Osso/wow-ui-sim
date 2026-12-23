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
