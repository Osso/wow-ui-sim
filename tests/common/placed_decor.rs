//! Decor pieces that a test puts into the house.

use wow_ui_sim::lua_api::WowLuaEnv;

pub const CHAIR: &str = "Decor-Selection-1001";
pub const LAMP: &str = "Decor-Selection-2001";

fn record(guid: &str, id: i32, name: &str) -> serde_json::Value {
    serde_json::json!({
        "decorGUID": guid, "decorID": id, "name": name, "isLocked": false,
        "canBeCustomized": true, "canBeRemoved": true, "isAllowedOutdoors": true,
        "isAllowedIndoors": true, "isRefundable": false, "dyeSlots": [],
        "dataTagsByID": {}, "size": 66,
    })
}

/// Adds preview chairs `Preview-Decor-1`, `Preview-Decor-2` and so on to the house.
pub fn add_preview_chairs(env: &WowLuaEnv, count: u32) {
    for number in 1..=count {
        let mut chair = record(&format!("Preview-Decor-{number}"), 1001, "Sunspire Chair");
        chair["isPreview"] = true.into();
        let chair = serde_json::from_value(chair).expect("read the preview piece");
        let state = env.state();
        let records = &mut state.borrow_mut().housing.placed_decor.records;
        records.push(chair);
    }
}

/// Puts a chair and a lamp into the house and selects one of them, or none.
pub fn place_chair_and_lamp(env: &WowLuaEnv, selected: Option<&str>) {
    let house = serde_json::json!({
        "records": [record(CHAIR, 1001, "Sunspire Chair"), record(LAMP, 2001, "Azure Reading Lamp")],
        "selected": selected,
    });
    env.exec(&format!("A_Admin.SetHousingPlacedDecor([==[{house}]==])"))
        .expect("place the decor");
}
