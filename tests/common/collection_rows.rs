//! Toys, heirlooms and warband scenes for tests that also run on clients whose default data has none.
//! Every client has these items. Only some of them are toys or heirlooms in the game.

use wow_ui_sim::items::{ItemInfo, get_item};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{HeirloomData, ToyData, WarbandSceneData};

const TOYS: [u32; 10] = [
    18660, // World Enlarger
    18639, // Ultra-Flash Shadow Reflector
    17716, 18984, 18986, 18232, 10577, 18951, 4381,  //
    10645, // Gnomish Death Ray
];

const HEIRLOOMS: [(u32, &str); 6] = [
    (12640, "INVTYPE_HEAD"),   // Lionheart Helm
    (12633, "INVTYPE_HEAD"),   // Whitesoul Helm
    (12624, "INVTYPE_CHEST"),  // Wildthorn Mail
    (12618, "INVTYPE_CHEST"),  // Enchanted Thorium Breastplate
    (12614, "INVTYPE_LEGS"),   // Runic Plate Leggings
    (19168, "INVTYPE_WEAPON"), // Blackguard
];

fn item(item_id: u32) -> &'static ItemInfo {
    get_item(item_id).expect("every client has the supplied item")
}

/// Replaces the toys with ten rows. All but the last are collected.
pub fn supply_toys(env: &WowLuaEnv) {
    let toy = |item_id| {
        let is_collected = item_id != TOYS[TOYS.len() - 1];
        ToyData {
            item_id,
            name: item(item_id).name.to_string(),
            icon: item(item_id).icon_file_data_id,
            is_collected,
            is_usable: is_collected,
        }
    };
    env.state().borrow_mut().world.toys = TOYS.map(toy).into();
}

/// Replaces the heirlooms with six collected rows.
pub fn supply_heirlooms(env: &WowLuaEnv) {
    let heirloom = |(item_id, equip_loc): (u32, &str)| HeirloomData {
        item_id,
        name: item(item_id).name.to_string(),
        equip_loc: equip_loc.to_string(),
        icon: item(item_id).icon_file_data_id,
        upgrade_level: 6,
        source: "Vendor".to_string(),
        min_level: 1,
        max_level: 50,
    };
    let mut state = env.state().borrow_mut();
    let world = &mut state.world;
    world.collected_heirlooms = HEIRLOOMS.iter().map(|row| row.0).collect();
    world.heirlooms = HEIRLOOMS.map(heirloom).into();
}

/// Replaces the warband scenes with four rows: two collected, the first a favorite.
pub fn supply_warband_scenes(env: &WowLuaEnv) {
    let scene = |warband_scene_id: u32| WarbandSceneData {
        warband_scene_id,
        name: format!("Camp {warband_scene_id}"),
        description: "A camp.".to_string(),
        source: "Vendor".to_string(),
        quality: 2,
        texture_kit: format!("campcollection-bg-image{warband_scene_id}"),
        is_collected: warband_scene_id <= 2,
        is_favorite: warband_scene_id == 1,
        has_fanfare: false,
        source_type: 1,
    };
    env.state().borrow_mut().world.warband_scenes = (1..=4).map(scene).collect();
}
