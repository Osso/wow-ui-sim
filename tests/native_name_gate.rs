#![cfg(modern_retail_api)]
//! `docs/specs/native-name-gate.md`: our own code publishes only native names.

#[path = "common/prefork_full_ui_preload.rs"]
mod preload;

use rilua::vm::closure::Closure;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
use sim_data_profile::api_profile;
use sim_data_profile::native_registration::{registration, single_screen_names};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

/// Each function in `_G` and in the `C_*` tables, one `name|origin` per line.
/// `ours` is a Rust function, or a Lua function that no stock file made. `alias` is a value
/// that has a second name too: a stock file can give a native function its own name.
const PUBLISHED: &str = r#"
local uses, rows = {}, {}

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
    local stock = source:find("AddOns", 1, true) or __is_hooked_function(value)
    if not stock then rows[#rows + 1] = table.concat(names, "|") end
end
return table.concat(rows, "\n")
"#;

fn is_hooked_function(state: &mut LuaState) -> LuaResult<u32> {
    let hooked = match state.stack_get(state.base) {
        Val::Function(function) => matches!(
            state.gc.closures.get(function),
            Some(Closure::Rust(closure)) if closure.name == "HookedFunction"
        ),
        _ => false,
    };
    state.push(Val::Bool(hooked));
    Ok(1)
}

fn is_allowed(name: &str) -> bool {
    let member = name.rsplit('.').next().unwrap_or(name);
    api_profile::contains(name) || registration(name).is_some() || member.starts_with("__")
}

/// The rows of our own functions; each row has all names of one function.
fn own_functions(env: &WowLuaEnv) -> Vec<Vec<String>> {
    env.loader_env()
        .rilua_mut()
        .register_function("__is_hooked_function", is_hooked_function)
        .expect("register the hook test");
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

/// The names that the gate removed when it was made: published by the program before it, and
/// in no list of the client. The gate does not read these files. If new client data makes a
/// name native, delete its line here.
const REMOVED: &str = if cfg!(feature = "client-wowforever") {
    include_str!("data/removed-names/wowforever.txt")
} else if cfg!(feature = "client-ptr") {
    include_str!("data/removed-names/ptr.txt")
} else {
    include_str!("data/removed-names/retail.txt")
};

#[test]
fn the_names_that_the_gate_removed_do_not_come_back() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    let present: String = env
        .eval(&format!(
            r#"
            local present = {{}}
            for name in ([[{REMOVED}]]):gmatch("%S+") do
                local space, member = name:match("^(.-)%.(.+)$")
                local owner = space and _G[space] or not space and _G
                if owner and owner[member or name] ~= nil then present[#present + 1] = name end
            end
            return table.concat(present, " ")
            "#
        ))
        .expect("read the removed names");
    assert_eq!(present, "");
}

/// Removed names that a stock `Blizzard_Deprecated*` file defines again, with their native
/// functions. The files need `loadDeprecationFallbacks`, which is on by default.
fn stock_definitions() -> Vec<(&'static str, &'static str)> {
    let mut names = vec![
        ("GuildInvite", "C_GuildInfo.Invite"),
        ("GuildUninvite", "C_GuildInfo.Uninvite"),
        ("GuildPromote", "C_GuildInfo.Promote"),
        ("GuildSetMOTD", "C_GuildInfo.SetMOTD"),
        ("GuildLeave", "C_GuildInfo.Leave"),
        ("GetGuildRosterMOTD", "C_GuildInfo.GetMOTD"),
    ];
    if !cfg!(feature = "client-wowforever") {
        let native = "C_SpecializationInfo.GetSpecialization";
        names.push(("GetSpecialization", native));
    }
    if cfg!(feature = "client-ptr") {
        names.extend([
            (
                "C_TransmogOutfitInfo.GetWeaponOptionsForSlot",
                "C_TransmogOutfitInfo.GetOptionsForSlot",
            ),
            (
                "C_TransmogOutfitInfo.SetViewedWeaponOptionForSlot",
                "C_TransmogOutfitInfo.SetViewedOptionForSlot",
            ),
        ]);
    }
    names
}

#[test]
fn a_stock_file_defines_a_removed_name_again() {
    let before = WowLuaEnv::new().expect("create Lua environment");
    let after = preload::load_full_game_ui().expect("load game UI");
    for (name, native) in stock_definitions() {
        let is_removed: bool = before.eval(&format!("return {name} == nil")).unwrap();
        assert!(is_removed, "{name} exists before the stock files");
        let is_stock: bool = after
            .eval(&format!("return {name} ~= nil and {name} == {native}"))
            .unwrap();
        assert!(is_stock, "{name} is not {native} after startup");
    }
}

#[test]
fn a_removed_name_is_nil_and_the_tool_has_its_place() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    env.exec(
        r#"
        assert(FireEvent == nil and C_Map.GetCurrentMapID == nil)
        assert(C_Guild == nil, "a namespace without a member does not stay")
        assert(C_ArtifactRelicForgeUI == nil and rawget(_G, "C_CombatLogSecure") == nil)
        assert(C_ReportSystem.InitiateReportPlayer == nil and C_ReportSystem.SendReportPlayer == nil)
        for _, name in ipairs({
            "AddEventFilter", "ClearEventFilters", "GetCurrentEntryInfo", "GetCurrentEventInfo",
            "GetEntryCount", "SeekToNewestEntry", "SeekToPreviousEntry", "ShouldShowCurrentEntry",
        }) do
            assert(C_CombatLog[name] == nil, name)
            assert(type(__secureenv.C_CombatLogSecure[name]) == "function", name)
        end
        assert(type(C_CombatLog.ApplyFilterSettings) == "function")
        assert(type(C_ArtifactUI.IsAtForge) == "function")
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

/// The functions of one kind of screen that are not as the client has them on `screen`:
/// native on their own screen, absent on the other.
fn wrong_screen_functions(env: &WowLuaEnv, screen: ScreenKind) -> Vec<String> {
    let is_wrong = |(name, is_glue): &(&str, bool)| {
        let expected = if *is_glue == screen.is_glue() {
            "native"
        } else {
            "absent"
        };
        let state: String = env
            .eval(&format!(
                r#"
                local space, member = ("{name}"):match("^(.-)%.(.+)$")
                local owner = space and (_G[space] or {{}}) or _G
                local value = owner[member or "{name}"]
                if value == nil then return "absent" end
                return debug.iscfunction(value) and "native" or "Lua"
                "#
            ))
            .expect("read a function of one screen");
        state != expected
    };
    let wrong = single_screen_names().filter(is_wrong);
    wrong.map(|(name, _)| name.to_owned()).collect()
}

#[test]
fn a_function_of_one_screen_is_native_there_and_absent_on_the_other() {
    let none = Vec::<String>::new();
    let env = WowLuaEnv::new().expect("create Lua environment");
    assert_eq!(wrong_screen_functions(&env, ScreenKind::Game), none);
    for screen in [
        ScreenKind::Login,
        ScreenKind::Game,
        ScreenKind::CharacterCreate,
    ] {
        env.set_screen_mode(screen);
        assert_eq!(wrong_screen_functions(&env, screen), none, "{screen:?}");
    }
    let env = WowLuaEnv::new_for_screen(ScreenKind::Login).expect("create Glue environment");
    assert_eq!(wrong_screen_functions(&env, ScreenKind::Login), none);
}
