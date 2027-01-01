//! Bounded simulator policy for secret-origin aura widget readouts.

use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(feature = "client-wowforever")]
#[test]
fn aura_secret_shown_preserves_false_and_restricts_ancestor_readout() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local parent = CreateFrame('Frame')
        local child = CreateFrame('Frame', nil, parent)
        local hidden = secretwrap(false)
        parent:SetShown(hidden)
        assert(not parent:IsShown() and not child:IsVisible())
        local function addon()
            assert(not pcall(parent.IsShown, parent))
            assert(not pcall(child.IsVisible, child))
            assert(not pcall(parent.SetShown, parent, hidden))
        end
        debug.setobjecttaint(addon, 'SecretDisplayProbe')
        addon()
        assert(not parent:IsShown(), 'rejected mutation must be atomic')
        parent:SetShown(newproxy())
        assert(parent:IsShown(), 'ordinary userdata keeps Lua truthiness')
        parent:SetShown(true)
        local function plain()
            assert(parent:IsShown() and child:IsVisible())
        end
        debug.setobjecttaint(plain, 'SecretDisplayProbe')
        plain()
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn aura_secret_text_rejects_tainted_reads_and_failed_writes_leave_text() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local label = CreateFrame('Frame'):CreateFontString()
        local wrapped = secretwrap('secret duration')
        label:SetText(wrapped)
        assert(label:GetText() == 'secret duration')
        local button = CreateFrame('Button')
        button:SetText('plain button')
        local buttonLabel = button:GetFontString()
        buttonLabel:SetText(wrapped)
        local function addon()
            assert(not pcall(label.GetText, label))
            assert(not pcall(button.GetText, button), 'button must not expose secret child text')
            label:SetText(wrapped)
            assert(not pcall(label.GetText, label), 'an own secret text stays unreadable')
        end
        debug.setobjecttaint(addon, 'SecretDisplayProbe')
        addon()
        assert(label:GetText() == 'secret duration')
        assert(not pcall(label.SetText, label, newproxy()))
        assert(label:GetText() == 'secret duration')
        label:SetText('plain')
        local function plain() assert(label:GetText() == 'plain') end
        debug.setobjecttaint(plain, 'SecretDisplayProbe')
        plain()
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn aura_secret_duration_widget_handoffs_keep_readout_restricted() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"
        local duration = C_DurationUtil.CreateDuration()
        duration:SetTimeFromStart(secretwrap(20, 30, 1))
        local cooldown = CreateFrame('Cooldown')
        local bar = CreateFrame('StatusBar')
        cooldown:SetCooldownFromDurationObject(duration)
        bar:SetTimerDuration(duration)
        local start, span = cooldown:GetCooldownTimes()
        assert(start == 20000 and span == 30000)
        assert(bar:GetTimerDuration() == duration)
        local function addon()
            cooldown:SetCooldownFromDurationObject(duration)
            bar:SetTimerDuration(duration)
            for _, method in ipairs({'GetCooldownTimes', 'GetCooldownDuration', 'GetCooldownDisplayDuration'}) do
                assert(issecretvalue((cooldown[method](cooldown))), method)
            end
            for _, method in ipairs({'GetValue', 'GetMinMaxValues', 'GetInterpolatedValue'}) do
                assert(issecretvalue((bar[method](bar))), method)
            end
            assert(bar:GetTimerDuration() == duration)
        end
        debug.setobjecttaint(addon, 'SecretDisplayProbe')
        addon()
        assert(cooldown:GetCooldownDisplayDuration() == 30000)
        local plain = C_DurationUtil.CreateDuration()
        plain:SetTimeFromStart(10, 5)
        cooldown:SetCooldownFromDurationObject(plain)
        bar:SetTimerDuration(plain)
        local function read_plain()
            assert(cooldown:GetCooldownDisplayDuration() == 5000)
            assert(bar:GetTimerDuration() == plain)
            assert(type(bar:GetValue()) == 'number')
        end
        debug.setobjecttaint(read_plain, 'SecretDisplayProbe')
        read_plain()
    "#).unwrap();
}

const FOREVER_TIMER_DURATION_REJECTION_LUA: &str = r#"
        local plain = C_DurationUtil.CreateDuration()
        plain:SetTimeFromStart(0, 10)
        local bar = CreateFrame('StatusBar')
        bar:SetTimerDuration(plain)
        local secret = C_DurationUtil.CreateDuration()
        secret:SetTimeFromStart(secretwrap(0), 20)
        local wrapped = secretwrap(secret)
        local clock = C_DurationUtil.CreateManualClock(3)
        local unrelated = newproxy(true)
        local function addon()
            for _, candidate in ipairs({ wrapped, clock, unrelated }) do
                local ok, err = pcall(bar.SetTimerDuration, bar, candidate)
                assert(not ok, 'timer duration accepted non-duration userdata')
                assert(tostring(err):find('expected duration object, not userdata', 1, true), tostring(err))
                assert(bar:GetTimerDuration() == plain, 'rejected input replaced timer duration')
                assert(type(bar:GetValue()) == 'number', 'rejection dropped timing read access')
            end
        end
        debug.setobjecttaint(addon, 'StatusBarDurationProbe')
        addon()
        bar:SetTimerDuration(secret)
        local function reject_on_secret()
            local ok, err = pcall(bar.SetTimerDuration, bar, clock)
            assert(not ok and tostring(err):find('expected duration object, not userdata', 1, true))
            assert(bar:GetTimerDuration() == secret and issecretvalue(bar:GetValue()))
        end
        debug.setobjecttaint(reject_on_secret, 'StatusBarDurationProbe')
        reject_on_secret()
        assert(bar:GetTimerDuration() == secret)
"#;

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_statusbar_timer_duration_rejects_wrapped_and_unrelated_userdata() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(FOREVER_TIMER_DURATION_REJECTION_LUA).unwrap();
}

#[cfg(feature = "forbidden-aspects")]
#[test]
fn aura_secret_geometry_decodes_native_arguments_and_keeps_mixed_origins() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"
        local f = CreateFrame('Frame', nil, UIParent)
        f:SetPoint(secretwrap('CENTER', UIParent, 'CENTER', 3, 4))
        f:SetSize(secretwrap(42, 24))
        local point, relative, relativePoint, x, y = f:GetPoint()
        assert(point == 'CENTER' and relative == UIParent and relativePoint == 'CENTER')
        assert(x == 3 and y == 4 and f:GetWidth() == 42 and f:GetHeight() == 24)
        local child = CreateFrame('Frame', nil, f)
        child:SetAllPoints(f)
        local relativeChild = CreateFrame('Frame', nil, UIParent)
        relativeChild:SetPoint('CENTER', f, 'CENTER')
        relativeChild:SetSize(3, 4)
        local wrappedWidth, wrappedHeight = secretwrap(99, 88)
        local wrappedPoint = secretwrap('LEFT')
        local function addon()
            for _, method in ipairs({'GetPoint','GetNumPoints','GetSize','GetWidth','GetHeight',
                'GetRect','GetScaledRect','GetLeft','GetRight','GetTop','GetBottom','GetCenter'}) do
                assert(not pcall(f[method], f), method)
            end
            assert(not pcall(child.GetRect, child), 'parent-derived geometry must remain secret')
            assert(not pcall(relativeChild.GetCenter, relativeChild), 'anchor-derived geometry must remain secret')
            assert(not pcall(f.SetPoint, f, wrappedPoint, UIParent, 'LEFT', 9, 8))
            assert(not pcall(f.SetSize, f, wrappedWidth, wrappedHeight))
            assert(not pcall(f.SetSize, f, 99, wrappedHeight))
        end
        debug.setobjecttaint(addon, 'SecretGeometryProbe')
        assert(securecall(pcall, addon))
        assert(f:GetWidth() == 42 and f:GetHeight() == 24)
        assert(select(4, f:GetPoint()) == 3)
        assert(not pcall(f.SetPoint, f, secretwrap('BAD_POINT'), UIParent))
        assert(select(4, f:GetPoint()) == 3)
        f:ClearAllPoints()
        f:SetPoint('CENTER', UIParent, 'CENTER', 0, 0)
        f:SetWidth(42)
        local function mixed() assert(not pcall(f.GetHeight, f)) end
        debug.setobjecttaint(mixed, 'SecretGeometryProbe')
        assert(securecall(pcall, mixed))
        f:SetHeight(24)
        local function public() assert(f:GetWidth() == 42 and f:GetHeight() == 24) end
        debug.setobjecttaint(public, 'SecretGeometryProbe')
        assert(securecall(pcall, public))
        f:SetPoint(secretwrap('TOPLEFT', nil, nil, 7, 8))
        assert(select(4, f:GetPointByName('TOPLEFT')) == 7)
        f:SetPoint('TOPLEFT', nil, nil, 7, 8)
        assert(securecall(pcall, public))
        f:SetPoint(secretwrap('CENTER', 11, 12))
        assert(select(4, f:GetPointByName('CENTER')) == 11)
    "#).unwrap();
}

#[cfg(all(feature = "forbidden-aspects", feature = "optional-tests"))]
#[test]
fn aura_secret_texture_replaces_and_clears_without_plain_readout() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"
        local texture = CreateFrame('Frame'):CreateTexture()
        texture:SetTexture(135907)
        local wrapped = secretwrap(136243)
        texture:SetTexture(wrapped)
        assert(texture:GetTexture() == 136243 and texture:GetTextureFileID() == 136243)
        local function addon()
            for _, method in ipairs({'GetTexture','GetTextureFileID','GetTextureFilePath','GetAtlas'}) do
                assert(not pcall(texture[method], texture), method)
            end
            assert(pcall(texture.SetTexture, texture, wrapped),
                'SetTexture must accept a marked file ID from tainted code')
            local pathOk, pathError = pcall(texture.SetTexture, texture,
                secretwrap('Interface\\Icons\\Spell_Holy_FlashHeal'))
            assert(not pathOk and pathError == 'Cannot set texture to a secret string value.',
                'a tainted secret texture path must keep the native string error')
        end
        debug.setobjecttaint(addon, 'SecretTextureProbe')
        assert(securecall(pcall, addon))
        assert(texture:GetTexture() == 136243)
        texture:SetTexture({})
        assert(securecall(pcall, addon))
        assert(texture:GetTexture() == 136243, 'ignored input must retain old source and secrecy')
        texture:SetTexture(secretwrap(nil))
        assert(texture:GetTexture() == nil and texture:GetTextureFileID() == nil)
        assert(securecall(pcall, addon))
        texture:SetTexture(secretwrap('Interface\\Icons\\Spell_Holy_FlashHeal'))
        assert(texture:GetTexture() ~= nil)
        texture:SetTexture(135907)
        local function public() assert(texture:GetTexture() == 135907) end
        debug.setobjecttaint(public, 'SecretTextureProbe')
        assert(securecall(pcall, public))
        texture:SetTexture(wrapped)
        texture:SetColorTexture(1, 0, 0, 1)
        local function cleared() assert(texture:GetTexture() == nil) end
        debug.setobjecttaint(cleared, 'SecretTextureProbe')
        assert(securecall(pcall, cleared))
    "#).unwrap();
}

#[cfg(all(feature = "optional-tests", feature = "client-retail"))]
#[test]
fn tainted_secret_texture_target_reports_prevention_error() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("BlockedSecretTexture = CreateFrame('Frame'):CreateTexture()")
        .unwrap();
    let texture_id = crate::common::aura_container_harness::frame_id(&env, "BlockedSecretTexture");
    env.state()
        .borrow_mut()
        .widgets
        .get_mut(texture_id)
        .expect("secret target texture exists")
        .prevent_secret_values = true;

    env.exec(
        r#"
        local function addon()
            local ok, err = pcall(BlockedSecretTexture.SetTexture, BlockedSecretTexture,
                secretwrap(136243))
            assert(not ok)
            assert(err == 'Attempt to set secret values on an object that prevents secret values', err)
        end
        debug.setobjecttaint(addon, 'SecretTextureProbe')
        addon()
        "#,
    )
    .unwrap();
}

#[cfg(all(feature = "optional-tests", feature = "client-retail"))]
#[test]
fn tainted_secret_texture_string_reports_native_error() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local texture = CreateFrame('Frame'):CreateTexture()
        local function addon()
            local ok, err = pcall(texture.SetTexture, texture,
                secretwrap('Interface\\Icons\\Spell_Holy_FlashHeal'))
            assert(not ok and err == 'Cannot set texture to a secret string value.', err)
        end
        debug.setobjecttaint(addon, 'SecretTextureStringProbe')
        addon()
        "#,
    )
    .unwrap();
}

#[cfg(all(feature = "optional-tests", feature = "client-retail"))]
#[test]
fn tainted_secretwrap_does_not_reject_a_marked_number() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local marked = secretwrap(136243)
        local function addon()
            assert(not issecure(), 'secretwrap probe must run with a tainted source')
            local ok, err = pcall(secretwrap, marked)
            assert(ok, err)
        end
        debug.setobjecttaint(addon, 'AuraKit')
        addon()
        "#,
    )
    .unwrap();
}

modern_engine_namespace_fixture! {
#[test]
fn aura_geometry_texture_plain_handoffs_preserve_values() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local f = CreateFrame('Frame', nil, UIParent)
        f:SetPoint('CENTER', UIParent, 'CENTER', 3, 4)
        f:SetSize(42, 24)
        assert(f:GetWidth() == 42 and f:GetHeight() == 24)
        assert(select(4, f:GetPoint()) == 3)
        f:SetWidth(43)
        f:SetHeight(25)
        assert(f:GetWidth() == 43 and f:GetHeight() == 25)
        f:SetPoint('CENTER', 7, 8)
        assert(select(4, f:GetPoint()) == 7)
        local texture = f:CreateTexture()
        texture:SetTexture(135907)
        assert(texture:GetTexture() == 135907)
        texture:SetTexture(nil)
        assert(texture:GetTexture() == nil)
    "#,
    )
    .unwrap();
}
}
