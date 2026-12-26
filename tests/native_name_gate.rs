#![cfg(modern_retail_api)]
//! `docs/specs/native-name-gate.md`: our own code publishes only native names.

#[path = "common/prefork_full_ui_preload.rs"]
mod preload;

use sim_data_profile::{api_profile, native_keep};
use wow_ui_sim::lua_api::WowLuaEnv;

/// Each function in `_G` and in the `C_*` tables, one `name|origin` per line.
/// `ours` is a Rust function, or a Lua function that no stock file made. `alias` is a value
/// that has a second name too: a stock file can give a native function its own name.
const PUBLISHED: &str = r#"
local uses, rows = {}, {}
local hooked = __wow_hooksecurefunc_wrapper_ids

local function visit(prefix, tbl)
    for key, value in pairs(tbl) do
        if type(key) == "string" and type(value) == "function" then
            local names = uses[value] or {}
            uses[value] = names
            names[#names + 1] = prefix .. key
        end
    end
end

visit("", _G)
for key, value in pairs(_G) do
    if type(key) == "string" and type(value) == "table" then
        local library = key == "string" or key == "table" or key == "math"
        if library or key:sub(1, 2) == "C_" then visit(key .. ".", value) end
    end
end

for value, names in pairs(uses) do
    local source = debug.getinfo(value, "S").source
    local stock = source:find("AddOns", 1, true) or hooked[value] ~= nil
    if not stock then rows[#rows + 1] = table.concat(names, "|") end
end
return table.concat(rows, "\n")
"#;

/// Forever has `require` as a second name of the declared `import`.
fn is_native(name: &str) -> bool {
    let is_require = cfg!(feature = "client-wowforever") && name == "require";
    api_profile::contains(name) || is_require
}

fn is_allowed(name: &str) -> bool {
    let member = name.rsplit('.').next().unwrap_or(name);
    is_native(name) || native_keep::contains(name) || member.starts_with("__")
}

/// The rows of our own functions; each row has all names of one function.
fn own_functions(env: &WowLuaEnv) -> Vec<Vec<String>> {
    let rows: String = env.eval(PUBLISHED).expect("read published functions");
    let split = |row: &str| row.split('|').map(str::to_owned).collect();
    rows.lines().map(split).collect()
}

#[test]
fn only_native_and_kept_names_exist_before_the_first_stock_file() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    let functions = own_functions(&env);
    assert!(functions.len() > 5000, "found {}", functions.len());
    let mut extra: Vec<_> = functions.into_iter().flatten().collect();
    extra.retain(|name| !is_allowed(name));
    extra.sort();
    assert!(extra.is_empty(), "{} names: {extra:#?}", extra.len());
}

#[test]
fn startup_does_not_publish_another_name() {
    let env = preload::load_full_game_ui().expect("load game UI");
    let mut extra = own_functions(&env);
    extra.retain(|names| !names.iter().any(|name| is_allowed(name)));
    extra.sort();
    assert!(extra.is_empty(), "{} functions: {extra:#?}", extra.len());
}

#[test]
fn a_removed_name_is_nil_and_the_tool_has_its_place() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    env.exec(
        r#"
        assert(FireEvent == nil and C_Map.GetCurrentMapID == nil)
        assert(C_Guild == nil, "a namespace without a member does not stay")
        assert(type(C_Map.GetBestMapForUnit) == "function")
        assert(type(C_SpectatingUI.IsSpectating) == "function")
        local received
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("BAG_UPDATE")
        frame:SetScript("OnEvent", function(_, event, bag) received = event .. bag end)
        A_Admin.FireEvent("BAG_UPDATE", 2)
        assert(received == "BAG_UPDATE2")
        "#,
    )
    .expect("gate the public names");
}
