pub(super) use sim_frames::c_api::scenario_observations::model_projections::register;
pub(super) use sim_frames::c_api::scenario_observations::model_projections::register_admin;
#[cfg(test)]
#[test]
fn profession_quality_projects_existing_overlay_row() {
    crate::lua_api::WowLuaEnv::new().unwrap().exec(r#"
        A_Admin.SetActionProfessionQuality(1, '{"inventoryQuality":2,"iconInventory":"icon-a","iconQualityContainer":"container-a"}')
        A_Admin.SetActionProfessionQuality(2, '{"inventoryQuality":3,"iconInventory":"icon-b","iconQualityContainer":"container-b"}')
        assert(C_ActionBar.GetProfessionQuality(1) == 2)
        assert(C_ActionBar.GetProfessionQuality(2) == 3)
        assert(C_ActionBar.GetProfessionQualityInfo(1).inventoryQuality == 2)
        A_Admin.SetActionProfessionQuality(1, 'null')
        assert(C_ActionBar.GetProfessionQuality(1) == nil and C_ActionBar.GetProfessionQuality(2) == 3)
    "#).unwrap();
}

#[cfg(test)]
#[test]
fn currency_cap_queries_read_same_currency_row() {
    crate::lua_api::WowLuaEnv::new().unwrap().exec(r#"
        A_Admin.SetCurrencyQuantityObservation('{"currencyId":738,"quantity":399,"maxQuantity":400,"quantityEarnedThisWeek":100,"maxWeeklyQuantity":100,"totalEarned":405,"useTotalEarnedForMaxQty":false}')
        assert(C_CurrencyInfo.GetCurrencyInfo(738).quantity == 399)
        assert(not C_CurrencyInfo.PlayerHasMaxQuantity(738))
        assert(C_CurrencyInfo.PlayerHasMaxWeeklyQuantity(738))
        A_Admin.SetCurrencyQuantityObservation('{"currencyId":738,"quantity":399,"maxQuantity":400,"quantityEarnedThisWeek":99,"maxWeeklyQuantity":100,"totalEarned":405,"useTotalEarnedForMaxQty":true}')
        assert(C_CurrencyInfo.PlayerHasMaxQuantity(738))
        assert(not C_CurrencyInfo.PlayerHasMaxWeeklyQuantity(738))
        A_Admin.SetCurrencyQuantityObservation('{"currencyId":738,"quantity":0,"maxQuantity":0,"quantityEarnedThisWeek":0,"maxWeeklyQuantity":0,"totalEarned":0,"useTotalEarnedForMaxQty":false}')
        assert(not C_CurrencyInfo.PlayerHasMaxQuantity(738) and not C_CurrencyInfo.PlayerHasMaxWeeklyQuantity(738))
    "#).unwrap();
}

#[cfg(test)]
#[test]
fn set_slot_sources_share_existing_transmog_catalog() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        A_Admin.SetTransmogSetSlotSources('{"setId":71,"slot":1,"sources":[101,102]}')
        A_Admin.SetTransmogSetSlotSources('{"setId":71,"slot":3,"sources":[103]}')
        assert(table.concat(C_TransmogSets.GetSourceIDsForSlot(71,1), ',') == '101,102')
        assert(table.concat(C_TransmogSets.GetSourceIDsForSlot(71,3), ',') == '103')
        assert(table.concat(C_TransmogOutfitInfo.GetSourceIDsForSlot(71,0), ',') == '101,102')
        A_Admin.SetTransmogSetSlotSources('{"setId":71,"slot":1,"sources":[201]}')
        assert(table.concat(C_TransmogSets.GetSourceIDsForSlot(71,1), ',') == '201')
        assert(table.concat(C_TransmogSets.GetSourceIDsForSlot(71,3), ',') == '103')
    "#,
        )
        .unwrap();
}
