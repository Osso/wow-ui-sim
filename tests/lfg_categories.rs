use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    crate::common::example_activities::name_example_activities(&env);
    let fixture = if cfg!(feature = "retail-12-1-5") {
        "ExpectedRaidCategory=3; ExpectedGroupName='Ruby Life Pools'; ExpectedDungeonName='Ruby Life Pools (Mythic Keystone)'; ExpectedRaidSize=30; ExpectedCrossFaction=true; ExpectedMythicPlus=true"
    } else if cfg!(feature = "client-mists") {
        "ExpectedRaidCategory=114; ExpectedGroupName='Pandaria Heroic Dungeons'; ExpectedDungeonName='Temple of the Jade Serpent (Heroic)'; ExpectedRaidSize=25; ExpectedCrossFaction=false; ExpectedMythicPlus=false"
    } else {
        "ExpectedRaidCategory=114; ExpectedGroupName='Dungeons'; ExpectedDungeonName='Deadmines'; ExpectedRaidSize=40; ExpectedCrossFaction=false; ExpectedMythicPlus=false"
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
            local hasFirst, hasSecond = false, false
            for _, id in ipairs(acts) do
                if id == ExampleActivity.dungeon then hasFirst = true end
                if id == ExampleActivity.secondDungeon then hasSecond = true end
            end
            if not hasFirst then return "missing_first" end
            if not hasSecond then return "missing_second" end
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
            local name, order = C_LFGList.GetActivityGroupInfo(C_LFGList.GetActivityInfoTable(ExampleActivity.dungeon).groupFinderActivityGroupID)
            if name ~= ExpectedGroupName then return "name=" .. tostring(name) end
            if type(order) ~= "number" then return "order_type=" .. type(order) end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "GetActivityGroupInfo: {result}");
}

#[test]
fn get_activity_full_name() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local name = C_LFGList.GetActivityFullName(ExampleActivity.dungeon)
            if name ~= ExpectedDungeonName then return "name=" .. tostring(name) end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "GetActivityFullName: {result}");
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
            local info = C_LFGList.GetActivityInfoTable(ExampleActivity.dungeon)
            if type(info) ~= "table" then return "type=" .. type(info) end
            if info.maxPlayers ~= 5 then return "max=" .. tostring(info.maxPlayers) end
            if info.fullName ~= ExpectedDungeonName then return "name=" .. tostring(info.fullName) end
            if info.categoryID ~= 2 then return "cat=" .. tostring(info.categoryID) end
            if info.isMythicPlusActivity ~= ExpectedMythicPlus then return "mplus=" .. tostring(info.isMythicPlusActivity) end
            local info2 = C_LFGList.GetActivityInfoTable(ExampleActivity.raid)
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

/// The calls are those of the dungeon filter menu and of the two finder tabs
/// (Retail `Mainline/LFGList.lua:2455`, `PVEFrame.lua`). INFERRED: the seasons and the levels.
#[cfg(feature = "retail-12-1-5")]
#[test]
fn the_finder_offers_the_dungeons_of_the_season_and_of_the_expansion() {
    env()
        .exec(
            r#"
            local F = Enum.LFGListFilter
            local function groups(...)
                local names = {}
                for i, id in ipairs(C_LFGList.GetAvailableActivityGroups(2, bit.bor(F.PvE, ...))) do
                    names[i] = C_LFGList.GetActivityGroupInfo(id)
                end
                table.sort(names)
                return table.concat(names, ', ')
            end
            local function check(actual, expected) assert(actual == expected, actual) end
            check(groups(F.CurrentSeason), "Altar of Fangs, Den of Nalorakk, Kings' Rest, Murder Row, "
                .. "Ruby Life Pools, Temple of Sethraliss, The Blinding Vale, Voidscar Arena")
            check(groups(F.CurrentExpansion, F.NotCurrentSeason), "Magisters' Terrace, Maisara Caverns, "
                .. "Nexus-Point Xenas, Windrunner Spire")
            check(table.concat(C_LFGList.GetAvailableCategories(F.PvE), ' '), '1 121 2 5 3 6')
            check(table.concat(C_LFGList.GetAvailableCategories(F.PvP), ' '), '4 7 8 9 6')
            check(C_LFGList.GetLfgCategoryInfo(2).searchPromptOverride, 'Search key numbers, dungeons...')
            assert(C_LFGList.GetLfgCategoryInfo(4).searchPromptOverride == nil)
            "#,
        )
        .unwrap();
}

#[cfg(feature = "retail-12-1-5")]
#[test]
fn the_level_and_the_season_select_the_activities() {
    let env = env();
    let offers = |role: &str| -> bool {
        env.eval(&format!(
            r#"
            local id = ExampleActivity.{role}
            local category = C_LFGList.GetActivityInfoTable(id).categoryID
            return tContains(C_LFGList.GetAvailableActivities(category), id)
            "#
        ))
        .unwrap()
    };
    env.exec("function tContains(t, v) for _, x in ipairs(t) do if x == v then return true end end return false end")
        .unwrap();
    assert!(offers("raid") && offers("dungeon"));
    env.exec("A_Admin.SetPlayerLevel(80)").unwrap();
    assert!(!offers("raid") && offers("dungeon"));
    env.state().borrow_mut().mythic_plus.display_season_id = 34;
    assert!(!offers("dungeon") && offers("oldDungeon"));
}

#[cfg(feature = "retail-12-1-5")]
#[test]
fn an_activity_reports_its_kind() {
    env()
        .exec(
            r#"
            local kinds = { 'isPvpActivity', 'isRatedPvpActivity', 'isCurrentRaidActivity', 'isMythicPlusActivity',
                'isNormalActivity', 'isHeroicActivity', 'isMythicActivity' }
            local function check(role, expected, map, difficulty)
                local info, set = C_LFGList.GetActivityInfoTable(ExampleActivity[role]), {}
                for _, kind in ipairs(kinds) do if info[kind] then set[#set + 1] = kind end end
                set = table.concat(set, ' ')
                assert(set == expected, role .. ': ' .. set)
                assert(info.mapID == map and info.difficultyID == difficulty, role)
            end
            check('dungeon', 'isMythicPlusActivity', 2521, 8)
            check('raid', 'isCurrentRaidActivity isNormalActivity', 3004, 14)
            check('heroicRaid', 'isCurrentRaidActivity isHeroicActivity', 3004, 15)
            check('arena', 'isPvpActivity isRatedPvpActivity', 0, 0)
            "#,
        )
        .unwrap();
}
