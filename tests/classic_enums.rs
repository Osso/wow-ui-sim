//! `Enum` of Mists, Era and Anniversary against the client's own documentation.
#![cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use std::path::PathBuf;

use wow_ui_sim::lua_api::WowLuaEnv;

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
        checked = checked + 1
        local values, meta = rawget(Enum, name), rawget(Enum, name .. "Meta")
        check(type(values) == "table" and type(meta) == "table", name .. " is missing")
        if type(values) == "table" and type(meta) == "table" then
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

#[test]
fn every_documented_enum_matches_the_client_documentation() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    env.exec(COLLECT_LUA).expect("collect documentation tables");
    for file in documentation_files() {
        let source = std::fs::read_to_string(&file)
            .unwrap_or_else(|error| panic!("read {}: {error}", file.display()));
        env.exec(&format!("setfenv(1, documentationEnvironment)\n{source}"))
            .unwrap_or_else(|error| panic!("run {}: {error}", file.display()));
    }

    // Documented on the three clients, but only the Mists capture has them.
    #[cfg(not(feature = "client-mists"))]
    env.exec(
        r#"
        for _, name in ipairs({ "AuctionHouseFilterCategory", "ItemCommodityStatus" }) do
            assert(rawget(Enum, name) == nil and rawget(Enum, name .. "Meta") == nil, name)
            documentedEnums[name] = nil
        end
        "#,
    )
    .expect("enums that the capture does not have");

    let (checked, failures): (i32, String) =
        env.eval(COMPARE_LUA).expect("compare documented enums");

    assert!(checked > 700, "only {checked} documented enums were found");
    assert_eq!(failures, "");
}

#[test]
fn enum_has_client_read_values_and_no_retail_additions() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    env.exec(
        r#"
        -- Listed by wowless, or read by client code only.
        assert(Enum.AccountStateLoadedFlags.AchievementsLoaded == "0x0000000000000001")
        assert(Enum.VasQueueStatus.Over_7_Days == 11)
        assert(Enum.QuestWatchType.Manual == 1 and Enum.QuestWatchTypeMeta.NumValues == 2)
        -- Retail-only tables of the simulator.
        for _, name in ipairs({ "SecondsFormatterRounding", "ReputationSortType", "PingMode", "ClickBindingType" }) do
            assert(rawget(Enum, name) == nil, name)
        end
        -- The secure environment copies the final tables.
        assert(__secureenv.Enum.BagIndex.Keyring == -2)
        assert(rawget(__secureenv.Enum, "ReputationSortType") == nil)
        "#,
    )
    .expect("client-read enum values");
}
