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

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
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
        local namedChunk = loadstring(
            'local _ = ...; WowlessEHTestGlobal1 = WowlessEHTestGlobal1 + 1', '*:OnBanana')
        securecall(namedChunk, named)
        assert(RawLoadErrors[1] ==
            [[[string "WowlessEHTestFrame:OnBanana"]:1: attempt to perform arithmetic on global 'WowlessEHTestGlobal1' (a nil value)]],
            RawLoadErrors[1])

        local unnamed = CreateFrame('Frame')
        local unnamedChunk = loadstring(
            'local _ = ...; WowlessEHTestGlobal2 = WowlessEHTestGlobal2 + 1', '*:OnBanana')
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
        assert(select('#', securecallmethod(failing, 'run')) == 0, 'no values after an error')
        "#,
    )
    .unwrap();
}

/// Answer 425 B2: the arguments are checked before the call, as by the standard Lua library.
#[test]
fn securecallmethod_raises_type_errors_for_wrong_arguments() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r##"
        local function rejects(expected, call)
            local ok, message = pcall(call)
            expected = "bad argument " .. expected
            assert(not ok and message:sub(-#expected) == expected, tostring(message))
        end
        rejects("#1 to 'securecallmethod' (table expected, got no value)",
            function() securecallmethod() end)
        rejects("#1 to 'securecallmethod' (table expected, got nil)",
            function() securecallmethod(nil, "run") end)
        rejects("#2 to 'securecallmethod' (string expected, got no value)",
            function() securecallmethod({}) end)
        rejects("#2 to 'securecallmethod' (string expected, got number)",
            function() securecallmethod({ [1] = print }, 1) end)
        "##,
    )
    .unwrap();
}

/// Answer 425 B1a: nil and no argument are secure, also for an insecure caller.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn issecurevalue_accepts_nil_and_no_argument() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        forceinsecure()
        local secure, source = issecurevalue()
        assert(secure == true and source == nil)
        secure, source = issecurevalue(nil)
        assert(secure == true and source == nil)
        assert(issecurevalue({}) == false)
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

const INLINE_SYNTAX_LUA: &str = r#"
        assert(InlineBefore and InlineAfter)
        assert(#RawLoadErrors == 1, #RawLoadErrors)
        assert(RawLoadErrors[1]:find('unexpected symbol', 1, true), RawLoadErrors[1])
        assert(not RawLoadErrors[1]:find('Lua error:', 1, true), RawLoadErrors[1])
        assert(not RawLoadErrors[1]:find('stack traceback:', 1, true), RawLoadErrors[1])
        "#;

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
        <Script>return 'syntax' +</Script>
        <Script>InlineAfter = true</Script>
        </Ui>"#,
    )
    .unwrap();
    load_addon(&env.loader_env(), &addon.join("InlineSyntaxProbe.toc")).unwrap();
    env.exec(INLINE_SYNTAX_LUA).unwrap();
}

#[test]
fn error_handler_inline_xml_stack_starts_at_first_lua_token() {
    let env = WowLuaEnv::new().unwrap();
    load_test_xml(
        &env,
        "InlineLinesProbe",
        r#"<Ui>
        <Script>
            InlineStackFirstGlobal = true
            InlineStackSecondGlobal = true
            InlineStack = (function()
                local stack = debugstack(1, 1, 0)
                return stack
            end)()
        </Script>
        </Ui>"#,
    );
    let stack: String = env.eval("return InlineStack").unwrap();
    let lines: Vec<_> = stack.lines().collect();
    assert_eq!(lines.len(), 2, "{stack}");
    assert!(lines[0].contains(":4: in function <"), "{stack}");
    assert!(lines[0].ends_with(":3>"), "{stack}");
    assert!(lines[1].ends_with(":6: in main chunk"), "{stack}");
}

fn write_test_addon(root: &std::path::Path, name: &str, xml: &str) -> std::path::PathBuf {
    let addon = root.join(name);
    std::fs::create_dir_all(&addon).unwrap();
    let toc = addon.join(format!("{name}.toc"));
    std::fs::write(&toc, format!("## Interface: 120105\n{name}.xml\n")).unwrap();
    std::fs::write(addon.join(format!("{name}.xml")), xml).unwrap();
    toc
}

fn load_test_xml(env: &WowLuaEnv, name: &str, xml: &str) {
    let root = tempfile::tempdir().unwrap();
    let toc = write_test_addon(root.path(), name, xml);
    load_addon(&env.loader_env(), &toc).unwrap();
}

const FONTSTRING_SIZE_XML: &str = r#"<Ui>
          <Frame name="FontStringReviewParent" parent="UIParent">
            <Size x="300" y="100"/>
            <Layers><Layer level="ARTWORK">
              <FontString parentKey="Auto" justifyH="LEFT"><Anchors><Anchor point="LEFT"/></Anchors></FontString>
              <FontString parentKey="ZeroWidth" text="Hello" justifyH="LEFT"><Size x="0" y="14"/><Anchors><Anchor point="LEFT"/></Anchors></FontString>
              <FontString parentKey="Empty"/>
              <FontString parentKey="OneZero"><Size x="1" y="0"/></FontString>
              <FontString parentKey="ZeroOne"><Size x="0" y="1"/></FontString>
              <FontString parentKey="ZeroZero"><Size x="0" y="0"/></FontString>
            </Layer></Layers>
          </Frame>
        </Ui>"#;

#[test]
fn xml_fontstrings_preserve_auto_text_sizing_and_report_empty_unit_size() {
    let env = WowLuaEnv::new().unwrap();
    load_test_xml(&env, "FontStringReview", FONTSTRING_SIZE_XML);
    env.exec(
        r#"
        local p = FontStringReviewParent
        p.Auto:SetText("Measured label")
        local measured = p.Auto:GetStringWidth()
        assert(measured > 1, tostring(measured))
        assert(math.abs(p.Auto:GetWidth() - measured) < 1, tostring(p.Auto:GetWidth()) .. " vs " .. tostring(measured))
        assert(p.ZeroWidth:GetText() == "Hello" and p.ZeroWidth:GetHeight() == 14)
        assert(p.ZeroWidth:GetWidth() > 1, tostring(p.ZeroWidth:GetWidth()))
        for _, key in ipairs({"Empty", "OneZero", "ZeroOne", "ZeroZero"}) do
            local w, h = p[key]:GetSize()
            assert(w == 1 and h == 1, key .. ": " .. tostring(w) .. "x" .. tostring(h))
        end
        "#,
    )
    .unwrap();
}

const NUMERIC_KEY_VALUES_LUA: &str = r#"
        local f = CreateFrame("Frame", nil, UIParent, "KeyValueReviewTemplate")
        assert(type(f.scale) == "string" and f.scale == "0.7", tostring(f.scale))
        assert(math.abs(f:GetScale() - 0.7) < 1e-6, tostring(f:GetScale()))
        local g = CreateFrame("Frame", nil, UIParent)
        g:SetSize("12", "34")
        assert(g:GetWidth() == 12 and g:GetHeight() == 34)
        g:SetWidth("56")
        g:SetHeight("78")
        assert(g:GetWidth() == 56 and g:GetHeight() == 78)
        g:SetAlpha("0.5")
        assert(math.abs(g:GetAlpha() - 0.5) < 1e-6, tostring(g:GetAlpha()))
        g:SetPoint("TOPLEFT", UIParent, "TOPLEFT", "5", "-7")
        local _, _, _, x, y = g:GetPoint(1)
        assert(x == 5 and y == -7, tostring(x) .. "," .. tostring(y))
        "#;

#[test]
fn xml_untyped_numeric_key_values_stay_strings_and_setters_coerce_them() {
    let env = WowLuaEnv::new().unwrap();
    load_test_xml(
        &env,
        "KeyValueReview",
        r#"<Ui>
          <Frame name="KeyValueReviewTemplate" virtual="true">
            <KeyValues><KeyValue key="scale" value="0.7"/></KeyValues>
            <Scripts><OnLoad>self:SetScale(self.scale or 1)</OnLoad></Scripts>
          </Frame>
        </Ui>"#,
    );
    env.exec(NUMERIC_KEY_VALUES_LUA).unwrap();
}

const TEMPLATE_ON_SHOW_LUA: &str = r#"
        OnShowCount = 0
        local counted = CreateFrame("Frame", nil, UIParent, "OnShowCountTemplate")
        assert(counted ~= nil and OnShowCount == 1, tostring(OnShowCount))
        RawLoadErrors = {}
        local ok, frame = pcall(CreateFrame, "Frame", "OnShowErrorTarget", UIParent, "OnShowErrorTemplate")
        assert(ok and frame ~= nil, tostring(frame))
        local found = false
        for _, message in ipairs(RawLoadErrors) do
            if tostring(message):find("OnShow template boom", 1, true) then found = true end
        end
        assert(found, "OnShow error did not reach the error handler")
        "#;

#[test]
fn template_on_show_fires_once_and_reports_errors_without_aborting_create_frame() {
    let env = WowLuaEnv::new().unwrap();
    capture_errors(&env);
    load_test_xml(
        &env,
        "TemplateOnShowReview",
        r#"<Ui>
          <Frame name="OnShowCountTemplate" virtual="true">
            <Scripts><OnShow>OnShowCount = (OnShowCount or 0) + 1</OnShow></Scripts>
          </Frame>
          <Frame name="OnShowErrorTemplate" virtual="true">
            <Scripts><OnShow>error("OnShow template boom")</OnShow></Scripts>
          </Frame>
        </Ui>"#,
    );
    env.exec(TEMPLATE_ON_SHOW_LUA).unwrap();
}

#[test]
fn non_ascii_chunk_name_error_reporting_does_not_panic() {
    let env = WowLuaEnv::new().unwrap();
    capture_errors(&env);
    env.exec(
        r#"
        local line = "--" .. string.rep("a", 40) .. string.char(0xc3, 0xa9) .. "bc"
        local chunk = loadstring(line .. "\nerror('boom')")
        securecall(chunk)
        assert(#RawLoadErrors == 1, #RawLoadErrors)
        assert(tostring(RawLoadErrors[1]):find("boom", 1, true), tostring(RawLoadErrors[1]))
        "#,
    )
    .unwrap();
}

#[test]
fn xml_wrapper_cache_reuses_handler_for_the_same_declaration_and_environment() {
    let env = WowLuaEnv::new().unwrap();
    // A literal field assignment takes a fast path that bypasses the XML wrapper.
    load_test_xml(
        &env,
        "SharedXmlWrapper",
        r#"<Ui>
          <Frame name="SharedXmlWrapperTemplate" virtual="true">
            <Scripts><OnShow>local receiver = self; return receiver</OnShow></Scripts>
          </Frame>
        </Ui>"#,
    );
    let shared: bool = env
        .eval(
            r#"
            local a = CreateFrame("Frame", nil, UIParent, "SharedXmlWrapperTemplate")
            local b = CreateFrame("Frame", nil, UIParent, "SharedXmlWrapperTemplate")
            local first, second = a:GetScript("OnShow"), b:GetScript("OnShow")
            assert(first(a) == a and second(b) == b)
            return rawequal(first, second)
            "#,
        )
        .unwrap();
    // Classic profiles use the legacy wrapper, which creates a closure per frame.
    let uses_wrapper_cache = cfg!(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever"
    ));
    assert_eq!(shared, uses_wrapper_cache, "inline XML handler identity");
}

#[test]
fn xml_wrapper_cache_does_not_share_identical_handlers_across_addons() {
    let env = WowLuaEnv::new().unwrap();
    let root = tempfile::tempdir().unwrap();
    let xml = |name: &str| {
        format!(
            "<Ui>\n  <Frame name=\"{name}\" parent=\"UIParent\">\n    <Scripts>\n      <OnShow>ReviewSharedCount = (ReviewSharedCount or 0) + 1</OnShow>\n    </Scripts>\n  </Frame>\n</Ui>\n"
        )
    };
    let toc_a = write_test_addon(root.path(), "ReviewShareA", &xml("ReviewShareA"));
    let toc_b = write_test_addon(root.path(), "ReviewShareB", &xml("ReviewShareB"));
    load_addon(&env.loader_env(), &toc_a).unwrap();
    load_addon(&env.loader_env(), &toc_b).unwrap();
    env.exec(
        r#"
        local a = ReviewShareA:GetScript("OnShow")
        local b = ReviewShareB:GetScript("OnShow")
        assert(type(a) == "function" and type(b) == "function")
        assert(a ~= b, "handlers from different addon XML files shared one closure")
        "#,
    )
    .unwrap();
}

#[test]
fn merged_scripts_blocks_override_handlers_and_compile_earlier_bodies() {
    let env = WowLuaEnv::new().unwrap();
    capture_errors(&env);
    load_test_xml(
        &env,
        "MergedScriptsReview",
        r#"<Ui>
          <Frame name="MergedScriptsReviewFrame" parent="UIParent">
            <Scripts><OnLoad>MERGED_FIRST = true</OnLoad></Scripts>
            <Scripts><OnLoad>MERGED_SECOND = true</OnLoad></Scripts>
          </Frame>
        </Ui>"#,
    );
    env.exec(
        r#"
        assert(MERGED_FIRST == nil and MERGED_SECOND == true)
        "#,
    )
    .unwrap();
}

#[test]
fn inherited_lifecycle_handlers_of_a_later_scripts_block_run_once() {
    let env = WowLuaEnv::new().unwrap();
    capture_errors(&env);
    load_test_xml(
        &env,
        "InheritedScriptsBlocks",
        r#"<Ui>
          <Frame name="LaterScriptsBlockTemplate" virtual="true">
            <Scripts><OnHide>self.hides = 1</OnHide></Scripts>
            <Scripts>
              <OnLoad>self.loads = (self.loads or 0) + 1</OnLoad>
              <OnShow>self.shows = (self.shows or 0) + 1</OnShow>
            </Scripts>
          </Frame>
          <Frame name="LaterScriptsBlockFrame" parent="UIParent"
              inherits="LaterScriptsBlockTemplate"/>
        </Ui>"#,
    );
    let runs: (Option<i32>, Option<i32>) = env
        .eval("return LaterScriptsBlockFrame.loads, LaterScriptsBlockFrame.shows")
        .unwrap();
    assert_eq!(runs, (Some(1), Some(1)));
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn merged_scripts_compile_earlier_broken_bodies_for_errors() {
    let env = WowLuaEnv::new().unwrap();
    capture_errors(&env);
    load_test_xml(
        &env,
        "MergedBrokenReview",
        r#"<Ui>
          <Frame name="MergedBrokenReviewFrame" parent="UIParent">
            <Scripts><OnLoad>return 'syntax' +</OnLoad></Scripts>
            <Scripts><OnLoad>MERGED_AFTER_BROKEN = true</OnLoad></Scripts>
          </Frame>
        </Ui>"#,
    );
    env.exec(
        r#"
        assert(MERGED_AFTER_BROKEN == true)
        assert(#RawLoadErrors == 1, #RawLoadErrors)
        assert(tostring(RawLoadErrors[1]):find("unexpected symbol", 1, true), tostring(RawLoadErrors[1]))
        "#,
    )
    .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const FAILED_HANDLER_LUA: &str = r#"
        local syntax, nil_calls = 0, 0
        for _, message in ipairs(RawLoadErrors) do
            local text = tostring(message)
            if text == "attempt to call a nil value" then nil_calls = nil_calls + 1
            elseif text:find("unexpected symbol", 1, true) then syntax = syntax + 1 end
        end
        assert(syntax == 4 and nil_calls == 2, syntax .. "," .. nil_calls)
        RawLoadErrors = {}
        FailedHandlerMarkerFrame:RegisterEvent("PLAYER_LOGIN")
        FailedHandlerMarkerFrame:Hide()
        FailedHandlerMarkerFrame:Show()
        "#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const FAILED_HANDLER_XML: &str = r#"<Ui>
          <Frame name="FailedHandlerMarkerFrame" parent="UIParent">
            <Scripts>
              <OnLoad>return 'syntax' +</OnLoad>
              <OnShow>return 'syntax' +</OnShow>
              <OnEvent>return 'syntax' +</OnEvent>
              <OnUpdate>return 'syntax' +</OnUpdate>
            </Scripts>
          </Frame>
        </Ui>"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn failed_xml_handler_markers_report_nil_calls_on_dispatch() {
    let env = WowLuaEnv::new().unwrap();
    capture_errors(&env);
    load_test_xml(&env, "FailedHandlerMarkerReview", FAILED_HANDLER_XML);
    env.exec(FAILED_HANDLER_LUA).unwrap();
    env.fire_event("PLAYER_LOGIN").unwrap();
    // The events of an add-on that loads on demand.
    env.loader_env()
        .fire_event_with_args("PLAYER_LOGIN", &[])
        .unwrap();
    env.fire_on_update(0.016).unwrap();
    env.exec(
        r#"
        local nil_calls = 0
        for _, message in ipairs(RawLoadErrors) do
            if tostring(message) == "attempt to call a nil value" then nil_calls = nil_calls + 1 end
        end
        assert(nil_calls == 4, tostring(nil_calls))
        "#,
    )
    .unwrap();
}

const FORWARD_ANCHOR_XML: &str = r#"<Ui>
          <Frame name="AnchorForwardParent" parent="UIParent">
            <Size x="200" y="100"/>
            <Layers><Layer level="ARTWORK">
              <Texture parentKey="Glow">
                <Anchors><Anchor point="TOPLEFT" relativeKey="$parent.Later" relativePoint="BOTTOMRIGHT"/></Anchors>
              </Texture>
            </Layer></Layers>
            <Frames>
              <Frame name="AnchorForwardLater" parentKey="Later">
                <Size x="20" y="10"/>
                <Anchors><Anchor point="TOPLEFT" relativeKey="$parent" relativePoint="TOPLEFT"/></Anchors>
              </Frame>
            </Frames>
          </Frame>
        </Ui>"#;

// Clean-room 176: the target is found once, when the texture is made. The child
// frame does not exist then, and a missing last key gives its parent for good.
#[test]
fn xml_forward_relative_key_anchors_to_the_parent() {
    let env = WowLuaEnv::new().unwrap();
    load_test_xml(&env, "AnchorForwardReview", FORWARD_ANCHOR_XML);
    env.exec(
        r#"
        local point, relativeTo, relativePoint = AnchorForwardParent.Glow:GetPoint(1)
        assert(point == "TOPLEFT" and relativeTo == AnchorForwardParent,
            tostring(point) .. "," .. tostring(relativeTo))
        assert(relativePoint == "BOTTOMRIGHT", tostring(relativePoint))
        "#,
    )
    .unwrap();
}

const NAMED_ANCESTOR_XML: &str = r#"<Ui>
      <Frame name="NamedAncestorProbeRoot">
        <Frames><Frame><Frames>
          <Frame name="NamedAncestorProbeLeaf">
            <Anchors><Anchor point="TOPLEFT" relativeTo="$parent"/></Anchors>
          </Frame>
        </Frames></Frame></Frames>
      </Frame>
    </Ui>"#;

#[test]
fn xml_relative_parent_anchor_skips_private_unnamed_parent() {
    let env = WowLuaEnv::new().unwrap();
    load_test_xml(&env, "NamedAncestorProbe", NAMED_ANCESTOR_XML);
    let skips: bool = env
        .eval(
            r#"
        local leaf = NamedAncestorProbeLeaf
        local _, relative = leaf:GetPoint(1)
        assert(relative, 'anchor was not bound')
        return relative == NamedAncestorProbeRoot
    "#,
        )
        .unwrap();
    assert_eq!(
        skips,
        cfg!(any(
            feature = "retail-12-1-5",
            feature = "client-wowforever"
        ))
    );
}

#[test]
fn xml_relative_hit_rect_insets_preserve_nonzero_ratios() {
    let env = WowLuaEnv::new().unwrap();
    load_test_xml(
        &env,
        "RelativeInsetsProbe",
        r#"<Ui>
      <Frame name="RelativeInsetsProbeFrame">
        <HitRectInsets><RelInset left="1" right="2" top="3" bottom="4"/></HitRectInsets>
      </Frame>
    </Ui>"#,
    );
    env.exec(
        r#"
        local l, r, t, b = RelativeInsetsProbeFrame:GetHitRectInsets()
        assert(l > 0 and r/l == 2 and t/l == 3 and b/l == 4, tostring(l))
    "#,
    )
    .unwrap();
}

#[test]
fn anonymous_top_level_xml_frame_uses_profile_lifecycle() {
    let env = WowLuaEnv::new().unwrap();
    load_test_xml(
        &env,
        "AnonymousTopLevelReview",
        r#"<Ui>
          <Frame>
            <Scripts><OnLoad>AnonymousTopLevelLoaded = true</OnLoad></Scripts>
          </Frame>
        </Ui>"#,
    );
    let loaded: bool = env.eval("return AnonymousTopLevelLoaded == true").unwrap();
    let instantiates = cfg!(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever"
    ));
    assert_eq!(loaded, instantiates);
}

#[test]
fn debugstack_default_count_uses_native_twelve_frame_top() {
    let env = WowLuaEnv::new().unwrap();
    let stack: String = env
        .eval(
            r#"
            local function recurse(depth)
                if depth == 0 then return debugstack() end
                local stack = recurse(depth - 1)
                return stack
            end
            return recurse(40)
            "#,
        )
        .unwrap();
    let (top, bottom) = stack
        .split_once("\n...")
        .unwrap_or_else(|| panic!("expected elision in debugstack():\n{stack}"));
    assert_eq!(top.lines().count(), 12, "top frames:\n{top}");
    assert_eq!(bottom.lines().count(), 10, "bottom frames:\n{bottom}");
}

#[test]
fn debugstack_writes_one_colon_after_a_c_function() {
    let env = WowLuaEnv::new().unwrap();
    let stack: String = env
        .eval("local _, stack = pcall(function() local s = debugstack(2, 1, 0) return s end) return stack")
        .unwrap();
    assert_eq!(
        stack.lines().next(),
        Some("[C]: in function 'pcall'"),
        "{stack}"
    );
}

#[test]
fn debugstack_reads_a_coroutine_and_does_not_need_the_debug_table() {
    let env = WowLuaEnv::new().unwrap();
    let (suspended, own, missing): (String, String, String) = env
        .eval(
            r#"
            debug = nil
            local function inner() coroutine.yield() end
            local thread = coroutine.create(function() inner() end)
            coroutine.resume(thread)
            local own = debugstack(1, 1, 0)
            return debugstack(thread), own, debugstack(500)
            "#,
        )
        .unwrap();
    // `eval` puts the code in the function `__wow_eval`, one line lower.
    let frames: Vec<&str> = suspended.lines().collect();
    assert_eq!(frames.len(), 3, "{suspended}");
    assert_eq!(frames[0], "[C]: in function 'yield'");
    assert!(
        frames[1].ends_with(":4: in function 'inner'"),
        "{suspended}"
    );
    assert!(own.contains(":7: in function '__wow_eval'"), "{own}");
    assert_eq!(missing, "");
}
