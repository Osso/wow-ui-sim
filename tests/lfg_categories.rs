use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    let fixture = if wow_ui_sim::client_profile::ACTIVE.has_vanilla_world() {
        "ExpectedRaidCategory=114; ExpectedDungeon1=799; ExpectedDungeon2=797; ExpectedGroup=285; ExpectedGroupName='Dungeons'; ExpectedDungeonName='Deadmines'; ExpectedRaid=839; ExpectedRaidSize=40; ExpectedCrossFaction=false; ExpectedMythicPlus=false"
    } else if cfg!(feature = "client-mists") {
        "ExpectedRaidCategory=114; ExpectedDungeon1=163; ExpectedDungeon2=168; ExpectedGroup=390; ExpectedGroupName='Pandaria Heroic Dungeons'; ExpectedDungeonName='Temple of the Jade Serpent (Heroic)'; ExpectedRaid=337; ExpectedRaidSize=25; ExpectedCrossFaction=false; ExpectedMythicPlus=false"
    } else {
        "ExpectedRaidCategory=3; ExpectedDungeon1=1195; ExpectedDungeon2=1188; ExpectedGroup=295; ExpectedGroupName='The War Within Mythic+'; ExpectedDungeonName='Mists of Tirna Scithe (M+)'; ExpectedRaid=1296; ExpectedRaidSize=20; ExpectedCrossFaction=true; ExpectedMythicPlus=true"
    };
    env.exec(fixture).unwrap();
    env
}

#[test]
fn get_available_categories_includes_dungeons_and_raids() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local cats = C_LFGList.GetAvailableCategories(0)
            if type(cats) ~= "table" then return "type=" .. type(cats) end
            local has2, has3 = false, false
            for _, id in ipairs(cats) do
                if id == 2 then has2 = true end
                if id == ExpectedRaidCategory then has3 = true end
            end
            if not has2 then return "missing_dungeons" end
            if not has3 then return "missing_raids" end
            if #cats < 2 then return "count=" .. #cats end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "GetAvailableCategories: {result}");
}

#[test]
fn get_lfg_category_info_dungeons() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local info = C_LFGList.GetLfgCategoryInfo(2)
            if type(info) ~= "table" then return "type=" .. type(info) end
            if info.name ~= "Dungeons" then return "name=" .. tostring(info.name) end
            if info.allowCrossFaction ~= ExpectedCrossFaction then return "allowCrossFaction=" .. tostring(info.allowCrossFaction) end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "GetLfgCategoryInfo(2): {result}");
}

#[test]
fn get_lfg_category_info_unknown_returns_nil() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local info = C_LFGList.GetLfgCategoryInfo(99)
            return info == nil and "nil" or "not_nil"
            "#,
        )
        .unwrap();
    assert_eq!(result, "nil");
}

#[test]
fn get_available_activities_for_dungeons() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local acts = C_LFGList.GetAvailableActivities(2)
            if type(acts) ~= "table" then return "type=" .. type(acts) end
            if #acts < 2 then return "count=" .. #acts end
            local has1195, has1188 = false, false
            for _, id in ipairs(acts) do
                if id == ExpectedDungeon1 then has1195 = true end
                if id == ExpectedDungeon2 then has1188 = true end
            end
            if not has1195 then return "missing_1195" end
            if not has1188 then return "missing_1188" end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "GetAvailableActivities(2): {result}");
}

#[test]
fn get_available_activity_groups_for_dungeons() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local groups = C_LFGList.GetAvailableActivityGroups(2)
            if type(groups) ~= "table" then return "type=" .. type(groups) end
            if #groups < 1 then return "empty" end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "GetAvailableActivityGroups(2): {result}");
}

#[test]
fn get_activity_group_info() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local name, order = C_LFGList.GetActivityGroupInfo(ExpectedGroup)
            if name ~= ExpectedGroupName then return "name=" .. tostring(name) end
            if type(order) ~= "number" then return "order_type=" .. type(order) end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "GetActivityGroupInfo(295): {result}");
}

#[test]
fn get_activity_full_name() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local name = C_LFGList.GetActivityFullName(ExpectedDungeon1)
            if name ~= ExpectedDungeonName then return "name=" .. tostring(name) end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "GetActivityFullName(1195): {result}");
}

#[test]
fn has_activity_list_returns_true() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            return C_LFGList.HasActivityList() and "true" or "false"
            "#,
        )
        .unwrap();
    assert_eq!(result, "true");
}

#[test]
fn has_active_entry_info_returns_false() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            return C_LFGList.HasActiveEntryInfo() and "true" or "false"
            "#,
        )
        .unwrap();
    assert_eq!(result, "false");
}

#[test]
fn get_active_entry_info_returns_nil() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local info = C_LFGList.GetActiveEntryInfo()
            return info == nil and "nil" or "not_nil"
            "#,
        )
        .unwrap();
    assert_eq!(result, "nil");
}

#[test]
fn the_group_finder_offers_the_roles_of_the_class() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            for class, roles in pairs({ [1] = "true false true", [5] = "false true true", [8] = "false false true" }) do
                A_Admin.SetPlayerClass(class)
                local tank, healer, damage = C_LFGList.GetAvailableRoles()
                local actual = strjoin(" ", tostring(tank), tostring(healer), tostring(damage))
                if actual ~= roles then return class .. ": " .. actual end
            end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "GetAvailableRoles: {result}");
}

#[test]
fn has_search_result_info() {
    let env = env();
    // Retail GroupFinder/Mainline/LFGList.lua:2817 searches before reading results.
    env.exec("C_LFGList.Search(2)").unwrap();
    let result: String = env
        .eval(
            r#"
            if not C_LFGList.HasSearchResultInfo(1) then return "1_missing" end
            if C_LFGList.HasSearchResultInfo(9999) then return "9999_found" end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "HasSearchResultInfo: {result}");
}

#[test]
fn get_activity_info_table_for_seeded_activities() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local info = C_LFGList.GetActivityInfoTable(ExpectedDungeon1)
            if type(info) ~= "table" then return "type=" .. type(info) end
            if info.maxPlayers ~= 5 then return "max=" .. tostring(info.maxPlayers) end
            if info.fullName ~= ExpectedDungeonName then return "name=" .. tostring(info.fullName) end
            if info.categoryID ~= 2 then return "cat=" .. tostring(info.categoryID) end
            if info.isMythicPlusActivity ~= ExpectedMythicPlus then return "mplus=" .. tostring(info.isMythicPlusActivity) end
            local info2 = C_LFGList.GetActivityInfoTable(ExpectedRaid)
            if info2.maxPlayers ~= ExpectedRaidSize then return "raid_max=" .. tostring(info2.maxPlayers) end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "GetActivityInfoTable: {result}");
}

/// 1.15.9.70003 `GroupFinderActivity`. Four suggested maximums are above the level cap of 60 in
/// the client table; they stay as they are.
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
#[test]
fn the_catalog_has_the_vanilla_names_and_levels_of_the_client_table() {
    env()
        .exec(
            r#"
            local names, activities, above = {}, 0, {}
            for _, category in ipairs(C_LFGList.GetAvailableCategories()) do
                names[C_LFGList.GetLfgCategoryInfo(category).name] = true
                for _, id in ipairs(C_LFGList.GetAvailableActivities(category)) do
                    local info = C_LFGList.GetActivityInfoTable(id)
                    assert(info.minLevelSuggestion <= 60, info.fullName)
                    if info.maxLevelSuggestion > 60 then above[id] = info.maxLevelSuggestion end
                    activities = activities + 1
                end
            end
            assert(names['Dungeons'] and names['Raids'] and names['Quests & Zones'])
            assert(names['Battlegrounds'] and names['Custom'] and not names['Arenas'])
            assert(activities == 98, activities)
            local plaguelands = C_LFGList.GetActivityInfoTable(870)
            assert(plaguelands.fullName == 'Eastern Plaguelands')
            assert(plaguelands.minLevelSuggestion == 53)
            for id, level in pairs({ [870] = 63, [890] = 63, [924] = 69, [930] = 69 }) do
                assert(above[id] == level, id)
                above[id] = nil
            end
            assert(next(above) == nil, next(above))
            "#,
        )
        .unwrap();
}
