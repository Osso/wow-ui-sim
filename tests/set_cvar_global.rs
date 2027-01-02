//! Integration tests for `src/lua_api/globals/set_cvar_verb.rs`.

use wow_ui_sim::lua_api::WowLuaEnv;

/// Forever publishes the six CVars: cvar_profile_wowforever.rs (wowless product wowf).
#[cfg(feature = "client-wowforever")]
#[test]
fn patch_12_0_7_named_defaults_are_published_on_forever() {
    env()
        .exec(
            r#"
            for name, default in pairs({
                assistedCombatReduceHighlights = '1',
                developerLogFilterDebug = '0',
                developerLogFilterError = '1',
                developerLogFilterFatal = '1',
                developerLogFilterNormal = '1',
                developerLogFilterSpam = '0',
            }) do
                assert(GetCVarDefault(name) == default, name)
                assert(C_CVar.GetCVarDefault(string.upper(name)) == default, name)
            end
        "#,
        )
        .expect("Forever publishes the pinned built-in defaults");
}

// The Classic clients have five of them: tests/classic_native_cvars.rs.
#[cfg(not(any(
    feature = "retail-12-0-7",
    feature = "client-wowforever",
    classic_client_api
)))]
#[test]
fn patch_12_0_7_named_defaults_are_absent_before_publication() {
    env()
        .exec(
            r#"
            -- Control: public CVar state remains usable before 12.0.7.
            assert(GetCVarDefault('nameplateShowEnemies') == '1')
            assert(C_CVar.SetCVar('nameplateShowEnemies', '0') == true)
            assert(GetCVar('nameplateShowEnemies') == '0')
            assert(C_CVar.GetCVarBool('nameplateShowEnemies') == false)
            assert(SetCVar('nameplateShowEnemies', GetCVarDefault('nameplateShowEnemies')) == true)
            assert(C_CVar.GetCVar('nameplateShowEnemies') == '1')
            assert(GetCVarBool('nameplateShowEnemies') == true)
            local function checkAbsent(name)
                local function checkNil(...)
                    assert(select('#', ...) == 1, name .. ': one nil result')
                    assert((...) == nil, name .. ': built-in not published')
                end
                checkNil(GetCVar(name))
                checkNil(C_CVar.GetCVar(name))
                checkNil(GetCVarDefault(name))
                checkNil(C_CVar.GetCVarDefault(name))
                assert(GetCVarBool(name) == false, name .. ': global bool')
                assert(C_CVar.GetCVarBool(name) == false, name .. ': namespace bool')
            end
            for _, name in ipairs({
                'assistedCombatReduceHighlights',
                'developerLogFilterDebug',
                'developerLogFilterError',
                'developerLogFilterFatal',
                'developerLogFilterNormal',
                'developerLogFilterSpam',
            }) do
                checkAbsent(name)
                checkAbsent(string.upper(name))
            end
        "#,
        )
        .expect("six built-in defaults absent before their publication epoch");
}

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("WowLuaEnv init")
}

#[test]
fn set_cvar_stores_string_value() {
    let env = env();
    let ok: bool = env
        .eval(r#"return SetCVar("nameplateShowAll", "1")"#)
        .unwrap();
    assert!(ok);
    let value = env.state().borrow().cvars.get("nameplateShowAll");
    assert_eq!(value.as_deref(), Some("1"));
}

#[test]
fn set_cvar_accepts_numeric_value() {
    let env = env();
    env.exec(r#"SetCVar("nameplateMaxDistance", 60)"#).unwrap();
    let value = env.state().borrow().cvars.get("nameplateMaxDistance");
    assert_eq!(value.as_deref(), Some("60"));
}

#[test]
fn set_cvar_accepts_fractional_numeric_value() {
    let env = env();
    env.exec(r#"SetCVar("uiScale", 0.75)"#).unwrap();
    let value = env.state().borrow().cvars.get("uiScale");
    assert_eq!(value.as_deref(), Some("0.75"));
}

#[test]
fn set_cvar_accepts_boolean_as_one_zero() {
    let env = env();
    env.exec(r#"SetCVar("nameplateShowEnemies", true)"#)
        .unwrap();
    let value = env.state().borrow().cvars.get("nameplateShowEnemies");
    assert_eq!(value.as_deref(), Some("1"));
    env.exec(r#"SetCVar("nameplateShowEnemies", false)"#)
        .unwrap();
    let value = env.state().borrow().cvars.get("nameplateShowEnemies");
    assert_eq!(value.as_deref(), Some("0"));
}

#[test]
fn set_cvar_fires_cvar_update_after_storing_value() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            RegisterCVar("runtimeEventProbe", "old")
            local observed, updates = nil, 0
            local frame = CreateFrame("Frame")
            frame:RegisterEvent("CVAR_UPDATE")
            frame:SetScript("OnEvent", function(_, event, name, value)
                if name == "runtimeEventProbe" then
                    updates = updates + 1
                    observed = table.concat({ event, name, tostring(value), GetCVar(name) }, ":")
                end
            end)
            SetCVar("runtimeEventProbe", "new")
            SetCVar("runtimeEventProbe", "new")
            assert(updates == 1, "the same text sends no event")
            return observed
            "#,
        )
        .unwrap();

    assert_eq!(result, "CVAR_UPDATE:runtimeEventProbe:new:new");
}

/// The captures know `nameplateShowAllPersonalAuras` only in lower case; stock callbacks compare the name exactly.
#[test]
fn the_event_does_not_carry_the_lower_case_key_of_a_capture() {
    let updates: String = env()
        .eval(
            r#"
            local updates = {}
            local frame = CreateFrame("Frame")
            frame:RegisterEvent("CVAR_UPDATE")
            frame:SetScript("OnEvent", function(_, _, name, value)
                table.insert(updates, name .. "=" .. value)
            end)
            C_CVar.SetCVar("nameplateShowAllPersonalAuras", "123")
            return table.concat(updates, " ")
            "#,
        )
        .unwrap();
    assert_eq!(updates, "nameplateShowAllPersonalAuras=123");
}

/// The stock registry finds its callbacks and cached values by the exact name of the event.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn the_stock_registry_follows_a_name_known_only_from_a_capture() {
    use crate::common::blizzard_addon_harness::with_blizzard_addon_closure;

    with_blizzard_addon_closure(&["Blizzard_SharedXMLBase"], &[], |env, _| {
        let actual: (bool, String, String) = env
            .eval(
                r#"
                local name = "nameplateShowAllPersonalAuras"
                CVarCallbackRegistry:SetCVarCachable(name)
                local before = CVarCallbackRegistry:GetCVarValue(name)
                local called
                CVarCallbackRegistry:RegisterCallback(name, function(_, value) called = value end, {})
                C_CVar.SetCVar(name, "123")
                return before ~= "123", tostring(called), CVarCallbackRegistry:GetCVarValue(name)
                "#,
            )
            .expect("the original CVarCallbackRegistry should run");
        assert_eq!(actual, (true, "123".into(), "123".into()));
    });
}

/// Clean-room answer 515: `SetCVar(name, value, scriptCVar)` of Mists, Era and Anniversary.
#[test]
fn the_script_name_gets_its_own_event_on_the_classic_clients() {
    let active = wow_ui_sim::client_profile::ACTIVE;
    let has_script_name = active.ships_api_documentation() && !active.shares_retail_12_api();
    let updates: String = env()
        .eval(
            r#"
            RegisterCVar("scriptNameProbe", "0")
            local updates = {}
            local frame = CreateFrame("Frame")
            frame:RegisterEvent("CVAR_UPDATE")
            frame:SetScript("OnEvent", function(_, _, name, value)
                table.insert(updates, name .. "=" .. value)
            end)
            C_CVar.SetCVar("SCRIPTNAMEPROBE", "1", "SCRIPT_PROBE")
            C_CVar.SetCVar("scriptNameProbe", "1", "SCRIPT_PROBE")
            C_CVar.SetCVar("scriptNameProbe", "1")
            return table.concat(updates, " ")
            "#,
        )
        .unwrap();
    let expected = if has_script_name {
        "scriptNameProbe=1 SCRIPT_PROBE=1 SCRIPT_PROBE=1"
    } else {
        "scriptNameProbe=1"
    };
    assert_eq!(updates, expected);
}

/// Clean room 287 for the C_CVar functions of Retail and Mists. The Wrath client is UNKNOWN.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn an_unregistered_cvar_is_refused_without_an_error() {
    env()
        .exec(
            r##"
            local updates = 0
            local frame = CreateFrame("Frame")
            frame:RegisterEvent("CVAR_UPDATE")
            frame:SetScript("OnEvent", function() updates = updates + 1 end)
            local function count(...) return select("#", ...) end
            for _, name in ipairs({ "__unregistered_cvar", "" }) do
                assert(count(C_CVar.SetCVar(name, "1")) == 0, "SetCVar")
                assert(count(C_CVar.SetCVarBitfield(name, 1, true)) == 0, "bitfield")
                assert(count(C_CVar.GetCVar(name)) == 1 and C_CVar.GetCVar(name) == nil, "GetCVar")
                assert(count(C_CVar.GetCVarBool(name)) == 1, "GetCVarBool count")
                assert(C_CVar.GetCVarBool(name) == nil, "GetCVarBool")
                assert(count(C_CVar.GetCVarDefault(name)) == 0, "GetCVarDefault")
                assert(count(C_CVar.GetCVarInfo(name)) == 0, "GetCVarInfo")
            end
            assert(updates == 0)
            C_CVar.RegisterCVar("__unregistered_cvar", "7")
            assert(C_CVar.GetCVar("__UNREGISTERED_CVAR") == "7", "the refused value is not stored")
            assert(C_CVar.SetCVar("__Unregistered_CVar", "8") == true and updates == 1)
            assert(C_CVar.GetCVar("__unregistered_cvar") == "8")
            "##,
        )
        .unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_cvar_name_that_is_no_text_is_a_usage_error() {
    env()
        .exec(
            r#"
            for _, call in ipairs({ "SetCVar", "GetCVar", "GetCVarBool", "GetCVarDefault" }) do
                for _, name in ipairs({ false, {} }) do
                    local ok, message = pcall(C_CVar[call], name)
                    assert(not ok and message:find("C_CVar." .. call, 1, true), call)
                end
                assert(not pcall(C_CVar[call]), call .. " without a name")
            end
            "#,
        )
        .unwrap();
}

/// The captures leave this native CVar out by name: `data/third-party/wowless/cvars-info/provenance.json`.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn the_character_speech_settings_cvar_is_registered() {
    env()
        .exec(
            r#"
            assert(C_CVar.GetCVarDefault("TTSUseCharacterSettings") == "1")
            assert(C_CVar.SetCVar("TTSUseCharacterSettings", "0") == true)
            assert(C_CVar.GetCVarBool("TTSUseCharacterSettings") == false)
            "#,
        )
        .unwrap();
}

#[cfg(feature = "client-wrath")]
#[test]
fn set_cvar_empty_name_returns_false() {
    let env = env();
    let ok: bool = env.eval(r#"return SetCVar("", "1")"#).unwrap();
    assert!(!ok);
}

#[test]
fn c_cvar_get_reads_back_the_value_set_via_global() {
    let env = env();
    env.exec(r#"SetCVar("showTimestamps", "chat")"#).unwrap();
    let value: String = env
        .eval(r#"return C_CVar.GetCVar("showTimestamps")"#)
        .unwrap();
    assert_eq!(value, "chat");
}

#[test]
fn register_cvar_exposes_runtime_default_through_global_and_namespace() {
    let env = env();
    let (global_value, namespace_value, default_value): (String, String, String) = env
        .eval(
            r#"
            RegisterCVar("__codex_register_default", "1")
            RegisterCVar("__codex_register_default", "1") -- the second call fills the default
            return GetCVar("__codex_register_default"),
                   C_CVar.GetCVar("__codex_register_default"),
                   GetCVarDefault("__codex_register_default")
            "#,
        )
        .unwrap();
    assert_eq!(global_value, "1");
    assert_eq!(namespace_value, "1");
    assert_eq!(default_value, "1");
}

#[test]
fn register_cvar_accepts_finite_numeric_defaults_from_both_surfaces() {
    env()
        .exec(
            r#"
            for index, register in ipairs({ RegisterCVar, C_CVar.RegisterCVar }) do
                for _, entry in ipairs({
                    { 'zero', 0, '0' },
                    { 'positive', 17, '17' },
                    { 'fraction', 0.75, '0.75' },
                    { 'negative', -2.5, '-2.5' },
                }) do
                    local name = '__numeric_default_' .. index .. '_' .. entry[1]
                    register(name, entry[2])
                    register(name, entry[2]) -- the second call fills the default
                    assert(GetCVar(name) == entry[3], name .. ' current')
                    assert(C_CVar.GetCVar(name) == entry[3], name .. ' namespace current')
                    assert(GetCVarDefault(name) == entry[3], name .. ' default')
                    assert(C_CVar.GetCVarDefault(name) == entry[3], name .. ' namespace default')
                end
            end
            -- Datamine SettingsCore's actual call must register a readable string value.
            C_CVar.RegisterCVar('debugTargetInfo', 0)
            assert(C_CVar.GetCVar('debugTargetInfo') == '0')
            "#,
        )
        .unwrap();
}

#[test]
fn register_cvar_numeric_default_preserves_existing_override_and_first_default() {
    env()
        .exec(
            r#"
            for index, register in ipairs({ RegisterCVar, C_CVar.RegisterCVar }) do
                local name = '__numeric_override_' .. index
                register(name, 0)
                register(name, 0) -- the second call fills the default
                SetCVar(name, '1.25')
                assert(GetCVar(name) == '1.25')
                assert(GetCVarDefault(name) == '0')
                register(name, 6)
                assert(GetCVar(name) == '1.25')
                assert(GetCVarDefault(name) == '0')
            end
            "#,
        )
        .unwrap();
}

#[test]
fn register_cvar_rejects_nonfinite_and_unsupported_defaults() {
    env()
        .exec(
            r#"
            for index, register in ipairs({ RegisterCVar, C_CVar.RegisterCVar }) do
                for suffix, value in pairs({ bool = true, table = {}, infinite = math.huge }) do
                    local name = '__invalid_register_' .. index .. '_' .. suffix
                    local ok = pcall(register, name, value)
                    assert(not ok, name .. ' should reject unsupported default')
                    assert(GetCVar(name) == nil, name .. ' should remain unknown')
                end
            end
            "#,
        )
        .unwrap();
}

#[test]
fn register_cvar_makes_unknown_cvar_visible_with_zero_default() {
    let env = env();
    let (value, default, enabled): (String, String, bool) = env
        .eval(
            r#"
            RegisterCVar("__codex_register_zero_default")
            RegisterCVar("__codex_register_zero_default") -- the second call fills the default
            return GetCVar("__codex_register_zero_default"), GetCVarDefault("__codex_register_zero_default"), GetCVarBool("__codex_register_zero_default")
            "#,
        )
        .unwrap();
    assert_eq!(value, "0");
    assert_eq!(default, "0");
    assert!(!enabled);
}

#[test]
fn register_cvar_preserves_explicit_empty_default_lifecycle() {
    env()
        .exec(
            r#"
        for index, register in ipairs({RegisterCVar, C_CVar.RegisterCVar}) do
            local name = '__empty_default_lifecycle_' .. index
            assert(GetCVar(name) == nil)
            register(name, '')
            assert(GetCVar(name) == '', 'explicit empty default must stay empty')
            assert(C_CVar.GetCVar(name) == '')
            register(name, '') -- the second call fills the default
            assert(GetCVarDefault(name) == '')
            assert(C_CVar.GetCVarDefault(name) == '')
            register(name, 'replacement')
            assert(GetCVar(name) == '', 'registration must preserve the first default')
            SetCVar(name, '1.25')
            register(name, '')
            assert(GetCVar(name) == '1.25', 'registration must preserve overrides')
            assert(C_CVar.GetCVarDefault(name) == '', 'override must not replace default')
        end
    "#,
        )
        .unwrap();
}

#[test]
fn register_cvar_nil_default_retains_zero_policy() {
    env().exec(r#"
        for index, register in ipairs({RegisterCVar, C_CVar.RegisterCVar}) do
            local name = '__nil_default_' .. index
            assert(GetCVar(name) == nil)
            register(name, nil)
            register(name, nil) -- the second call fills the default
            assert(GetCVar(name) == '0')
            assert(C_CVar.GetCVarDefault(name) == '0')
            register(name, '')
            assert(GetCVarDefault(name) == '0', 'empty registration cannot replace existing default')
        end
    "#).unwrap();
}

#[test]
fn empty_cvar_registration_preserves_classic_castbar_scale_default() {
    env()
        .exec(
            r#"
        -- ClassicCastBarForever's fresh-profile ReadCVar/GetCVarValue path.
        local function ReadCVar(name)
            if C_CVar and C_CVar.GetCVar then
                local ok, value = pcall(C_CVar.GetCVar, name)
                if ok and type(value) == 'string' and value ~= '' then return value end
            end
            if GetCVar then
                local ok, value = pcall(GetCVar, name)
                if ok and type(value) == 'string' and value ~= '' then return value end
            end
        end
        local function GetCVarValue(name)
            local value = ReadCVar(name)
            if value then return value end
            if C_CVar and C_CVar.RegisterCVar then
                pcall(C_CVar.RegisterCVar, name, '')
                return ReadCVar(name)
            end
        end
        local name = 'ClassicCastBarForever_scale'
        assert(GetCVar(name) == nil, 'fixture must start with an unknown CVar')
        local db = {scale = 1}
        local scale = GetCVarValue(name)
        if scale then db.scale = tonumber(scale) or db.scale end
        assert(db.scale == 1, 'fresh empty registration must retain addon scale default')
        local frame = CreateFrame('Frame')
        frame:SetScale(db.scale)
        assert(frame:GetScale() == 1)
        SetCVar(name, '1.25')
        scale = GetCVarValue(name)
        if scale then db.scale = tonumber(scale) or db.scale end
        frame:SetScale(db.scale)
        assert(frame:GetScale() == 1.25, 'persisted nonempty scale remains usable')
    "#,
        )
        .unwrap();
}

/// Clean room 318 (VERIFIED on Retail and Mists; the Wrath client is UNKNOWN).
#[cfg(not(feature = "client-wrath"))]
#[test]
fn the_first_registration_without_a_stored_value_leaves_the_default_empty() {
    env()
        .exec(
            r##"
            local name = "__first_registration"
            C_CVar.RegisterCVar(name, "7")
            assert(C_CVar.GetCVar(name) == "7")
            assert(select("#", C_CVar.GetCVarDefault(name)) == 1, "one nil for a registered name")
            assert(C_CVar.GetCVarDefault(name) == nil)
            assert(select("#", C_CVar.GetCVarInfo(name)) == 7)
            C_CVar.RegisterCVar(name, "9")
            assert(C_CVar.GetCVar(name) == "7", "the current value stays")
            assert(C_CVar.GetCVarDefault(name) == "9")
            "##,
        )
        .unwrap();
}

/// The existing value is one that an earlier session stored.
#[test]
fn c_cvar_register_cvar_sets_default_without_overwriting_existing_value() {
    let env = env();
    let name = "__codex_register_preserve_override";
    env.state().borrow().cvars.set_imported(name, "1");
    #[cfg(not(feature = "client-wrath"))]
    env.exec("assert(GetCVar('__codex_register_preserve_override') == nil, 'not registered yet')")
        .unwrap();
    let (before, after): (String, String) = env
        .eval(
            r#"
            C_CVar.RegisterCVar("__codex_register_preserve_override", "0")
            return GetCVar("__codex_register_preserve_override"), GetCVarDefault("__codex_register_preserve_override")
            "#,
        )
        .unwrap();
    assert_eq!(before, "1");
    assert_eq!(after, "0");
}

#[test]
fn legacy_cvar_compat_globals_exist_before_framexml_loads() {
    let env = env();
    let (register_cvar, get_bitfield, set_bitfield, reset_test): (String, String, String, String) =
        env.eval(
            r#"
            return type(RegisterCVar),
                   type(GetCVarBitfield),
                   type(SetCVarBitfield),
                   type(ResetTestCvars)
            "#,
        )
        .unwrap();
    assert_eq!(register_cvar, "function");
    assert_eq!(get_bitfield, "function");
    assert_eq!(set_bitfield, "function");
    assert_eq!(reset_test, "function");
}

#[test]
fn clamp_exists_during_bootstrap() {
    let env = env();
    let (high, low, mid, saturate): (i32, i32, i32, f64) = env
        .eval(
            r#"
            return Clamp(8, 1, 5), Clamp(-2, 1, 5), Clamp(3, 1, 5), Saturate(1.5)
            "#,
        )
        .unwrap();
    assert_eq!(high, 5);
    assert_eq!(low, 1);
    assert_eq!(mid, 3);
    assert_eq!(saturate, 1.0);
}
