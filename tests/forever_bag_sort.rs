#![cfg(feature = "client-wowforever")]

#[test]
fn original_cleanup_button_compacts_distinct_bag_layouts() {
    crate::common::forever_game_env()
        .exec(CLEANUP_BAGS)
        .unwrap();
}

const CLEANUP_BAGS: &str = r#"
    A_Admin.SetManualClock(100)
    A_Admin.ClearBags()
    for i, scenario in ipairs({{2,5,8,7}, {4,9,12,13}}) do
        A_Admin.ClearBags()
        A_Admin.AddBagItem(0, scenario[1], 19019, 1)
        A_Admin.AddBagItem(0, scenario[2], 2840, scenario[4])
        A_Admin.AddBagItem(0, scenario[3], 6948, 1)
        A_Admin.FireEvent('BAG_UPDATE', 0)
        A_Admin.FireEvent('BAG_UPDATE_DELAYED')
        if i == 1 then OpenAllBags() end
        local sort = BagItemAutoSortButton
        assert(sort:IsVisible() and sort:IsEnabled())
        sort:GetScript('OnClick')(sort, 'LeftButton')
        A_Admin.AdvanceTime(0.1)
        local row = assert(C_Container.GetContainerItemInfo(0, 1))
        assert(row.itemID == 2840 and row.stackCount == scenario[4])
        assert(C_Container.GetContainerItemID(0, 2) == 6948)
        assert(C_Container.GetContainerItemID(0, 3) == 19019)
        assert(C_Container.GetContainerItemID(0, scenario[3]) == nil)
    end
"#;
