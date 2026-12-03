#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn route(env: &WowLuaEnv, source: &str) {
    env.set_screen_size(1600.0, 1200.0);
    env.exec(&format!("{SETUP}\n{source}")).unwrap();
}

const SETUP: &str = r#"
    local pop = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
    if pop then pop:GetButton2():Click() end
    A_Admin.SetManualClock(100)
"#;

prefork_full_ui_case! {
fn backpack_cleanup_compacts_distinct_bag_layouts(env: &WowLuaEnv) {
    route(env, CLEANUP_BAGS);
}
}
const CLEANUP_BAGS: &str = r#"
    assert(C_AddOns.IsAddOnLoaded('Blizzard_UIPanels_Game'))
    for i, fixture in ipairs({{5,9,8}, {6,12,3}}) do
        A_Admin.ClearBags()
        A_Admin.AddBagItem(0,fixture[1],2840,fixture[3])
        A_Admin.AddBagItem(0,fixture[2],1728,1)
        A_Admin.FireEvent('BAG_UPDATE',0)
        A_Admin.FireEvent('BAG_UPDATE_DELAYED')
        if i==1 then OpenBackpack() end
        A_Admin.AdvanceTime(.2)
        assert(BagItemAutoSortButton:IsVisible() and BagItemAutoSortButton:IsEnabled())
        BagItemAutoSortButton:Click()
        A_Admin.AdvanceTime(.5)
        assert(C_Container.GetContainerItemID(0,1)==1728)
        local bars=assert(C_Container.GetContainerItemInfo(0,2))
        assert(bars.itemID==2840 and bars.stackCount==fixture[3])
        assert(C_Container.GetContainerItemID(0,fixture[1])==nil)
        assert(C_Container.GetContainerItemID(0,fixture[2])==nil)
    end
"#;
