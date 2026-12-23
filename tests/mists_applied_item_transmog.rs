//! The original Mists `TransmogUtil` reads the transmog of an owned item.
#![cfg(feature = "client-mists")]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::AppliedTransmog;

#[test]
fn transmog_util_reads_the_secondary_appearance_of_an_equipped_item() {
    crate::common::with_timeout(120, || {
        let env = WowLuaEnv::new().expect("initialize Mists globals");
        crate::common::load_game_startup_inventory(&env);
        env.exec(
            r#"
            C_AddOns.LoadAddOn("Blizzard_TransmogShared")
            Location = ItemLocation:CreateFromEquipmentSlot(1)
            assert(C_Item.DoesItemExist(Location))
            assert(TransmogUtil.IsSecondaryTransmoggedForItemLocation(Location) == false)
            "#,
        )
        .expect("an item without transmog has no secondary appearance");
        env.state()
            .borrow_mut()
            .player
            .equipped_items
            .get_mut(&1)
            .expect("equipped head item")
            .applied_transmog = Some(AppliedTransmog {
            appearance_id: 111,
            secondary_appearance_id: 222,
            illusion_id: 333,
        });
        env.exec(
            r#"
            local info = C_Item.GetAppliedItemTransmogInfo(Location)
            assert(info.appearanceID == 111 and info.secondaryAppearanceID == 222 and info.illusionID == 333)
            assert(TransmogUtil.IsSecondaryTransmoggedForItemLocation(Location) == true)
            "#,
        )
        .expect("supplied transmog reaches the original consumer");
    });
}
