#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::c_api::c_housing::decor_instance::PlacedDecor;
use wow_ui_sim::lua_api::WowLuaEnv;

// Clean-room 2026-12-20 item 15: every namespace reads the same hovered instance.
#[test]
fn housing_hover_queries_share_the_observed_instance() {
    let env = WowLuaEnv::new().unwrap();
    {
        let mut sim = env.state().borrow_mut();
        sim.housing.active_house_editor_mode = 2;
        sim.housing.placed_decor.records = vec![decor(100, "Chair"), decor(200, "Lamp")];
    }
    for hovered in [Some(100), Some(200), None] {
        env.state().borrow_mut().housing.placed_decor.hovered = hovered.map(decor_guid);
        let expected = hovered.map_or_else(|| "nil".into(), |id| id.to_string());
        env.exec(&format!(
            "local expected = {expected}\n{HOVER_NAMES}\n{HOVER_PROBE}"
        ))
        .unwrap();
    }
    env.state().borrow_mut().housing.placed_decor.hovered = Some(decor_guid(100));
    env.exec(&format!(
        "local expected = 100\n{HOVER_NAMES}\nlocal function probe()\n{HOVER_PROBE}\nend\n{ALIAS_MUTANTS}"
    )).unwrap();
}

#[test]
fn housing_decor_list_hover_input_feeds_the_shared_query() {
    let env = WowLuaEnv::new().unwrap();
    crate::common::placed_decor::place_chair_and_lamp(&env, None);
    env.exec(LIST_HOVER_INPUT).unwrap();
}

#[test]
fn replaced_placed_decor_records_feed_list_and_hover_queries() {
    let env = WowLuaEnv::new().unwrap();
    env.state().borrow_mut().housing.placed_decor.records = vec![decor(100, "Chair")];
    env.exec(REPLACED_RECORD_HOVER).unwrap();
}

const REPLACED_RECORD_HOVER: &str = r#"
    local decor = C_HousingDecor
    local guid = assert(decor.GetAllPlacedDecor()[1]).decorGUID
    decor.SetPlacedDecorEntryHovered(guid, true)
    local hovered = decor.GetHoveredDecorInfo()
    assert(decor.IsHoveringDecor())
    assert(hovered ~= nil and hovered.decorGUID == guid, 'hovered info must match list guid')
    assert(hovered.decorID == 100)
    -- Clean-room answer 575: the public client has no debug info.
    assert(select('#', decor.GetHoveredDecorDebugInfo()) == 1)
    assert(decor.GetHoveredDecorDebugInfo() == nil)
    assert(C_HousingExpertMode.GetHoveredDecorInfo().decorGUID == guid)
    assert(decor.GetNumDecorPlaced() == 1)
    assert(decor.GetDecorInstanceInfoForGUID(guid).decorID == 100)
    decor.SetPlacedDecorEntrySelected(guid, true)
    assert(decor.IsDecorSelected() and decor.GetSelectedDecorInfo().decorGUID == guid)
    decor.SetPlacedDecorEntrySelected(guid, false)
    assert(not decor.IsDecorSelected() and decor.GetSelectedDecorInfo() == nil)
    for _, mode in ipairs({ decor, C_HousingCustomizeMode, C_HousingExpertMode }) do
        decor.SetPlacedDecorEntrySelected(guid, true)
        assert(select('#', mode.CancelActiveEditing()) == 0 and not decor.IsDecorSelected())
    end
"#;

const LIST_HOVER_INPUT: &str = r#"
    local decor = C_HousingDecor
    local guid = assert(decor.GetAllPlacedDecor()[1]).decorGUID
    assert(decor.GetHoveredDecorInfo() == nil and not decor.IsHoveringDecor())
    decor.SetPlacedDecorEntryHovered(guid, true)
    assert(decor.IsHoveringDecor())
    assert(decor.GetHoveredDecorInfo().decorGUID == guid)
    assert(C_HousingExpertMode.GetHoveredDecorInfo().decorGUID == guid)
    decor.SetPlacedDecorEntryHovered(guid, false)
    assert(decor.GetHoveredDecorInfo() == nil and not decor.IsHoveringDecor())
"#;

fn decor_guid(id: i32) -> String {
    format!("Decor-Observed-{id}")
}

fn decor(id: i32, name: &str) -> PlacedDecor {
    PlacedDecor {
        guid: decor_guid(id),
        id,
        name: name.into(),
        is_locked: false,
        can_be_customized: true,
        can_be_removed: true,
        is_allowed_outdoors: true,
        is_allowed_indoors: true,
        is_refundable: false,
        dye_slots: Vec::new(),
        data_tags: serde_json::Map::new(),
        size: 66,
        is_preview: false,
    }
}

const HOVER_NAMES: &str = r#"
    local names = { 'C_HousingDecor', 'C_HousingBasicMode', 'C_HousingExpertMode',
        'C_HousingCustomizeMode', 'C_HousingCleanupMode' }
"#;

const ALIAS_MUTANTS: &str = r#"
    probe()
    for _, name in ipairs(names) do
        local namespace = _G[name]
        local original = namespace.GetHoveredDecorInfo
        namespace.GetHoveredDecorInfo = function() end
        local ok, err = pcall(probe)
        namespace.GetHoveredDecorInfo = original
        assert(not ok and tostring(err):find(name, 1, true), name)
    end
    probe()
"#;

const HOVER_PROBE: &str = r#"
    for _, namespace in ipairs(names) do
        local info = _G[namespace].GetHoveredDecorInfo()
        if expected then
            assert(info and info.decorID == expected, namespace)
            assert(info.decorGUID == 'Decor-Observed-' .. expected, namespace)
        else
            assert(info == nil, namespace)
        end
    end
"#;
