pub use sim_base::c_api::c_azerite_empowered_item::catalog::Catalog;
pub use sim_base::c_api::c_azerite_empowered_item::catalog::Power;
pub use sim_base::c_api::c_azerite_empowered_item::catalog::Spec;
pub use sim_base::c_api::c_azerite_empowered_item::catalog::Tier;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_items::c_api::c_azerite_empowered_item::catalog::register_admin;
#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
#[test]
fn azerite_catalog_tracks_rings_and_distinct_items() {
    let env = crate::lua_api::WowLuaEnv::new().unwrap();
    env.exec(r#"
        local _, _, class = UnitClass('player')
        local a, b = {equipmentSlotIndex=1}, {equipmentSlotIndex=3}
        A_Admin.EquipItem(1, 221125); A_Admin.EquipItem(3, 221140)
        A_Admin.SetAzeriteEmpoweredCatalog(string.format('{"heartEquipped":true,"heartPowerLevel":15,"items":{"221125":{"%d":[{"azeritePowerIDs":[10,11],"unlockLevel":5}]},"221140":{"%d":[{"azeritePowerIDs":[20],"unlockLevel":25}]}},"powers":{"10":{"spellID":123,"specs":[{"classID":%d,"specID":70}]},"20":{"spellID":456,"specs":[]}}}', class,class,class))
        assert(C_AzeriteEmpoweredItem.GetAllTierInfo(a)[1].unlockLevel==5)
        assert(C_AzeriteEmpoweredItem.GetAllTierInfoByItemID(221140,class)[1].unlockLevel==25)
        assert(C_AzeriteEmpoweredItem.GetPowerInfo(10).spellID==123 and C_AzeriteEmpoweredItem.GetPowerInfo(20).spellID==456)
        assert(#C_AzeriteEmpoweredItem.GetSpecsForPower(10)==1 and #C_AzeriteEmpoweredItem.GetSpecsForPower(20)==0)
        assert(C_AzeriteEmpoweredItem.IsAzeritePreviewSourceDisplayable(221125,class) and not C_AzeriteEmpoweredItem.IsAzeritePreviewSourceDisplayable(221125,class+100))
        assert(C_AzeriteEmpoweredItem.CanSelectPower(a,10) and not C_AzeriteEmpoweredItem.CanSelectPower(b,20))
        assert(C_AzeriteEmpoweredItem.HasAnyUnselectedPowers(a) and not C_AzeriteEmpoweredItem.HasAnyUnselectedPowers(b))
        C_AzeriteEmpoweredItem.SetHasBeenViewed(a)
        assert(C_AzeriteEmpoweredItem.HasBeenViewed(a) and not C_AzeriteEmpoweredItem.HasBeenViewed(b))
        assert(C_AzeriteEmpoweredItem.SelectPower(a,10))
        assert(C_AzeriteEmpoweredItem.IsPowerSelected(a,10) and not C_AzeriteEmpoweredItem.IsPowerSelected(a,11))
        assert(not C_AzeriteEmpoweredItem.CanSelectPower(a,11) and not C_AzeriteEmpoweredItem.HasAnyUnselectedPowers(a))
        assert(not C_AzeriteEmpoweredItem.HasAnyUnselectedPowers(b) and not C_AzeriteEmpoweredItem.SelectPower(b,20))
    "#).unwrap();
}
