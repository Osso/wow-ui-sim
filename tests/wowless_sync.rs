#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
use crate::common;
use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn write_addon(directory: &tempfile::TempDir, toc_body: &str, xml_name: &str, xml_body: &str) {
    std::fs::write(directory.path().join("SyncFixture.toc"), toc_body).unwrap();
    std::fs::write(directory.path().join(xml_name), xml_body).unwrap();
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn forbidden_scoped_frame_publishes_forbidden_view_with_distinct_methods() {
    let env = WowLuaEnv::new().unwrap();
    let directory = tempfile::tempdir().unwrap();
    write_addon(
        &directory,
        "## Title: SyncFixture\nframe.xml\n",
        "frame.xml",
        r#"<Ui xmlns="http://www.blizzard.com/wow/ui/">
            <ScopedModifier forbidden="true">
                <Checkout name="SyncForbiddenCheckout">
                    <Frames><Frame parentKey="Child"/></Frames>
                </Checkout>
            </ScopedModifier>
        </Ui>"#,
    );
    let loaded = wow_ui_sim::loader::load_addon(
        &env.loader_env(),
        &directory.path().join("SyncFixture.toc"),
    )
    .unwrap();
    assert!(loaded.warnings.is_empty(), "{:?}", loaded.warnings);
    env.exec(r#"
        local forbidden = _G.SyncForbiddenCheckout
        local normal = CreateFrame('Checkout')
        assert(forbidden ~= nil, 'forbidden global missing')
        assert(forbidden:IsForbidden(), 'global must be forbidden view')
        assert(getmetatable(forbidden) == 'Forbidden', 'forbidden metatable: ' .. tostring(getmetatable(forbidden)))
        assert(type(forbidden[0]) == 'userdata', 'forbidden[0] type: ' .. type(forbidden[0]))
        assert(forbidden[0] ~= normal[0], 'forbidden token must differ from normal token')
        assert(forbidden.Child ~= nil, 'forbidden view must expose child fields')
        for k, v in pairs(getmetatable(normal).__index) do
            assert(forbidden[k] ~= nil, 'forbidden method missing: ' .. tostring(k))
            assert(forbidden[k] ~= v, 'forbidden method must differ: ' .. tostring(k))
        end
    "#).unwrap();
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn world_frame_is_normal_frame_with_world_strata() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"
        assert(_G.WorldFrame:GetObjectType() == 'Frame', _G.WorldFrame:GetObjectType())
        local normal = CreateFrame('Frame')
        assert(getmetatable(_G.WorldFrame) == getmetatable(normal), 'WorldFrame metatable must match Frame')
        assert(_G.WorldFrame:GetFrameStrata() == 'WORLD', _G.WorldFrame:GetFrameStrata())
    "#).unwrap();
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn button_state_tokens_and_texture_visibility_follow_state() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"
        local b = CreateFrame('Button')
        assert(b:IsEnabled() == true and b:GetButtonState() == 'NORMAL')
        b:Disable()
        assert(b:IsEnabled() == false and b:GetButtonState() == 'DISABLED')
        b:Enable()
        assert(b:IsEnabled() == true and b:GetButtonState() == 'NORMAL')
        b:SetButtonState('PUSHED')
        assert(b:IsEnabled() == true and b:GetButtonState() == 'PUSHED')
        b:SetButtonState('DISABLED')
        assert(b:IsEnabled() == false and b:GetButtonState() == 'DISABLED')
        b:Enable()
        assert(b:GetButtonState() == 'NORMAL', 'enable from disabled must return to normal')
        b:SetButtonState('PUSHED')
        b:Disable()
        b:Enable()
        assert(b:GetButtonState() == 'NORMAL', 'disable must clear pushed state')
        assert(not pcall(function() b:SetButtonState('nonsense') end), 'invalid state must error')

        local t = CreateFrame('Button')
        local dt, nt, pt, ht = t:CreateTexture(), t:CreateTexture(), t:CreateTexture(), t:CreateTexture()
        t:SetDisabledTexture(dt)
        t:SetNormalTexture(nt)
        t:SetPushedTexture(pt)
        t:SetHighlightTexture(ht)
        assert(ht:IsShown() == true, 'highlight texture is shown after SetHighlightTexture')
        assert(ht:GetDrawLayer() == 'HIGHLIGHT', ht:GetDrawLayer())
        t:Disable()
        assert(dt:IsShown() == true and nt:IsShown() == false and pt:IsShown() == false and ht:IsShown() == true)
        t:SetButtonState('PUSHED')
        assert(dt:IsShown() == false and nt:IsShown() == false and pt:IsShown() == true and ht:IsShown() == true)
    "#).unwrap();
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn button_text_reset_after_reparenting_fontstring() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local f = CreateFrame('Button')
        local other = CreateFrame('Frame')
        f:SetText('Moo')
        assert(f:GetText() == 'Moo')
        local fs = f:GetFontString()
        assert(type(fs) == 'table' or type(fs) == 'table')
        fs:SetParent(other)
        assert(f:GetNumRegions() == 0, tostring(f:GetNumRegions()))
        assert(f:GetFontString() == nil, 'reparented fontstring must not remain button fontstring')
        assert(f:GetText() == nil, 'reparented fontstring must clear button text')
        local moved = CreateFrame('Frame')
        local g = CreateFrame('Button')
        g:SetText('Moo')
        g:GetFontString():SetParent(moved)
        assert(moved:GetNumRegions() == 1)
        assert(moved:GetFontString() == nil, 'reparented fontstring is not adopted as text')
        assert(moved:GetText() == nil)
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
fn statusbar_set_texture_returns_true_and_resets_texture_color() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"
        local sb = CreateFrame('StatusBar')
        assert(sb:GetStatusBarTexture() == nil)
        assert(sb:GetStatusBarColor() == 1 and select(2, sb:GetStatusBarColor()) == 1)
        assert(sb:SetStatusBarTexture('interface/icons/temp') == true, 'SetStatusBarTexture must return true')
        local tex = assert(sb:GetStatusBarTexture())
        local r, g, b, a = tex:GetVertexColor()
        assert(r == 1 and g == 1 and b == 1 and a == 1, 'new texture must be white')
        local sr, sg, sb_, sa = sb:GetStatusBarColor()
        assert(sr == 1 and sg == 1 and sb_ == 1 and sa == 1)
        sb:SetStatusBarColor(0.8, 0.6, 0.4, 0.2)
        local nr, ng, nb, na = tex:GetVertexColor()
        local close = function(a, b) return math.abs(a - b) < 0.001 end
        assert(close(nr, 0.8) and close(ng, 0.6) and close(nb, 0.4) and close(na, 0.2))
        assert(sb:SetStatusBarTexture('interface/icons/temp') == true)
        local pr, pg, pb, pa = sb:GetStatusBarTexture():GetVertexColor()
        assert(close(pr, 0.8) and close(pg, 0.6) and close(pb, 0.4) and close(pa, 0.2), 'retaining texture keeps color')
        local other = CreateFrame('Frame')
        sb:GetStatusBarTexture():SetParent(other)
        assert(sb:GetStatusBarTexture() == nil)
        assert(sb:SetStatusBarTexture('interface/icons/temp') == true)
        local rr, rg, rb, ra = sb:GetStatusBarTexture():GetVertexColor()
        assert(rr == 1 and rg == 1 and rb == 1 and ra == 1, 'reset from empty must be white')
    "#).unwrap();
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn unregister_unknown_event_errors_and_known_unregistered_returns_false() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"
        local f = CreateFrame('Frame')
        assert(not pcall(function() f:UnregisterEvent('WOWLESS_NOPE') end), 'unknown unregister must error')
        assert(f:UnregisterEvent('PLAYER_LOGIN') == false, 'known unregistered event returns false')
        f:RegisterEvent('PLAYER_LOGIN')
        assert(f:UnregisterEvent('PLAYER_LOGIN') == true)
    "#).unwrap();
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn scrolling_message_frame_secure_mixin_and_wrapped_callback() {
    let env = common::env_with_shared_xml();
    env.exec(r#"
        local m = _G.ScrollingMessageFrameSecureMixin or _G.ScrollingMessageFrameMixin
        assert(type(m) == 'table')
        assert(next(m) == nil, 'secure mixin table must be empty')
        local mt = getmetatable(m)
        assert(type(mt) == 'number' and mt == 0, 'secure mixin metatable type: ' .. type(mt))
        assert(m.wowless == nil)
        m.wowless = 'moo'
        assert(next(m) == 'wowless')
        assert(CreateFrame('ScrollingMessageFrame').wowless == nil)
        m.wowless = nil
        assert(next(m) == nil)

        local called = false
        local cb = function() called = true end
        m.SetOnTextCopiedCallback = cb
        assert(m.SetOnTextCopiedCallback == cb)
        CreateFrame('ScrollingMessageFrame'):SetOnTextCopiedCallback(function() end)
        assert(called == false, 'overwritten mixin entry must not affect frame method')
        m.SetOnTextCopiedCallback = nil
        assert(next(m) == nil)

        local mfn = m.SetOnTextCopiedCallback
        assert(type(mfn) == 'function')
        assert(pcall(coroutine.create, mfn))
        local direct = CreateFrame('ScrollingMessageFrame')
        local arg = function() end
        mfn(direct, arg)
        assert(direct.onTextCopiedCallback == arg, 'direct mixin call sets field unwrapped')

        local f = CreateFrame('ScrollingMessageFrame')
        local fn = f.SetOnTextCopiedCallback
        assert(type(fn) == 'function')
        assert(not pcall(coroutine.create, fn), 'native frame method must not be Lua closure')
        local invoked = false
        local callbackArg = function() invoked = true end
        fn(f, callbackArg)
        local wrapped = f.onTextCopiedCallback
        assert(type(wrapped) == 'function')
        assert(not pcall(coroutine.create, wrapped), 'stored callback wrapper must not be Lua closure')
        assert(wrapped ~= callbackArg, 'stored callback must be wrapped')
        invoked = false
        wrapped()
        assert(invoked == true, 'wrapped callback invokes original argument')
    "#).unwrap();
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn scoped_given_env_fallback_does_not_leave_addon_table_metatable() {
    let env = WowLuaEnv::new().unwrap();
    let directory = tempfile::tempdir().unwrap();
    write_addon(
        &directory,
        "## Title: SyncFixture\nframe.xml\n",
        "frame.xml",
        r#"<Ui>
            <ScopedModifier scriptsUseGivenEnv="true">
                <Script>
                    local _, addonTable = ...
                    _G.ScopedFallbackWorks = type(CreateFrame) == 'function'
                    _G.ScopedUsesAddonEnv = getfenv(1) == addonTable
                </Script>
            </ScopedModifier>
            <Script>
                local _, addonTable = ...
                _G.AddonTableMetaIsNil = getmetatable(addonTable) == nil
            </Script>
        </Ui>"#,
    );
    let loaded = wow_ui_sim::loader::load_addon(
        &env.loader_env(),
        &directory.path().join("SyncFixture.toc"),
    )
    .unwrap();
    assert!(loaded.warnings.is_empty(), "{:?}", loaded.warnings);
    let result: (bool, bool, bool) = env
        .eval(
            "return ScopedFallbackWorks == true, ScopedUsesAddonEnv == true, AddonTableMetaIsNil == true",
        )
        .unwrap();
    assert_eq!(
        result,
        (true, true, true),
        "scoped fallback must resolve globals without retaining a metatable on the addon table"
    );
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn plain_xml_mixin_overrides_named_base_method() {
    let env = WowLuaEnv::new().unwrap();
    let directory = tempfile::tempdir().unwrap();
    std::fs::write(
        directory.path().join("SyncFixture.toc"),
        "## Title: SyncFixture\ninit.lua\nframe.xml\n",
    )
    .unwrap();
    std::fs::write(
        directory.path().join("init.lua"),
        "_G.PlainOverrideSentinel = {}\nPlainOverrideMixin = {}\nfunction PlainOverrideMixin:GetFontString() return _G.PlainOverrideSentinel end\n",
    )
    .unwrap();
    std::fs::write(
        directory.path().join("frame.xml"),
        r#"<Ui xmlns="http://www.blizzard.com/wow/ui/">
            <Frame name="PlainOverrideFrame" mixin="PlainOverrideMixin"/>
        </Ui>"#,
    )
    .unwrap();
    let loaded = wow_ui_sim::loader::load_addon(
        &env.loader_env(),
        &directory.path().join("SyncFixture.toc"),
    )
    .unwrap();
    assert!(loaded.warnings.is_empty(), "{:?}", loaded.warnings);
    let overrides: bool = env
        .eval("return PlainOverrideFrame:GetFontString() == PlainOverrideSentinel")
        .unwrap();
    assert!(
        overrides,
        "plain XML mixin method must override the base method table"
    );
}
