pub(super) use sim_items::c_api::scenario_observations::upgrades::register;
pub(super) use sim_items::c_api::scenario_observations::upgrades::supply;
#[cfg(test)]
#[test]
fn item_upgrade_watermarks_share_slot_rows() {
    crate::lua_api::WowLuaEnv::new().unwrap().exec(r#"
        A_Admin.SetItemUpgradeWatermarks('{"itemSlots":{"6948":1,"19019":2},"watermarks":{"1":{"character":520,"account":525},"2":{"character":540,"account":546}}}')
        assert(C_ItemUpgrade.GetHighWatermarkSlotForItem(6948) == 1)
        assert(C_ItemUpgrade.GetHighWatermarkSlotForItem('item:19019') == 2)
        local c,a = C_ItemUpgrade.GetHighWatermarkForItem(6948)
        assert(c == 520 and a == 525)
        c,a = C_ItemUpgrade.GetHighWatermarkForItem('item:19019')
        assert(c == 540 and a == 546)
        c,a = C_ItemUpgrade.GetHighWatermarkForSlot(2)
        assert(c == 540 and a == 546)
        c,a = C_ItemUpgrade.GetHighWatermarkForSlot(1)
        assert(c == 520 and a == 525)
        A_Admin.SetItemUpgradeWatermarks('{}')
        assert(select('#', C_ItemUpgrade.GetHighWatermarkSlotForItem(6948)) == 0)
        assert(select('#', C_ItemUpgrade.GetHighWatermarkForItem(6948)) == 0)
        assert(select('#', C_ItemUpgrade.GetHighWatermarkForSlot(2)) == 0)
    "#).unwrap();
}
