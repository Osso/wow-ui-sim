//! The selected CompactUnitFrame consumer reads the host world-loot records.
#![cfg(feature = "client-retail")]

use crate::common::blizzard_addon_harness::{
    blizzard_ui_dir, load_blizzard_addon_closure_into_env, new_blizzard_addon_env,
};
use wow_ui_sim::c_api::world_loot_object::WorldLootObject;

#[test]
fn compact_unit_frame_distinguishes_world_loot_units() {
    let ui = blizzard_ui_dir();
    let env = new_blizzard_addon_env(&ui);
    let loaded = load_blizzard_addon_closure_into_env(
        &env,
        &ui,
        &["Blizzard_CompactRaidFrames", "Blizzard_QuickJoin"],
        &[],
    );
    assert!(loaded.iter().any(|name| name == "Blizzard_UnitFrame"));
    env.exec(
        r#"
        A_Admin.SetPartySize(1)
        A_Admin.SetPartyMember(1, 'Loot unit fixture', 1, 80)
        CompactUnitFrame_SetUnit(CompactArenaFrame.memberUnitFrames[1], 'party1')
        assert(not CompactArenaFrame.memberUnitFrames[1].isLootObject)
    "#,
    )
    .unwrap();
    env.supply_world_loot_object("GameObject-1", loot_object("party1"))
        .unwrap();
    env.exec(
        r#"
        local frame = CompactArenaFrame.memberUnitFrames[1]
        CompactUnitFrame_UpdateAll(frame)
        assert(frame.isLootObject, 'supplied loot unit must select the loot presentation')
    "#,
    )
    .unwrap();
}

fn loot_object(unit: &str) -> WorldLootObject {
    WorldLootObject {
        unit_token: unit.into(),
        inventory_type: 1,
        at_max_quality: true,
        is_upgrade: false,
        distance_squared: 9.0,
        in_range: true,
        spell_id: None,
        item_id: None,
        under_cursor: false,
    }
}
