//! Behavioral coverage for WoW error-handler and secure-call error delivery.

use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;

fn capture_errors(env: &WowLuaEnv) {
    env.exec(
        r#"
        RawLoadErrors = {}
        seterrorhandler(function(message)
            RawLoadErrors[#RawLoadErrors + 1] = message
        end)
        "#,
    )
    .unwrap();
}

#[test]
fn seterrorhandler_nil_uses_native_usage_and_success_returns_nothing() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local ok, err = pcall(seterrorhandler, nil)
        assert(ok == false and err == 'Usage: seterrorhandler(errfunc)', tostring(err))
        local handler = function() end
        assert(select('#', seterrorhandler(handler)) == 0)
        assert(geterrorhandler() == handler)
        "#,
    )
    .unwrap();
}

#[test]
fn securecall_reports_raw_strings_unknown_errors_and_missing_functions() {
    let env = WowLuaEnv::new().unwrap();
    capture_errors(&env);
    env.exec(
        r#"
        local ok, result = pcall(function() return securecallfunction(error, 'hello') end)
        assert(ok and result == nil)
        assert(RawLoadErrors[1] == 'hello', RawLoadErrors[1])

        local tableOk, tableResult = pcall(function()
            return securecallfunction(error, { key = 'value' })
        end)
        assert(tableOk and tableResult == nil)
        assert(RawLoadErrors[2] == 'UNKNOWN ERROR', RawLoadErrors[2])

        local missingOk, missingResult = pcall(securecallfunction)
        assert(missingOk and missingResult == nil)
        assert(RawLoadErrors[3] == 'attempt to call a nil value', RawLoadErrors[3])
        "#,
    )
    .unwrap();
}

#[test]
fn securecall_replaces_star_source_with_frame_name_or_object_type() {
    let env = WowLuaEnv::new().unwrap();
    capture_errors(&env);
    env.exec(
        r#"
        local named = CreateFrame('Frame', 'WowlessEHTestFrame')
        local namedChunk = loadstring([[
            local _ = ...
            WowlessEHTestGlobal1 = WowlessEHTestGlobal1 + 1
        ]], '*:OnBanana')
        securecall(namedChunk, named)
        assert(RawLoadErrors[1] ==
            [[[string "WowlessEHTestFrame:OnBanana"]:1: attempt to perform arithmetic on global 'WowlessEHTestGlobal1' (a nil value)]],
            RawLoadErrors[1])

        local unnamed = CreateFrame('Frame')
        local unnamedChunk = loadstring([[
            local _ = ...
            WowlessEHTestGlobal2 = WowlessEHTestGlobal2 + 1
        ]], '*:OnBanana')
        securecall(unnamedChunk, unnamed)
        assert(RawLoadErrors[2] ==
            [[[string "Frame:OnBanana"]:1: attempt to perform arithmetic on global 'WowlessEHTestGlobal2' (a nil value)]],
            RawLoadErrors[2])
        "#,
    )
    .unwrap();
}

#[test]
fn securecallmethod_uses_raw_lookup_and_reports_raw_failures() {
    let env = WowLuaEnv::new().unwrap();
    capture_errors(&env);
    env.exec(
        r#"
        local function packed(...)
            return { pcall(...) }
        end
        local proxy = setmetatable({}, { __index = { run = function() return true end } })
        local results = packed(securecallmethod, proxy, 'run')
        assert(results[1] == true and #results == 1)
        assert(RawLoadErrors[1] == 'attempt to call a nil value', RawLoadErrors[1])

        local missing = packed(securecallmethod, {}, 'run')
        assert(missing[1] == true and #missing == 1)
        assert(RawLoadErrors[2] == 'attempt to call a nil value', RawLoadErrors[2])

        local failing = { run = function() error('oops', 0) end }
        assert(packed(securecallmethod, failing, 'run')[1] == true)
        assert(RawLoadErrors[3] == 'oops', RawLoadErrors[3])

        local add = { run = function(self, a, b) return a + b, 'done' end }
        local first, second = securecallmethod(add, 'run', 3, 5)
        assert(first == 8 and second == 'done')
        assert(#packed(securecallmethod, { run = function() end }, 'run') == 1)
        "#,
    )
    .unwrap();
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn securecopy_errors_use_native_prefix_depth_limit_and_taint_suffix() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        forceinsecure()
        local chunk = loadstring([[
            local ok, depth = pcall(securecopy, { key = {} }, { maxTraversalDepth = 1 })
            assert(not ok)
            assert(depth == 'securecopy(): attempted to deep copy a table exceeding the maximum traversal depth of 1\nLua Taint: *** ForceTaint_Strong ***', depth)
            local frame = CreateFrame('Frame')
            local frameOk, frameError = pcall(securecopy, frame)
            assert(not frameOk)
            assert(frameError == 'securecopy(): cannot securely copy a script object table (operation not permitted by this call)\nLua Taint: *** ForceTaint_Strong ***', frameError)
        ]])
        chunk()
        "#,
    )
    .unwrap();
}

#[test]
fn loader_reports_toc_compile_and_runtime_errors_raw_to_handler() {
    let env = WowLuaEnv::new().unwrap();
    capture_errors(&env);
    let root = tempfile::tempdir().unwrap();
    let addon = root.path().join("RawLoadErrorProbe");
    std::fs::create_dir(&addon).unwrap();
    std::fs::write(
        addon.join("RawLoadErrorProbe.toc"),
        "## Interface: 120105\nrt.lua\nsyn.lua\n",
    )
    .unwrap();
    std::fs::write(addon.join("rt.lua"), "error('raw runtime')\n").unwrap();
    std::fs::write(addon.join("syn.lua"), "local = broken\n").unwrap();
    let result = load_addon(&env.loader_env(), &addon.join("RawLoadErrorProbe.toc")).unwrap();
    assert!(!result.warnings.is_empty());
    env.exec(
        r#"
        assert(#RawLoadErrors == 2, #RawLoadErrors)
        assert(RawLoadErrors[1] ==
            'Interface/AddOns/RawLoadErrorProbe/rt.lua:1: raw runtime', RawLoadErrors[1])
        assert(RawLoadErrors[2]:find('Interface/AddOns/RawLoadErrorProbe/syn.lua:1:', 1, true),
            RawLoadErrors[2])
        for _, message in ipairs(RawLoadErrors) do
            assert(not message:find('Lua error:', 1, true), message)
            assert(not message:find('stack traceback:', 1, true), message)
        end
        "#,
    )
    .unwrap();
}

#[test]
fn xml_inline_syntax_error_reports_raw_and_processing_continues() {
    let env = WowLuaEnv::new().unwrap();
    capture_errors(&env);
    let root = tempfile::tempdir().unwrap();
    let addon = root.path().join("InlineSyntaxProbe");
    std::fs::create_dir(&addon).unwrap();
    std::fs::write(
        addon.join("InlineSyntaxProbe.toc"),
        "## Interface: 120105\nprobe.xml\n",
    )
    .unwrap();
    std::fs::write(
        addon.join("probe.xml"),
        r#"<Ui>
        <Script>InlineBefore = true</Script>
        <Script>local = broken</Script>
        <Script>InlineAfter = true</Script>
        </Ui>"#,
    )
    .unwrap();
    let result = load_addon(&env.loader_env(), &addon.join("InlineSyntaxProbe.toc")).unwrap();
    assert!(!result.warnings.is_empty());
    env.exec(
        r#"
        assert(InlineBefore and InlineAfter)
        assert(#RawLoadErrors == 1, #RawLoadErrors)
        assert(RawLoadErrors[1]:find('unexpected symbol', 1, true), RawLoadErrors[1])
        assert(not RawLoadErrors[1]:find('Lua error:', 1, true), RawLoadErrors[1])
        assert(not RawLoadErrors[1]:find('stack traceback:', 1, true), RawLoadErrors[1])
        "#,
    )
    .unwrap();
}
