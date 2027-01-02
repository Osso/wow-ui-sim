//! Garrison talent trees of a class and the selected tree
//! (docs/specs/garrison-talent-reads.md).
#![cfg(feature = "garrison-host-inputs")]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn the_selected_tree_gives_its_supplied_friendship_faction() {
    let env = WowLuaEnv::new().unwrap();
    let selected = |id: Option<i64>| -> (Option<i64>, Option<i64>) {
        env.state().borrow_mut().garrison_trees.current_tree_id = id;
        env.eval("return C_Garrison.GetCurrentGarrTalentTreeID(), C_Garrison.GetCurrentGarrTalentTreeFriendshipFactionID()")
            .unwrap()
    };
    assert_eq!(selected(None), (None, None));
    env.state()
        .borrow_mut()
        .garrison_trees
        .friendship_factions
        .insert(461, 2164);
    assert_eq!(selected(Some(461)), (Some(461), Some(2164)));
    assert_eq!(selected(Some(281)), (Some(281), None));
}

/// The client table of Retail and PTR has one order hall tree for each class.
#[cfg(feature = "retail-12-1-5")]
#[test]
fn each_class_has_its_order_hall_tree_from_the_client_table() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local trees = {122, 119, 113, 131, 110, 134, 31, 116, 4, 128, 107, 125}
        for class, tree in ipairs(trees) do
            local ids = C_Garrison.GetTalentTreeIDsByClassID(3, class)
            assert(#ids == 1 and ids[1] == tree, class)
            ids[1] = 0
            assert(C_Garrison.GetTalentTreeIDsByClassID(3, class)[1] == tree, 'a new table')
        end
        assert(select('#', C_Garrison.GetTalentTreeIDsByClassID(3, 13)) == 0, 'no tree, no value')
        assert(#C_Garrison.GetTalentTreeIDsByClassID(9, 2) == 11, 'type 9 looks for class 0')
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn supplied_trees_follow_the_class_and_the_ui_order() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(select('#', C_Garrison.GetTalentTreeIDsByClassID(3, 2)) == 0)
        local function tree(garrisonType, class, order)
            return ('{"title":"","textureKit":"","isClassAgnostic":false,"isThemed":false,"featureType":0,"featureSubtype":0,"currencyID":null,"garrisonType":%d,"classID":%d,"uiOrder":%d}'):format(garrisonType, class, order)
        end
        A_Admin.SetGarrisonTalentCatalog(('{"trees":{"7":%s,"8":%s,"9":%s,"10":%s},"talents":{}}'):format(
            tree(3, 2, 2), tree(3, 2, 1), tree(3, 0, 0), tree(9, 0, 0)))
        assert(table.concat(C_Garrison.GetTalentTreeIDsByClassID(3, 2), ',') == '8,7')
        assert(table.concat(C_Garrison.GetTalentTreeIDsByClassID(9, 2), ',') == '10')
    "#,
    )
    .unwrap();
}

#[test]
fn the_class_query_needs_two_numbers() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local query = C_Garrison.GetTalentTreeIDsByClassID
        assert(not pcall(query) and not pcall(query, 3, {}) and not pcall(query, {}, 2))
    "#,
    )
    .unwrap();
}

#[cfg(feature = "retail-12-1-5")]
prefork_full_ui_case! {
fn the_order_hall_window_shows_the_talents_of_the_class(env: &WowLuaEnv) {
    env.state().borrow_mut().populate_shipped_scenario();
    let errors = env.state().borrow().lua_errors.len();
    env.exec(
        r#"
        A_Admin.FireEvent('GARRISON_TALENT_NPC_OPENED', Enum.GarrisonType.Type_7_0_Garrison, 0)
        assert(OrderHallTalentFrame:IsVisible(), 'window')
        local class = select(3, UnitClass('player'))
        local tree = C_Garrison.GetTalentTreeIDsByClassID(3, class)[1]
        local wanted, shown = #C_Garrison.GetTalentTreeInfo(tree).talents, 0
        for button in OrderHallTalentFrame.buttonPool:EnumerateActive() do
            assert(button.talent.name ~= '')
            shown = shown + 1
        end
        assert(wanted > 0 and shown == wanted, shown .. ' of ' .. wanted)
    "#,
    )
    .unwrap();
    let state = env.state().borrow();
    assert!(state.lua_errors[errors..].is_empty(), "{:?}", &state.lua_errors[errors..]);
}
}
