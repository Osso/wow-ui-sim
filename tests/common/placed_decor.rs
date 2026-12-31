//! Decor pieces that a test puts into the house.

use wow_ui_sim::lua_api::WowLuaEnv;

pub const CHAIR: &str = "Decor-Selection-1001";
pub const LAMP: &str = "Decor-Selection-2001";

/// Puts a chair and a lamp into the house and selects one of them, or none.
pub fn place_chair_and_lamp(env: &WowLuaEnv, selected: Option<&str>) {
    let record = |guid: &str, id: i32, name: &str| {
        serde_json::json!({
            "decorGUID": guid, "decorID": id, "name": name, "isLocked": false,
            "canBeCustomized": true, "canBeRemoved": true, "isAllowedOutdoors": true,
            "isAllowedIndoors": true, "isRefundable": false, "dyeSlots": [],
            "dataTagsByID": {}, "size": 66,
        })
    };
    let house = serde_json::json!({
        "records": [record(CHAIR, 1001, "Sunspire Chair"), record(LAMP, 2001, "Azure Reading Lamp")],
        "selected": selected,
    });
    env.exec(&format!("A_Admin.SetHousingPlacedDecor([==[{house}]==])"))
        .expect("place the decor");
}
