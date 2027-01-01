#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
#[test]
fn supplied_transmog_source_details_and_new_visuals() {
    crate::lua_api::WowLuaEnv::new().unwrap().exec(r#"
        A_Admin.AddTransmogAppearance(990001, 1, 6948)
        local a = C_TransmogCollection.GetLatestAppearance()
        A_Admin.AddTransmogAppearance(990002, 4, 7005)
        local b = C_TransmogCollection.GetLatestAppearance()
        assert(a ~= b)
        assert(C_TransmogCollection.GetSourceItemID(990001) == 6948)
        assert(C_TransmogCollection.GetSourceItemID(990002) == 7005)
        local _, _, _, _, _, _, _, _, _, iconA = C_Item.GetItemInfo(6948)
        local _, _, _, _, _, _, _, _, _, iconB = C_Item.GetItemInfo(7005)
        assert(iconA and iconB and iconA ~= iconB)
        assert(C_TransmogCollection.GetSourceIcon(990001) == iconA)
        assert(C_TransmogCollection.GetSourceIcon(990002) == iconB)
        A_Admin.SetNewTransmogSources('[990001,990002]')
        assert(C_TransmogCollection.IsNewAppearance(a) and C_TransmogCollection.IsNewAppearance(b))
        C_TransmogCollection.ClearNewAppearance(a)
        assert(not C_TransmogCollection.IsNewAppearance(a) and C_TransmogCollection.IsNewAppearance(b))
        C_TransmogCollection.ClearNewAppearance(b)
        assert(not C_TransmogCollection.IsNewAppearance(b))
    "#).unwrap();
}
