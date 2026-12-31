//! `Enum` of Mists, Era and Anniversary against the client's own documentation.
#![cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use std::path::PathBuf;

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

/// The documentation files run in their own environment: constant declarations
/// there compute with `Enum` and `Constants`, which must not read the simulator.
const COLLECT_LUA: &str = r#"
    documentedEnums = {}
    local function zero() return 0 end
    local zeros = setmetatable({}, { __index = function()
        return setmetatable({}, { __index = zero })
    end })
    documentationEnvironment = setmetatable({
        Enum = zeros,
        Constants = zeros,
        APIDocumentation = { AddDocumentationTable = function(_, documentation)
            for _, entry in ipairs(documentation.Tables or {}) do
                if entry.Type == "Enumeration" then
                    documentedEnums[entry.Name] = entry
                end
            end
        end },
    }, { __index = _G })
"#;

/// Compares the enums of the current screen and takes them out of `documentedEnums`.
const COMPARE_LUA: &str = r#"
    local checked, failures = 0, {}
    local function check(ok, label)
        if not ok then failures[#failures + 1] = label end
    end
    local function count(members)
        local total = 0
        for _ in pairs(members) do total = total + 1 end
        return total
    end
    for name, entry in pairs(documentedEnums) do
        local values, meta = rawget(Enum, name), rawget(Enum, name .. "Meta")
        if type(values) == "table" and type(meta) == "table" then
            checked = checked + 1
            documentedEnums[name] = nil
            for _, field in ipairs(entry.Fields) do
                check(values[field.Name] == field.EnumValue,
                    name .. "." .. field.Name .. " = " .. tostring(values[field.Name]))
            end
            check(count(values) == #entry.Fields, name .. " has other members")
            for _, key in ipairs({ "MinValue", "MaxValue", "NumValues" }) do
                check(meta[key] == entry[key], name .. "Meta." .. key .. " = " .. tostring(meta[key]))
            end
            check(count(meta) == 3, name .. "Meta has other members")
        end
    end
    table.sort(failures)
    return checked, table.concat(failures, "\n", 1, math.min(#failures, 40))
"#;

/// The files that the documentation TOC of the active client lists.
fn documentation_files() -> Vec<PathBuf> {
    let folder = wow_ui_sim::paths::default_blizzard_ui_addons_path()
        .expect("resolve pinned Blizzard UI")
        .join("Blizzard_APIDocumentationGenerated");
    let mut files = Vec::new();
    for entry in std::fs::read_dir(&folder).expect("read documentation folder") {
        let path = entry.expect("read documentation entry").path();
        if path.extension().is_none_or(|extension| extension != "toc") {
            continue;
        }
        let toc = std::fs::read_to_string(&path).expect("read documentation TOC");
        files.extend(
            toc.lines()
                .filter_map(|line| line.split('[').next())
                .map(|name| name.trim().replace('\\', "/"))
                .filter(|name| name.ends_with(".lua"))
                .map(|name| folder.join(name))
                .filter(|file| file.is_file()),
        );
    }
    files.sort();
    files.dedup();
    files
}

fn load_documentation(env: &WowLuaEnv) {
    env.exec(COLLECT_LUA).expect("collect documentation tables");
    for file in documentation_files() {
        let source = std::fs::read_to_string(&file)
            .unwrap_or_else(|error| panic!("read {}: {error}", file.display()));
        env.exec(&format!("setfenv(1, documentationEnvironment)\n{source}"))
            .unwrap_or_else(|error| panic!("run {}: {error}", file.display()));
    }
}

/// Documented on the three clients, but only the Mists capture has them.
#[cfg(not(feature = "client-mists"))]
fn remove_enums_of_mists(env: &WowLuaEnv) {
    env.exec(
        r#"
        for _, name in ipairs({ "AuctionHouseFilterCategory", "ItemCommodityStatus" }) do
            assert(rawget(Enum, name) == nil and rawget(Enum, name .. "Meta") == nil, name)
            documentedEnums[name] = nil
        end
        "#,
    )
    .expect("enums that the capture does not have");
}

fn names_left(env: &WowLuaEnv) -> String {
    env.eval(
        r#"
            local names = {}
            for name in pairs(documentedEnums) do names[#names + 1] = name end
            table.sort(names)
            return table.concat(names, " ")
            "#,
    )
    .expect("list missing enums")
}

#[test]
fn every_documented_enum_matches_the_client_documentation() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    load_documentation(&env);
    #[cfg(not(feature = "client-mists"))]
    remove_enums_of_mists(&env);

    // Some enums exist only in the game, others only on the character screens.
    let mut checked = 0;
    for screen in [ScreenKind::Game, ScreenKind::Login] {
        env.set_screen_mode(screen);
        let (found, failures): (i32, String) =
            env.eval(COMPARE_LUA).expect("compare documented enums");
        assert_eq!(failures, "", "{screen:?}");
        checked += found;
    }

    assert_eq!(names_left(&env), "");
    assert!(checked > 700, "only {checked} documented enums were found");
}

#[test]
fn enum_has_client_read_values_and_no_retail_additions() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    env.exec(
        r#"
        -- Listed by wowless, or read by client code only.
        assert(Enum.AccountStateLoadedFlags.AchievementsLoaded == "0x0000000000000001")
        -- Retail-only tables of the simulator.
        for _, name in ipairs({ "SecondsFormatterRounding", "ReputationSortType", "PingMode", "ClickBindingType", "QuestWatchType" }) do
            assert(rawget(Enum, name) == nil, name)
        end
        -- The secure environment copies the final tables.
        assert(__secureenv.Enum.BagIndex.Keyring == -2)
        assert(rawget(__secureenv.Enum, "ReputationSortType") == nil)
        "#,
    )
    .expect("client-read enum values");
    env.set_screen_mode(ScreenKind::Login);
    env.exec("assert(Enum.VasQueueStatus.Over_7_Days == 11)")
        .expect("client-read enum value of the character screens");
}

/// The Classic captures and clean room answer 528.
#[test]
fn the_quest_watch_constants_are_those_of_the_classic_clients() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    let constants: String = env
        .eval(
            r#"
            assert(rawget(Constants, "QuestWatchConsts") == nil)
            local values = {}
            for name, value in pairs(Constants.QuestWatchConsts_Classic) do
                table.insert(values, name .. "=" .. value)
            end
            table.sort(values)
            return table.concat(values, ",")
            "#,
        )
        .expect("quest watch constants");
    let world_quests = "MAX_WORLD_QUEST_HARD_WATCHES=5,MAX_WORLD_QUEST_WATCHES=1";
    let expected = if cfg!(feature = "client-mists") {
        format!("MAX_QUEST_WATCHES=25,{world_quests}")
    } else {
        world_quests.to_owned()
    };
    assert_eq!(constants, expected);
}

/// Clean room answer 414.
#[cfg(feature = "client-mists")]
#[test]
fn mists_numbers_the_world_quest_qualities_and_mission_states_from_one() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    env.exec(
        r#"
        assert(LE_WORLD_QUEST_QUALITY_COMMON == 1 and LE_WORLD_QUEST_QUALITY_RARE == 2)
        assert(LE_WORLD_QUEST_QUALITY_EPIC == 3 and NUM_LE_WORLD_QUEST_QUALITYS == 3)
        assert(LE_FOLLOWER_MISSION_COMPLETE_STATE_ALIVE == 1)
        assert(LE_FOLLOWER_MISSION_COMPLETE_STATE_DEAD == 2)
        assert(LE_FOLLOWER_MISSION_COMPLETE_STATE_SAVED == 3)
        assert(LE_FOLLOWER_MISSION_COMPLETE_STATE_OUT_OF_DURABILITY == 4)
        assert(NUM_LE_FOLLOWER_MISSION_COMPLETE_STATES == 4)
    "#,
    )
    .expect("the values of the Mists client");
}
