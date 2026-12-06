use wow_ui_sim::lua_api::WowLuaEnv;

const HOUSING_DECOR_PREVIEW_STATE_SCRIPT: &str = r#"
    if C_HousingDecor.IsPreviewState() ~= false or C_HousingDecor.GetNumPreviewDecor() ~= 0 then
        return "wrong_initial_preview_state"
    end

    C_HousingDecor.EnterPreviewState()
    if C_HousingDecor.IsPreviewState() ~= true or C_HousingDecor.GetNumPreviewDecor() ~= 1 then
        return "enter_preview_not_reflected"
    end

    C_HousingDecor.ExitPreviewState()
    if C_HousingDecor.IsPreviewState() ~= false or C_HousingDecor.GetNumPreviewDecor() ~= 0 then
        return "exit_preview_not_reflected"
    end

    return "ok"
"#;

const HOUSING_DECOR_SCRIPT: &str = r#"
    if C_HousingDecor.IsDecorSelected() ~= true then
        return "selected_decor_not_reported"
    end

    local info = C_HousingDecor.GetSelectedDecorInfo()
    if not info then
        return "missing_selected_decor_info"
    end

    if info.decorGUID ~= "Decor-Selection-2001" then
        return "wrong_selected_guid:" .. tostring(info.decorGUID)
    end

    if info.name ~= "Azure Reading Lamp" then
        return "wrong_selected_name:" .. tostring(info.name)
    end

    if info.canBeRemoved ~= true then
        return "wrong_selected_removable_state"
    end

    if info.isLocked ~= false then
        return "wrong_selected_locked_state"
    end

    local hyperlink = C_HousingDecor.GetDecorHyperlink(91002)
    if hyperlink ~= "|cff66bbff|Hhousingdecor:91002|h[Azure Upholstery]|h|r" then
        return "wrong_hyperlink:" .. tostring(hyperlink)
    end

    if C_HousingDecor.GetDecorHyperlink(99999) ~= nil then
        return "unknown_hyperlink_should_be_nil"
    end

    return "ok"
"#;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

#[test]
fn housing_decor_preview_state_round_trips() {
    let env = env();
    let result: String = env
        .eval(HOUSING_DECOR_PREVIEW_STATE_SCRIPT)
        .expect("seeded C_HousingDecor preview state should be queryable");
    assert_eq!(result, "ok");
}

#[test]
fn housing_decor_selection_and_hyperlink_methods_use_seeded_state() {
    let env = env();
    let result: String = env
        .eval(HOUSING_DECOR_SCRIPT)
        .expect("seeded C_HousingDecor methods should be queryable");
    assert_eq!(result, "ok");
}


#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn decor_links_use_explicit_catalog_identity() {
    let env = env();
    let decor: i32 = env.eval("return Enum.HousingCatalogEntryType.Decor").unwrap();
    let room: i32 = env.eval("return Enum.HousingCatalogEntryType.Room").unwrap();
    supply_record(&env, decor, 1002, "Azure Reading Lamp");
    supply_record(&env, decor, 900001, "Fixture Lantern");
    supply_record(&env, room, 900001, "Unrelated room");
    env.exec(r#"
        for _, row in ipairs({{1002,'Azure Reading Lamp'}, {900001,'Fixture Lantern'}}) do
            assert(C_HousingDecor.GetDecorName(row[1]) == row[2])
            local link = C_HousingDecor.GetDecorHyperlink(row[1])
            assert(link == ('|cff66bbff|Hhousingdecor:%d|h[%s]|h|r'):format(unpack(row)))
        end
        assert(C_HousingDecor.GetDecorHyperlink(99999) == nil)
    "#).unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn supply_record(env: &WowLuaEnv, entry_type: i32, record_id: i32, name: &str) {
    use wow_ui_sim::c_api::c_housing::catalog::{HousingCatalogEntryID, HousingCatalogEntryRecord};
    env.state().borrow_mut().housing.catalog.entries.insert(
        HousingCatalogEntryID { record_id, entry_type },
        HousingCatalogEntryRecord {
            item_id: None,
            name: name.into(),
            is_unique_trophy: false,
            total_num_stored: None,
            total_num_placed: None,
            remaining_redeemable: None,
        },
    );
}
