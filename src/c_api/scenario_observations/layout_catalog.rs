pub(super) use sim_system::c_api::scenario_observations::layout_catalog::register;
pub(super) use sim_system::c_api::scenario_observations::layout_catalog::supply;
#[cfg(test)]
#[test]
fn room_catalog_preserves_records_and_floor_occupancy() {
    crate::lua_api::WowLuaEnv::new().unwrap().exec(r#"
        A_Admin.SetHousingLayoutCatalog('{"roomFloors":{"111":2,"112":4},"roomRecordsWithStairs":[81]}')
        assert(C_HousingLayout.AnyRoomsOnFloor(2) and C_HousingLayout.AnyRoomsOnFloor(4))
        assert(not C_HousingLayout.AnyRoomsOnFloor(3))
        assert(C_HousingLayout.HasStairs(81) and not C_HousingLayout.HasStairs(91))
        A_Admin.SetHousingLayoutCatalog('{"roomFloors":{"113":3},"roomRecordsWithStairs":[91]}')
        assert(C_HousingLayout.AnyRoomsOnFloor(3) and not C_HousingLayout.AnyRoomsOnFloor(2))
        assert(not C_HousingLayout.AnyRoomsOnFloor(4))
        assert(not C_HousingLayout.HasStairs(81) and C_HousingLayout.HasStairs(91))
        A_Admin.SetHousingLayoutCatalog('{}')
        assert(not C_HousingLayout.AnyRoomsOnFloor(3) and not C_HousingLayout.HasStairs(91))
    "#).unwrap();
}
