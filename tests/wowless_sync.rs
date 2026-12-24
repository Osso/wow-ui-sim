#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
use crate::common;
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
mod scripts {
    pub const FORBIDDEN_CHECKOUT_XML: &str = r#"<Ui xmlns="http://www.blizzard.com/wow/ui/">
        <ScopedModifier forbidden="true">
            <Checkout name="SyncForbiddenCheckout">
                <Frames><Frame name="SyncForbiddenCheckoutChild" parentKey="Child"/></Frames>
            </Checkout>
        </ScopedModifier>
    </Ui>"#;

    pub const SYNC_XML_TOC: &str = "## Title: SyncFixture\nframe.xml\n";

    pub const FORBIDDEN_VIEW_LUA: &str = r#"
        local forbidden = _G.SyncForbiddenCheckout
        local normal = CreateFrame('Checkout')
        assert(forbidden ~= nil, 'forbidden global missing')
        assert(forbidden:IsForbidden(), 'global must be forbidden view')
        assert(getmetatable(forbidden) == 'Forbidden', 'forbidden metatable: ' .. tostring(getmetatable(forbidden)))
        assert(type(forbidden[0]) == 'userdata', 'forbidden[0] type: ' .. type(forbidden[0]))
        assert(forbidden[0] ~= normal[0], 'forbidden token must differ from normal token')
        assert(forbidden.Child ~= nil, 'forbidden view must expose child fields')
        assert(forbidden:GetObjectType() == 'Checkout', 'forbidden method dispatch: ' .. tostring(forbidden:GetObjectType()))
        for k, v in pairs(getmetatable(normal).__index) do
            assert(forbidden[k] ~= nil, 'forbidden method missing: ' .. tostring(k))
            assert(forbidden[k] ~= v, 'forbidden method must differ: ' .. tostring(k))
        end
    "#;

    pub const FORBIDDEN_SECURECOPY_LUA: &str = r#"
        local forbidden = _G.SyncForbiddenCheckout
        assert(forbidden ~= nil, 'forbidden global missing')
        assert(not pcall(securecopy, {forbidden}), 'securecopy must reject forbidden script object')
        local kept = securecopy({forbidden}, {permitScriptObjects = true})
        assert(rawequal(kept[1], forbidden), 'securecopy permit must preserve forbidden identity')
    "#;

    pub const FORBIDDEN_IDENTITY_LUA: &str = r#"
        local forbidden = _G.SyncForbiddenCheckout
        local public = forbidden:GetObjectTable()
        assert(not rawequal(forbidden, public), 'two views of the same frame must be distinct')
        assert(rawequal(public:GetObjectTable(), public), 'public view must be stable')
        local project = __secureenv.GetForbiddenObjectTable or GetForbiddenObjectTable
        assert(rawequal(project(public), forbidden), 'named publication must use the cached forbidden view')
        assert(rawequal(project(forbidden), forbidden), 'projecting the forbidden view must be idempotent')
        local unrelated = CreateFrame('Checkout')
        local first = function() return 'from public' end
        local second = function() return 'from forbidden' end
        public:SetScript('OnShow', first)
        assert(rawequal(forbidden:GetScript('OnShow'), first), 'forbidden getter must read public binding')
        forbidden:SetScript('OnShow', second)
        assert(rawequal(public:GetScript('OnShow'), second), 'forbidden setter must replace public binding')
        assert(unrelated:GetScript('OnShow') == nil, 'setter must not alter other frames')
        forbidden:SetScript('OnShow', nil)
        assert(public:GetScript('OnShow') == nil, 'forbidden setter must clear public binding')
    "#;

    pub const FORBIDDEN_RECEIVER_PARENT_LUA: &str = r#"
        local project = __secureenv.GetForbiddenObjectTable or GetForbiddenObjectTable
        local parent = CreateFrame('Frame', nil, UIParent)
        parent:SetForbidden(true)
        local privateParent = project(parent)
        local child = CreateFrame('Frame', 'ReviewNamedChild', privateParent)
        assert(rawequal(child, project(child)))
        assert(rawequal(child:GetParent(), privateParent))
        local getParent = child.GetParent
        assert(rawequal(getParent(child), privateParent), 'bound method must dispatch on supplied receiver')
        assert(rawequal(child:GetParent():GetParent(), project(UIParent)),
            'forbidden ancestor traversal must preserve receiver view')
        local publicParent = CreateFrame('Frame', nil, UIParent)
        local publicChild = CreateFrame('Frame', 'ReviewPublicNamedChild', publicParent)
        assert(rawequal(publicChild:GetParent(), publicParent), 'public parent control must retain public parent')
        assert(not rawequal(publicChild, project(publicChild)),
            'public child must remain distinct from private projection')
    "#;

    pub const FORBIDDEN_RECEIVER_CALLBACK_LUA: &str = r#"
        local project = __secureenv.GetForbiddenObjectTable or GetForbiddenObjectTable
        local publicFrame = CreateFrame('Frame', nil, UIParent)
        local privateFrame = project(publicFrame)
        assert(not rawequal(publicFrame, privateFrame))
        local seenSelf, seenText
        publicFrame:SetUpdateCallback(function(self, text)
            seenSelf = self
            seenText = text
        end)
        privateFrame:NotifyUpdate('receiver-dispatch')
        assert(rawequal(seenSelf, privateFrame), 'callback must receive supplied private receiver')
        assert(seenText == 'receiver-dispatch', 'callback must preserve argument values')
        assert(not rawequal(seenSelf, publicFrame), 'callback must not receive public receiver')
    "#;

    pub const FORBIDDEN_RECEIVER_FIELD_WRITE_LUA: &str = r#"
        local project = __secureenv.GetForbiddenObjectTable or GetForbiddenObjectTable
        local publicScene = CreateFrame('ModelScene', nil, UIParent)
        local privateScene = project(publicScene)
        assert(not rawequal(publicScene, privateScene))
        local callback = function(scene) return scene end
        privateScene:SetResetCallback(callback)
        assert(rawequal(privateScene.resetCallback, callback), 'private setter must write supplied receiver')
        assert(publicScene.resetCallback == nil, 'private receiver write must not leak to public table')
        privateScene:SetResetCallback(nil)
        assert(privateScene.resetCallback == nil and publicScene.resetCallback == nil)
        local publicActor = publicScene:CreateActor('ReceiverFieldWriteActor')
        local privateActor = project(publicActor)
        assert(not rawequal(publicActor, privateActor))
        if type(publicActor.GetModelUnitGUID) == 'function' then
            A_Admin.SetTarget('ReceiverFieldWriteUnit', 63, 1, true)
            assert(publicActor:SetModelByUnit('target') == true)
            local guid = publicActor:GetModelUnitGUID()
            assert(guid ~= '', 'live actor GUID must be nonempty')
            assert(privateActor:GetModelUnitGUID() == guid,
                'private actor handle must resolve native identity')
        end
    "#;

    pub const FORBIDDEN_RECEIVER_FIELD_READ_LUA: &str = r#"
        local project = __secureenv.GetForbiddenObjectTable or GetForbiddenObjectTable
        local publicFrame = CreateFrame('Frame', nil, UIParent)
        local privateFrame = project(publicFrame)
        assert(not rawequal(publicFrame, privateFrame))
        local count, seen = 0, nil
        local timer = {}
        timer.OnUpdate = function(updated)
            count = count + 1
            seen = updated
        end
        privateFrame.activeTimers = { entry = timer }
        privateFrame:ForceUpdateTimers()
        assert(count == 1, 'private timer read must dispatch supplied receiver')
        assert(rawequal(seen, timer), 'timer callback must receive stored timer')
        assert(publicFrame.activeTimers == nil, 'private timer field must stay isolated')
        local group = privateFrame:GetOrCreateGroup('SyncReceiverGroup', 5)
        assert(type(group) == 'table' and group.groupText == 'SyncReceiverGroup' and group.order == 5)
        assert(rawequal(privateFrame.groups[1], group), 'group must be stored on supplied receiver')
        assert(publicFrame.groups == nil, 'private group storage must stay isolated')
    "#;

    pub const AURA_PROVIDER_PUBLIC_OVERRIDE_LUA: &str = r#"
        local sawPrivate, overrideCalls = false, 0
        local function initialize(button)
            assert(button.UpdateAuraDisplay == nil)
            local isShown = button.IsShown
            button.IsShown = function(self)
                overrideCalls = overrideCalls + 1
                if not rawequal(self, button) and type(self.UpdateAuraDisplay) == 'function' then
                    sawPrivate = true
                end
                return isShown(self)
            end
        end
        local container = CreateFrame("AuraContainer", nil, UIParent, "CustomAuraContainerTemplate")
        local forbidden = (__secureenv.GetForbiddenObjectTable or GetForbiddenObjectTable)(container)
        local provider = __secureenv.AuraContainerUtil.CreateCustomFrameProvider(
            forbidden, { batchSize = 1, initializeFrame = initialize })
        local child = provider:AcquireFrame()
        assert(type(child.UpdateAuraDisplay) == 'function')
        assert(overrideCalls > 0, 'public IsShown override must run during AcquireFrame')
        assert(not sawPrivate, 'public IsShown override must receive the public button')
    "#;

    pub const AURA_PROVIDER_COROUTINE_OVERRIDE_LUA: &str = r#"
        local wrap, yield = coroutine.wrap, coroutine.yield
        local seen = {}
        local function initialize(button)
            seen.public = button
            local isShown = button.IsShown
            button.IsShown = wrap(function(self)
                while true do
                    seen[self] = true
                    self = yield(isShown(self))
                end
            end)
        end
        local container = CreateFrame('AuraContainer', nil, UIParent, 'CustomAuraContainerTemplate')
        local forbidden = (__secureenv.GetForbiddenObjectTable or GetForbiddenObjectTable)(container)
        local provider = __secureenv.AuraContainerUtil.CreateCustomFrameProvider(
            forbidden, { batchSize = 1, initializeFrame = initialize })
        local child = provider:AcquireFrame()
        assert(not rawequal(child, seen.public))
        assert(seen[seen.public] and not seen[child])
    "#;

    pub const AURA_PROVIDER_RESTORED_NATIVE_GET_PARENT_LUA: &str = r#"
        local saved
        local function initialize(button)
            saved = button.GetParent
            button.GetParent = function(self) return saved(self) end
            button.GetParent = saved
            assert(rawequal(rawget(button, 'GetParent'), saved))
        end
        local container = CreateFrame('AuraContainer', nil, UIParent, 'CustomAuraContainerTemplate')
        local forbidden = (__secureenv.GetForbiddenObjectTable or GetForbiddenObjectTable)(container)
        local provider = __secureenv.AuraContainerUtil.CreateCustomFrameProvider(
            forbidden, { batchSize = 1, initializeFrame = initialize })
        local child = provider:AcquireFrame()
        assert(not rawequal(container, forbidden))
        assert(rawequal(saved(child), forbidden))
        assert(rawequal(child:GetParent(), forbidden))
    "#;

    pub const FORBIDDEN_METHOD_DISPATCH_MATRIX_LUA: &str = r#"
        local project = __secureenv.GetForbiddenObjectTable or GetForbiddenObjectTable
        local parent = CreateFrame('Frame', nil, UIParent)
        local public = CreateFrame('Frame', nil, parent)
        local private = project(public)
        local privateParent = project(parent)
        assert(not rawequal(public, private) and not rawequal(parent, privateParent))
        assert(rawequal(public:GetParent(), parent), 'native frame public receiver')
        assert(rawequal(private:GetParent(), privateParent), 'native frame private receiver')
        local savedGetParent = public.GetParent
        public.GetParent = function(self) return self end
        assert(rawequal(public:GetParent(), public), 'override frame public receiver')
        assert(rawequal(private:GetParent(), public), 'override frame private lookup gets public object')
        public.GetParent = savedGetParent
        assert(rawequal(rawget(public, 'GetParent'), savedGetParent))
        assert(rawequal(public:GetParent(), parent), 'restored native frame public receiver')
        assert(rawequal(private:GetParent(), privateParent), 'restored native frame private receiver')
        local publicNonFrame = CreateFrame('Frame')
        local privateNonFrame = project(publicNonFrame)
        local publicGroup = publicNonFrame:GetOrCreateGroup('matrix-public-native', 1)
        local privateGroup = privateNonFrame:GetOrCreateGroup('matrix-private-native', 2)
        local publicGroups = rawget(publicNonFrame, 'groups')
        local privateGroups = rawget(privateNonFrame, 'groups')
        assert(type(publicGroup) == 'table' and type(privateGroup) == 'table')
        assert(type(publicGroups) == 'table' and type(privateGroups) == 'table')
        assert(rawequal(publicGroups[1], publicGroup), 'native non-frame public receiver')
        assert(rawequal(privateGroups[1], privateGroup), 'native non-frame private receiver')
        assert(not rawequal(publicGroups[1], privateGroup))
        assert(not rawequal(privateGroups[1], publicGroup))
        local publicOverride = CreateFrame('Frame')
        local privateOverride = project(publicOverride)
        publicOverride.GetOrCreateGroup = function(self) return self end
        assert(rawequal(publicOverride:GetOrCreateGroup('x', 1), publicOverride),
            'override non-frame public receiver')
        assert(rawequal(privateOverride:GetOrCreateGroup('x', 1), publicOverride),
            'override non-frame private lookup gets public object')
        local publicRestored = CreateFrame('Frame')
        local privateRestored = project(publicRestored)
        local savedGroup = publicRestored.GetOrCreateGroup
        publicRestored.GetOrCreateGroup = function(self) return self end
        publicRestored.GetOrCreateGroup = savedGroup
        assert(rawequal(rawget(publicRestored, 'GetOrCreateGroup'), savedGroup))
        local restoredPublicGroup = publicRestored:GetOrCreateGroup('matrix-public-restored', 3)
        local restoredPrivateGroup = privateRestored:GetOrCreateGroup('matrix-private-restored', 4)
        local restoredPublicGroups = rawget(publicRestored, 'groups')
        local restoredPrivateGroups = rawget(privateRestored, 'groups')
        assert(type(restoredPublicGroups) == 'table' and type(restoredPrivateGroups) == 'table')
        assert(rawequal(restoredPublicGroups[1], restoredPublicGroup),
            'restored native non-frame public receiver')
        assert(restoredPublicGroups[2] == nil, 'private restored native write must not reach public')
        assert(rawequal(restoredPrivateGroups[1], restoredPrivateGroup),
            'restored native non-frame private receiver')
    "#;

    pub const WORLD_FRAME_LUA: &str = r#"
        local function assert_world_scroll()
            assert(type(WorldFrame.GetVerticalScroll) == 'function')
            assert(WorldFrame:GetVerticalScroll() == 0)
            assert(type(WorldFrame.GetScrollOffset) == 'function')
            assert(WorldFrame:GetScrollOffset() == 0)
        end
        assert(_G.WorldFrame:GetObjectType() == 'Frame', _G.WorldFrame:GetObjectType())
        local normal = CreateFrame('Frame')
        assert(getmetatable(_G.WorldFrame) == getmetatable(normal), 'WorldFrame metatable must match Frame')
        assert(_G.WorldFrame:GetFrameStrata() == 'WORLD', _G.WorldFrame:GetFrameStrata())
        assert(normal.GetVerticalScroll == nil and normal.GetScrollOffset == nil)
        local index = getmetatable(normal).__index
        assert(index.GetVerticalScroll == nil and index.GetScrollOffset == nil)
        assert_world_scroll()
        CreateFrame('Frame')
        assert_world_scroll()
    "#;

    pub const BUTTON_STATE_LUA: &str = r#"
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
        b:SetButtonState('PUSHED'); b:Disable(); b:Enable()
        assert(b:GetButtonState() == 'NORMAL', 'disable must clear pushed state')
        assert(not pcall(function() b:SetButtonState('nonsense') end), 'invalid state must error')
        local t = CreateFrame('Button')
        local dt, nt, pt, ht = t:CreateTexture(), t:CreateTexture(), t:CreateTexture(), t:CreateTexture()
        t:SetDisabledTexture(dt); t:SetNormalTexture(nt); t:SetPushedTexture(pt); t:SetHighlightTexture(ht)
        assert(ht:IsShown() == true, 'highlight texture is shown after SetHighlightTexture')
        assert(ht:GetDrawLayer() == 'HIGHLIGHT', ht:GetDrawLayer())
        t:Disable()
        assert(dt:IsShown() == true and nt:IsShown() == false and pt:IsShown() == false and ht:IsShown() == true)
        t:SetButtonState('PUSHED')
        assert(dt:IsShown() == false and nt:IsShown() == false and pt:IsShown() == true and ht:IsShown() == true)
    "#;

    pub const BUTTON_ENABLE_CALLBACK_LUA: &str = r#"
        local b = CreateFrame('Button')
        local log = {}
        b:SetScript('OnEnable', function() log[#log + 1] = 'enable' end)
        b:SetScript('OnDisable', function() log[#log + 1] = 'disable' end)
        b:Disable()
        b:SetButtonState('PUSHED')
        assert(b:IsEnabled() == true and b:GetButtonState() == 'PUSHED')
        b:SetEnabled(true)
        assert(table.concat(log, ',') == 'disable,enable', 'enabled transition must dispatch once')
    "#;

    pub const BUTTON_HIGHLIGHT_HIDE_LUA: &str = r#"
        local t = CreateFrame('Button')
        local ht = t:CreateTexture()
        t:SetHighlightTexture(ht)
        assert(ht:IsShown() == true, 'assignment must show highlight')
        ht:Hide()
        assert(ht:IsShown() == false, 'explicit Hide must persist before state change')
        t:Disable()
        assert(ht:IsShown() == false, 'Disable must preserve explicit highlight hide')
        t:SetButtonState('PUSHED')
        assert(ht:IsShown() == false, 'SetButtonState must preserve explicit highlight hide')
    "#;

    pub const BUTTON_TEXT_LUA: &str = r#"
        local f = CreateFrame('Button')
        local other = CreateFrame('Frame')
        f:SetText('Moo')
        assert(f:GetText() == 'Moo')
        local fs = f:GetFontString()
        assert(type(fs) == 'table')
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
    "#;

    pub const STATUSBAR_LUA: &str = r#"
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
        local close = function(x, y) return math.abs(x - y) < 0.001 end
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
    "#;

    pub const UNREGISTER_EVENT_LUA: &str = r#"
        local f = CreateFrame('Frame')
        assert(not pcall(function() f:UnregisterEvent('WOWLESS_NOPE') end), 'unknown unregister must error')
        assert(f:UnregisterEvent('PLAYER_LOGIN') == false, 'known unregistered event returns false')
        f:RegisterEvent('PLAYER_LOGIN')
        assert(f:UnregisterEvent('PLAYER_LOGIN') == true)
    "#;

    pub const SECURE_MIXIN_TABLE_LUA: &str = r#"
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
        assert(type(fn) == 'function' and not pcall(coroutine.create, fn), 'native frame method must not be Lua closure')
        local invoked = false
        local callbackArg = function() invoked = true end
        fn(f, callbackArg)
        local wrapped = f.onTextCopiedCallback
        assert(type(wrapped) == 'function' and not pcall(coroutine.create, wrapped), 'stored callback wrapper must not be Lua closure')
        assert(wrapped ~= callbackArg, 'stored callback must be wrapped')
        invoked = false
        wrapped()
        assert(invoked == true, 'wrapped callback invokes original argument')
    "#;

    pub const SECURE_MIXIN_IDENTITY_LUA: &str = r#"
        local a = CreateFrame('ScrollingMessageFrame')
        local b = CreateFrame('ScrollingMessageFrame')
        local fnA, fnB = a.SetOnTextCopiedCallback, b.SetOnTextCopiedCallback
        assert(type(fnA) == 'function' and not pcall(coroutine.create, fnA))
        assert(fnA == fnB, 'secure mixin methods must share one delegate identity across frames')
        assert(a.SetOnScrollChangedCallback ~= fnA, 'distinct mixin methods must use distinct delegates')
        local called = false
        local arg = function() called = true end
        fnA(a, arg)
        local wrapped = a.onTextCopiedCallback
        assert(type(wrapped) == 'function' and not pcall(coroutine.create, wrapped))
        assert(wrapped ~= arg, 'setter must wrap its function argument')
        wrapped()
        assert(called == true)
    "#;

    pub const DIRECT_CALLBACK_LUA: &str = r#"
        local f = CreateFrame('ScrollingMessageFrame')
        local observed = {}
        local function callback(frame, text, n)
            observed[1], observed[2], observed[3] = frame, text, n
            return n * 2, text .. '!', frame
        end
        f:SetOnTextCopiedCallback(callback)
        local wrapped = f.onTextCopiedCallback
        assert(type(wrapped) == 'function' and wrapped ~= callback, 'stored callback must be wrapped')
        assert(not pcall(coroutine.create, wrapped), 'stored callback must not be Lua closure')
        local first, second, third, fourth = f.onTextCopiedCallback(f, 'abc', 3)
        assert(first == 6 and second == 'abc!' and third == f and fourth == nil)
        assert(observed[1] == f and observed[2] == 'abc' and observed[3] == 3)
    "#;

    pub const SCOPED_BARE_XML: &str = r#"<Ui>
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
    </Ui>"#;

    pub const SCOPED_ADDON_OWNED_XML: &str = r#"<Ui>
        <Script>
            local _, addonTable = ...
            setmetatable(addonTable, {})
        </Script>
        <ScopedModifier scriptsUseGivenEnv="true">
            <Script>
                local _, addonTable = ...
                _G.ScopedFallbackWorks = type(CreateFrame) == 'function'
                getmetatable(addonTable).__index = { answer = 42 }
            </Script>
        </ScopedModifier>
        <Script>
            local _, addonTable = ...
            _G.AddonTableAnswer = addonTable.answer
            _G.AddonTableIndexType = type(getmetatable(addonTable).__index)
        </Script>
    </Ui>"#;

    pub const PLAIN_MIXIN_LUA: &str = "_G.PlainOverrideSentinel = {}\nPlainOverrideMixin = {}\nfunction PlainOverrideMixin:GetFontString() return _G.PlainOverrideSentinel end\n";
    pub const PLAIN_MIXIN_XML: &str = r#"<Ui xmlns="http://www.blizzard.com/wow/ui/">
        <Frame name="PlainOverrideFrame" mixin="PlainOverrideMixin"/>
    </Ui>"#;
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn load_sync_files(env: &WowLuaEnv, files: &[(&str, &str)]) {
    let directory = tempfile::tempdir().unwrap();
    for (name, body) in files {
        std::fs::write(directory.path().join(name), body).unwrap();
    }
    let loaded = wow_ui_sim::loader::load_addon(
        &env.loader_env(),
        &directory.path().join("SyncFixture.toc"),
    )
    .unwrap();
    assert!(loaded.warnings.is_empty(), "{:?}", loaded.warnings);
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn xml_layer_defaults_to_border() {
    let env = WowLuaEnv::new().unwrap();
    let xml = r#"<Ui><Frame name="SyncLayerDefault"><Layers>
        <Layer><Texture parentKey="Icon"/><FontString parentKey="Label"/></Layer>
        <Layer level="OVERLAY" textureSubLevel="3"><Texture parentKey="Overlay"/></Layer>
    </Layers></Frame></Ui>"#;
    load_sync_files(
        &env,
        &[
            ("SyncFixture.toc", scripts::SYNC_XML_TOC),
            ("frame.xml", xml),
        ],
    );
    env.exec(
        r#"
        local function expect(region, layer, sublevel)
            local actual, actualSublevel = region:GetDrawLayer()
            assert(actual == layer and actualSublevel == sublevel,
                ('expected %s/%s, got %s/%s'):format(layer, sublevel, actual, actualSublevel))
        end
        expect(SyncLayerDefault.Icon, 'BORDER', 0)
        expect(SyncLayerDefault.Label, 'BORDER', 0)
        expect(SyncLayerDefault.Overlay, 'OVERLAY', 3)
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
fn forbidden_scoped_frame_publishes_forbidden_view_with_distinct_methods() {
    forbidden_checkout()
        .exec(scripts::FORBIDDEN_VIEW_LUA)
        .unwrap();
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn forbidden_scoped_frame_preserves_securecopy_modes() {
    forbidden_checkout()
        .exec(scripts::FORBIDDEN_SECURECOPY_LUA)
        .unwrap();
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn forbidden_scoped_frame_caches_distinct_views_with_shared_script_bindings() {
    forbidden_checkout()
        .exec(scripts::FORBIDDEN_IDENTITY_LUA)
        .unwrap();
}

#[cfg(all(
    feature = "forbidden-aspects",
    any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    )
))]
mod forbidden_view_regressions {
    use super::{WowLuaEnv, forbidden_checkout};

    #[test]
    fn named_view_reads_reassigned_function_field() {
        forbidden_checkout()
            .exec(
                r#"
                local view = SyncForbiddenCheckout
                view.Fn = function() return 1 end
                assert(view.Fn() == 1, 'initial function field must work')
                local replacement = function() return 2 end
                view.Fn = replacement
                assert(view.Fn() == 2, 'named view returned the stale function')
                assert(rawequal(view.Fn, replacement), 'lookup must return the exact function')
            "#,
            )
            .unwrap();
    }

    #[test]
    fn named_view_hooksecurefunc_runs_the_hook() {
        forbidden_checkout()
            .exec(r#"
                local view = SyncForbiddenCheckout
                view.Fn = function(self, value) return value end
                local seenSelf, seenValue
                hooksecurefunc(view, 'Fn', function(self, value)
                    seenSelf, seenValue = self, value
                end)
                assert(view:Fn(23) == 23, 'hook must preserve the original result')
                assert(rawequal(seenSelf, view) and seenValue == 23, 'hook did not receive the call')
            "#)
            .unwrap();
    }

    #[test]
    fn named_view_preserves_plain_callback_arguments() {
        forbidden_checkout()
            .exec(
                r#"
                local view = SyncForbiddenCheckout
                view.cb = function(a, b) return a, b end
                local a, b = view.cb(1, 2)
                assert(a == 1 and b == 2, 'named view changed the callback arguments')
            "#,
            )
            .unwrap();
    }

    #[test]
    fn projected_view_reads_public_parent_key() {
        WowLuaEnv::new()
            .unwrap()
            .exec(
                r#"
                local parent = CreateFrame('Frame')
                local child = CreateFrame('Frame', nil, parent)
                parent.Child = child
                assert(child:GetParentKey() == 'Child', 'public child must have a key')
                local project = __secureenv.GetForbiddenObjectTable or GetForbiddenObjectTable
                local view = project(child)
                assert(not rawequal(view, child), 'projection must be a distinct table')
                assert(view:GetParentKey() == 'Child', 'projected child lost its parent key')
            "#,
            )
            .unwrap();
    }

    #[test]
    fn named_view_reads_public_parent_key() {
        forbidden_checkout()
            .exec(
                r#"
                local view = SyncForbiddenCheckoutChild
                local child = view:GetObjectTable()
                assert(not rawequal(view, child), 'named view must be a distinct table')
                assert(child:GetParentKey() == 'Child', 'public child must have its XML key')
                assert(view:GetParentKey() == 'Child', 'named child lost its XML parent key')
            "#,
            )
            .unwrap();
    }

    #[test]
    fn named_view_reports_taint_for_forwarded_field_write() {
        let env = forbidden_checkout();
        env.exec(r#"
                local view = SyncForbiddenCheckout
                assert(issecurevariable(view, 'flag'), 'unwritten field must be secure')
                local function write() view.flag = 1 end
                debug.setobjecttaint(write, 'ViewWriter')
                write()
                local secure, source = issecurevariable(view, 'flag')
                assert(not secure and source == 'ViewWriter', 'named view lost the field taint')
                assert(view.flag == 1 and view:GetObjectTable().flag == 1, 'field write must forward')
            "#)
            .unwrap();
        // The read of the tagged frame field taints its chunk, so the secure
        // writes need a new one.
        env.exec(r#"
                local view = SyncForbiddenCheckout
                view.plain = 2
                assert(issecurevariable(view, 'plain'), 'secure write took the taint of the view creator')
                local frame = view:GetObjectTable()
                local secure, source = issecurevariable(frame, 'flag')
                assert(not secure and source == 'ViewWriter', 'GetObjectTable lost the field taint')
                view.flag = 2
                assert(issecurevariable(frame, 'flag') and issecurevariable(view, 'flag'),
                    'secure write through the view kept the tag')
            "#)
            .unwrap();
    }

    #[test]
    fn hook_on_a_named_view_keeps_the_frame_tag() {
        forbidden_checkout()
            .exec(
                r#"
                local view = SyncForbiddenCheckout
                local function install() view.Hooked = function() end end
                debug.setobjecttaint(install, 'ViewWriter')
                install()
                hooksecurefunc(view, 'Hooked', function() end)
                local secure, source = issecurevariable(view:GetObjectTable(), 'Hooked')
                assert(not secure and source == 'ViewWriter', 'hook lost the frame tag')
            "#,
            )
            .unwrap();
    }
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn forbidden_checkout() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    load_sync_files(
        &env,
        &[
            ("SyncFixture.toc", scripts::SYNC_XML_TOC),
            ("frame.xml", scripts::FORBIDDEN_CHECKOUT_XML),
        ],
    );
    env
}

#[cfg(all(
    feature = "forbidden-aspects",
    any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    )
))]
#[test]
fn forbidden_provider_public_is_shown_override_keeps_public_receiver() {
    common::with_timeout(90, || {
        common::blizzard_addon_harness::with_blizzard_addon_closure(
            &["Blizzard_AuraContainer"],
            &[],
            |env, _| {
                env.exec(scripts::AURA_PROVIDER_PUBLIC_OVERRIDE_LUA)
                    .expect("public IsShown override must keep public receiver");
            },
        );
    });
}

#[cfg(all(
    feature = "forbidden-aspects",
    any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    )
))]
#[test]
fn forbidden_provider_coroutine_override_keeps_public_receiver() {
    common::with_timeout(90, || {
        common::blizzard_addon_harness::with_blizzard_addon_closure(
            &["Blizzard_AuraContainer"],
            &[],
            |env, _| {
                env.exec(scripts::AURA_PROVIDER_COROUTINE_OVERRIDE_LUA)
                    .expect("coroutine public override must keep public receiver");
            },
        );
    });
}

#[cfg(all(
    feature = "forbidden-aspects",
    any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    )
))]
#[test]
fn forbidden_provider_restored_native_get_parent_keeps_private_receiver() {
    common::with_timeout(90, || {
        common::blizzard_addon_harness::with_blizzard_addon_closure(
            &["Blizzard_AuraContainer"],
            &[],
            |env, _| {
                env.exec(scripts::AURA_PROVIDER_RESTORED_NATIVE_GET_PARENT_LUA)
                    .expect("restored native GetParent must keep private receiver");
            },
        );
    });
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn forbidden_method_dispatch_matrix_follows_receiver_and_method_kind() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(scripts::FORBIDDEN_METHOD_DISPATCH_MATRIX_LUA)
        .unwrap();
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn forbidden_receiver_parent_view_follows_supplied_handle() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(scripts::FORBIDDEN_RECEIVER_PARENT_LUA).unwrap();
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn forbidden_receiver_callback_receives_supplied_handle() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(scripts::FORBIDDEN_RECEIVER_CALLBACK_LUA).unwrap();
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn forbidden_receiver_field_write_stays_on_supplied_handle() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(scripts::FORBIDDEN_RECEIVER_FIELD_WRITE_LUA)
        .unwrap();
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn forbidden_receiver_field_read_dispatches_supplied_handle() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(scripts::FORBIDDEN_RECEIVER_FIELD_READ_LUA)
        .unwrap();
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn world_frame_is_normal_frame_with_world_strata() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(scripts::WORLD_FRAME_LUA).unwrap();
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn button_state_tokens_and_texture_visibility_follow_state() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(scripts::BUTTON_STATE_LUA).unwrap();
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn button_state_enable_callbacks_follow_state_transitions() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(scripts::BUTTON_ENABLE_CALLBACK_LUA).unwrap();
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn button_state_preserves_explicit_highlight_hiding() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(scripts::BUTTON_HIGHLIGHT_HIDE_LUA).unwrap();
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn button_text_reset_after_reparenting_fontstring() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(scripts::BUTTON_TEXT_LUA).unwrap();
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn statusbar_set_texture_returns_true_and_resets_texture_color() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(scripts::STATUSBAR_LUA).unwrap();
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn unregister_unknown_event_errors_and_known_unregistered_returns_false() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(scripts::UNREGISTER_EVENT_LUA).unwrap();
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn scrolling_message_frame_secure_mixin_and_wrapped_callback() {
    let env = common::env_with_shared_xml();
    env.exec(scripts::SECURE_MIXIN_TABLE_LUA).unwrap();
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn scrolling_message_frame_secure_mixin_shares_method_identity() {
    let env = common::env_with_shared_xml();
    env.exec(scripts::SECURE_MIXIN_IDENTITY_LUA).unwrap();
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn direct_message_frame_callback_forwards_arguments_and_results() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(scripts::DIRECT_CALLBACK_LUA).unwrap();
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn scoped_given_env_fallback_does_not_leave_addon_table_metatable() {
    let env = WowLuaEnv::new().unwrap();
    load_sync_files(
        &env,
        &[
            ("SyncFixture.toc", scripts::SYNC_XML_TOC),
            ("frame.xml", scripts::SCOPED_BARE_XML),
        ],
    );
    let result: (bool, bool, bool) = env
        .eval(
            "return ScopedFallbackWorks == true, ScopedUsesAddonEnv == true, AddonTableMetaIsNil == true",
        )
        .unwrap();
    assert_eq!(result, (true, true, true));
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn scoped_given_env_fallback_preserves_addon_metatable_changes() {
    let env = WowLuaEnv::new().unwrap();
    load_sync_files(
        &env,
        &[
            ("SyncFixture.toc", scripts::SYNC_XML_TOC),
            ("frame.xml", scripts::SCOPED_ADDON_OWNED_XML),
        ],
    );
    let result: (bool, String, String) = env
        .eval("return ScopedFallbackWorks == true, tostring(AddonTableAnswer), tostring(AddonTableIndexType)")
        .unwrap();
    assert_eq!(result, (true, "42".to_string(), "table".to_string()));
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn plain_xml_mixin_overrides_named_base_method() {
    let env = WowLuaEnv::new().unwrap();
    load_sync_files(
        &env,
        &[
            (
                "SyncFixture.toc",
                "## Title: SyncFixture\ninit.lua\nframe.xml\n",
            ),
            ("init.lua", scripts::PLAIN_MIXIN_LUA),
            ("frame.xml", scripts::PLAIN_MIXIN_XML),
        ],
    );
    env.exec("assert(PlainOverrideFrame:GetFontString() == PlainOverrideSentinel)")
        .unwrap();
}
