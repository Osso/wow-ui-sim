#![cfg(feature = "retail-12-0-7")]

use wow_ui_sim::lua_api::WowLuaEnv;

const SETUP: &str = r#"
    Clock = C_DurationUtil.CreateManualClock(10)
    Duration = C_DurationUtil.CreateDuration()
    Duration:SetClock(Clock)
    Duration:SetTimeFromStart(10, 8, 0.5)
    Label = CreateFrame('Frame'):CreateFontString()
    Formatter = C_StringUtil.CreateSecondsFormatter()
    Formatter:SetDefaultAbbreviation(Enum.SecondsFormatterAbbreviation.OneLetter)
    Formatter:SetStripIntervalWhitespace(Enum.SecondsFormatterIntervalWhitespace.Strip)
    Binding = C_DurationUtil.CreateDurationTextBinding()
    Binding:SetDuration(Duration)
    Binding:SetFontString(Label)
    Binding:SetFormatter(Formatter)
"#;

fn binding_environment() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("duration binding environment");
    env.exec(SETUP).expect("concrete binding fixture");
    env
}

#[test]
fn p1207_binding_defaults_and_exact_query_arity() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"
        local a = C_DurationUtil.CreateDurationTextBinding()
        local b = C_DurationUtil.CreateDurationTextBinding()
        assert(type(a) == 'userdata' and a ~= b)
        -- INFERRED: cleared configuration has no implicit duration/formatter/text.
        for _, name in ipairs({'GetDuration','GetFontString','GetExpiredText','GetZeroDurationText'}) do
            assert(select('#', a[name](a)) == 1 and a[name](a) == nil, name)
        end
        for _, item in ipairs({{'CanFormatText',false},{'CanUpdateFontString',false},
                              {'IsEnabled',true},{'GetTimeModifier',0},{'GetUpdateInterval',1}}) do
            assert(select('#', a[item[1]](a)) == 1 and a[item[1]](a) == item[2], item[1])
        end
        -- Retail 12.1.5 shares the R17 empty-state result; 12.0.7 keeps its earlier contract.
        if type(a.SetTextColorCurve) == 'function' then
            assert(a:GetFormattedText() == '')
        else
            assert(not pcall(a.GetFormattedText, a))
        end
        assert(select('#', a:SetZeroDurationText('unset')) == 0)
        if type(a.SetTextColorCurve) == 'function' then
            assert(not a:CanFormatText() and a:GetFormattedText() == 'unset')
        else
            assert(a:CanFormatText() and a:GetFormattedText() == 'unset')
        end
        assert(not a:CanUpdateFontString() and not b:CanFormatText())
        assert(select('#', a:Disable()) == 0 and not a:IsEnabled())
        assert(select('#', a:Enable()) == 0 and a:IsEnabled())
    "#).unwrap();
}

#[test]
fn p1207_binding_state_roundtrips_copy_assign_and_reset_preserve_surface() {
    let env = binding_environment();
    env.exec(r#"
        assert(Binding:GetDuration() == Duration and Binding:GetFontString() == Label)
        assert(select('#', Binding:SetTimeModifier(1)) == 0)
        assert(select('#', Binding:SetUpdateInterval(0.25)) == 0)
        assert(select('#', Binding:SetExpiredText('finished')) == 0)
        assert(select('#', Binding:SetZeroDurationText('empty')) == 0)
        assert(Binding.GetClock == nil and Binding.SetClock == nil)
        local copy = Binding:Copy()
        local assigned = C_DurationUtil.CreateDurationTextBinding()
        assert(select('#', assigned:Assign(Binding)) == 0)
        for _, item in ipairs({copy, assigned}) do
            assert(item ~= Binding and item:GetDuration() == Duration and item:GetFontString() == Label)
            assert(item:GetTimeModifier() == 1 and item:GetUpdateInterval() == 0.25)
            assert(item:GetExpiredText() == 'finished' and item:GetZeroDurationText() == 'empty')
        end
        copy:SetTimeModifier(0); copy:SetUpdateInterval(2); copy:Disable()
        assert(Binding:GetTimeModifier() == 1 and Binding:GetUpdateInterval() == 0.25 and Binding:IsEnabled())
        assert(assigned:GetTimeModifier() == 1 and assigned:GetUpdateInterval() == 0.25)
        assigned:SetToDefaults()
        assert(assigned:GetDuration() == nil and assigned:GetFontString() == nil)
        assert(assigned:IsEnabled() and assigned:GetTimeModifier() == 0 and assigned:GetUpdateInterval() == 1)
        assert(assigned:GetExpiredText() == nil and assigned:GetZeroDurationText() == nil)
        assert(not assigned:CanFormatText() and Binding:GetDuration() == Duration)
        Binding:SetTextFormat('remaining %s') -- Preserve existing percent-format extension.
        assert(Binding:GetFormattedText() == 'remaining 16s')
    "#).unwrap();
}

#[test]
fn p1207_binding_formats_live_host_clock_rate_zero_and_expiration() {
    let env = binding_environment();
    env.exec(
        r#"
        Binding:SetExpiredText('done'); Binding:SetZeroDurationText('zero')
        Clock:SetTime(9)
        assert(Binding:GetFormattedText() == '8s')
        Clock:SetTime(12)
        assert(select('#', Binding:GetFormattedText()) == 1 and Binding:GetFormattedText() == '6s')
        Binding:SetTimeModifier(1)
        assert(Binding:GetFormattedText() == '14s')
        Clock:SetTime(18)
        assert(Binding:GetFormattedText() == 'done')
        Clock:RewindTime(1)
        assert(Binding:GetFormattedText() == '9s')
        Duration:SetTimeFromStart(100, 0)
        -- INFERRED: zero text wins even though inherited fully-elapsed rule reports expired.
        assert(Duration:HasExpired() and Binding:GetFormattedText() == 'zero')
        Duration:SetTimeFromStart(10, 2, 0.5)
        Clock:SetTime(11)
        assert(Binding:GetFormattedText() == '3s')
        Binding:UpdateFontString()
        assert(Label:GetText() == '3s')
    "#,
    )
    .unwrap();
}

const REPLACED_DURATION_METHODS_LUA: &str = r#"
        Binding:SetExpiredText('done'); Binding:SetZeroDurationText('zero')
        local replacements = {
            GetRemainingDuration = function() return 999 end,
            IsZero = function() return true end,
            HasExpired = function() return true end,
        }
        for name, replacement in pairs(replacements) do
            assert(not pcall(rawset, Duration, name, replacement))
            assert(not pcall(function() Duration[name] = replacement end))
        end
        Clock:SetTime(12)
        assert(Duration:GetRemainingDuration() ~= 999)
        assert(Binding:GetFormattedText() == '6s', 'binding sampled replaced remaining method')
        assert(Binding:CanFormatText() and Binding:GetFormattedText() == '6s')
        Binding:SetTimeModifier(1)
        assert(Binding:GetFormattedText() == '14s')
        Binding:UpdateFontString()
        assert(Label:GetText() == '14s')
        Clock:SetTime(18)
        assert(Binding:GetFormattedText() == 'done')
        Clock:RewindTime(1)
        assert(Binding:GetFormattedText() == '9s')
        Duration:SetTimeFromStart(100, 0)
        assert(Binding:GetFormattedText() == 'zero')
        Binding:SetZeroDurationText(nil)
        if type(Binding.SetTextColorCurve) == 'function' then
            -- VERIFIED R17: a live duration and nonempty format keep formatting available.
            assert(Binding:CanFormatText())
        else
            assert(not Binding:CanFormatText())
        end
"#;

#[test]
fn p1207_binding_ignores_replaced_duration_methods() {
    let env = binding_environment();
    env.exec(REPLACED_DURATION_METHODS_LUA).unwrap();
}

#[test]
fn p1207_binding_automatic_updates_read_live_state_and_respect_disable_interval() {
    let env = binding_environment();
    env.fire_on_update(0.125).unwrap();
    env.exec("assert(Label:GetText() == '8s'); Clock:SetTime(12)")
        .unwrap();
    env.fire_on_update(0.5).unwrap();
    env.exec("assert(Label:GetText() == '8s')").unwrap();
    env.fire_on_update(0.5).unwrap();
    env.exec("assert(Label:GetText() == '6s'); Binding:Disable(); Clock:SetTime(13)")
        .unwrap();
    env.fire_on_update(20.0).unwrap();
    env.exec("assert(Label:GetText() == '6s'); Binding:Enable()")
        .unwrap();
    env.fire_on_update(0.125).unwrap();
    env.exec("assert(Label:GetText() == '5s'); Binding:SetUpdateInterval(0); Clock:SetTime(14)")
        .unwrap();
    env.fire_on_update(0.01).unwrap();
    env.exec("assert(Label:GetText() == '4s'); Clock:SetTime(15)")
        .unwrap();
    env.fire_on_update(0.01).unwrap();
    env.exec("assert(Label:GetText() == '3s')").unwrap();
}

#[test]
fn p1207_binding_configuration_and_clock_are_environment_local() {
    let first = binding_environment();
    let second = binding_environment();
    first.exec("Clock:SetTime(12); Binding:SetTimeModifier(1); Binding:SetUpdateInterval(0); Binding:SetExpiredText('first')").unwrap();
    second
        .exec("Clock:SetTime(11); Binding:Disable(); Binding:SetExpiredText('second')")
        .unwrap();
    let first_text: String = first.eval("return Binding:GetFormattedText()").unwrap();
    let second_text: String = second.eval("return Binding:GetFormattedText()").unwrap();
    assert_eq!(first_text, "14s");
    assert_eq!(second_text, "7s");
    first.exec("assert(Binding:IsEnabled() and Binding:GetUpdateInterval() == 0 and Binding:GetExpiredText() == 'first')").unwrap();
    second.exec("assert(not Binding:IsEnabled() and Binding:GetUpdateInterval() == 1 and Binding:GetExpiredText() == 'second')").unwrap();
}

#[test]
fn p1207_binding_rejects_forged_fontstring_without_storing_it() {
    let env = binding_environment();
    env.exec(
        r#"
        local forged = {GetObjectType=function() return 'FontString' end, SetText=function() end}
        local ok, message = pcall(Binding.SetFontString, Binding, forged)
        assert(not ok, 'binding accepted forged FontString')
        assert(tostring(message):find('FontString', 1, true))
        assert(Binding:GetFontString() == Label)
        local empty = C_DurationUtil.CreateDurationTextBinding()
        assert(not pcall(empty.SetFontString, empty, forged))
        assert(empty:GetFontString() == nil)
        local frame = CreateFrame('Frame')
        frame.GetObjectType = function() return 'FontString' end
        assert(not pcall(Binding.SetFontString, Binding, frame))
        assert(Binding:GetFontString() == Label)
        local real = CreateFrame('Frame'):CreateFontString()
        real.GetObjectType = function() return 'Frame' end
        assert(select('#', Binding:SetFontString(real)) == 0)
        assert(Binding:GetFontString() == real)
        Clock:SetTime(12)
        Binding:UpdateFontString()
        assert(real:GetText() == '6s', 'genuine FontString did not receive live text')
        local wrappedForged, deniedExtra = secretwrap(forged, 1)
        forceinsecure()
        local denied, denial = pcall(Binding.SetFontString, Binding, wrappedForged)
        assert(not denied and tostring(denial):find('untainted', 1, true), tostring(denial))
        assert(not pcall(Binding.SetFontString, Binding, real, deniedExtra))
        assert(Binding:GetFontString() == real)
    "#,
    )
    .unwrap();
}

#[test]
fn p1207_binding_invalid_setters_reject_before_mutation() {
    let env = binding_environment();
    env.exec(r#"
        -- VERIFIED R17 (docs/specs/duration-text-binding.md): rejected setters
        -- preserve both formatted output and readiness.
        local function rejectsWithoutChangingOutput(name, ...)
            local beforeText = Binding:GetFormattedText()
            local beforeCanFormat = Binding:CanFormatText()
            local ok = pcall(Binding[name], Binding, ...)
            assert(not ok, name .. ' accepted invalid input')
            assert(Binding:GetFormattedText() == beforeText, name .. ' changed formatted text')
            assert(Binding:CanFormatText() == beforeCanFormat, name .. ' changed CanFormatText')
        end
        Binding:SetExpiredText('keep'); Binding:SetZeroDurationText('keep-zero')
        rejectsWithoutChangingOutput('Assign', {})
        for _, name in ipairs({'SetDuration','SetFontString','SetTimeModifier','SetUpdateInterval','SetEnabled','SetFormatter'}) do
            rejectsWithoutChangingOutput(name)
            rejectsWithoutChangingOutput(name, nil)
            rejectsWithoutChangingOutput(name, {})
        end
        for _, value in ipairs({-1, math.huge, -math.huge, 0/0, '0.25', false}) do
            rejectsWithoutChangingOutput('SetUpdateInterval', value)
        end
        rejectsWithoutChangingOutput('SetTimeModifier', 1.5)
        rejectsWithoutChangingOutput('SetExpiredText', 12)
        rejectsWithoutChangingOutput('SetZeroDurationText', false)
        assert(Binding:GetDuration() == Duration and Binding:GetFontString() == Label)
        assert(Binding:GetTimeModifier() == 0 and Binding:GetUpdateInterval() == 1 and Binding:IsEnabled())
        assert(Binding:GetExpiredText() == 'keep' and Binding:GetZeroDurationText() == 'keep-zero')
        Binding:SetExpiredText(nil); Binding:SetZeroDurationText(nil)
        assert(Binding:GetExpiredText() == nil and Binding:GetZeroDurationText() == nil)
        local formatter = newproxy(true)
        getmetatable(formatter).__index = {FormatNumber = function() error('formatter boundary') end}
        local strictFormatter = type(Binding.SetTextColorCurve) == 'function'
        if strictFormatter then
            rejectsWithoutChangingOutput('SetFormatter', formatter)
        else
            Binding:SetFormatter(formatter)
            local ok, errorValue = pcall(Binding.GetFormattedText, Binding)
            assert(not ok and tostring(errorValue):find('formatter boundary', 1, true))
            assert(Label:GetText() == nil or Label:GetText() == '')
        end
        for _, callback in ipairs({function() return nil end, function() return 12 end}) do
            local invalid = newproxy(true)
            getmetatable(invalid).__index = {FormatNumber=callback}
            if strictFormatter then
                rejectsWithoutChangingOutput('SetFormatter', invalid)
            else
                Binding:SetFormatter(invalid)
                assert(not pcall(Binding.GetFormattedText, Binding))
            end
        end
    "#).unwrap();
}

#[test]
fn p1207_binding_allowed_when_untainted_authenticates_every_input_and_extra_first() {
    let env = binding_environment();
    env.exec(r#"
        local wrappedDuration, wrappedFont, wrappedModifier, wrappedInterval, wrappedText, extra =
            secretwrap(Duration, Label, 1, 0.25, 'wrapped', 3)
        Binding:SetDuration(wrappedDuration)
        Binding:SetFontString(wrappedFont)
        Binding:SetTimeModifier(wrappedModifier)
        Binding:SetUpdateInterval(wrappedInterval)
        Binding:SetExpiredText(wrappedText)
        assert(Binding:GetDuration() == Duration and Binding:GetFontString() == Label)
        assert(Binding:GetTimeModifier() == 1 and Binding:GetUpdateInterval() == 0.25)
        assert(issecretvalue(Binding:GetExpiredText()) and secretunwrap(Binding:GetExpiredText()) == 'wrapped')
        Binding:SetZeroDurationText(secretwrap(nil))
        assert(Binding:GetZeroDurationText() == nil)
        local cases = {{'SetDuration',wrappedDuration},{'SetFontString',wrappedFont},
            {'SetTimeModifier',wrappedModifier},{'SetUpdateInterval',wrappedInterval},
            {'SetExpiredText',wrappedText},{'SetZeroDurationText',wrappedText}}
        local function addon()
            assert(debug.getstacktaint() == 'BindingAudit')
            for _, item in ipairs(cases) do
                local method = Binding[item[1]]
                assert(not pcall(method, Binding, item[2]))
                -- Invalid receiver/early explicit input may not hide a later secret extra.
                for _, receiver in ipairs({{}, Binding}) do
                    local ok, message = pcall(method, receiver, {}, extra)
                    assert(not ok and tostring(message):find('untainted', 1, true), item[1])
                end
            end
            assert(Binding:GetDuration() == Duration and Binding:GetTimeModifier() == 1)
            Binding:SetUpdateInterval(0.5)
            assert(Binding:GetUpdateInterval() == 0.5 and debug.getstacktaint() == 'BindingAudit')
        end
        debug.setobjecttaint(addon, 'BindingAudit'); assert(securecall(pcall, addon))
        assert(debug.getstacktaint() == nil and Binding:GetExpiredText() ~= nil)
        -- Secure callers also authenticate extras, then perform ordinary validation.
        Binding:SetUpdateInterval(0.75, extra)
        assert(Binding:GetUpdateInterval() == 0.75)
    "#).unwrap();
}

#[test]
fn p1207_binding_secret_timing_and_text_stay_opaque_to_tainted_callers() {
    let env = binding_environment();
    env.exec(
        r#"
        Duration:SetTimeFromStart(secretwrap(10, 8, 0.5))
        local text = Binding:GetFormattedText()
        -- INFERRED: sampled secret timing yields a VM-owned secret text result.
        assert(issecretvalue(text) and secretunwrap(text) == '8s', 'secret boundary 7')
        local function addon()
            assert(not pcall(Binding.GetFormattedText, Binding), 'secret boundary 9')
            assert(not pcall(secretunwrap, text), 'secret boundary 10')
            assert(debug.getstacktaint() == 'BindingSecretAudit', 'secret boundary 11')
        end
        debug.setobjecttaint(addon, 'BindingSecretAudit'); assert(securecall(pcall, addon))
        assert(debug.getstacktaint() == nil, 'secret boundary 14')
        local setText = Label.SetText
        local handedText
        Label.SetText = function(label, value)
            handedText = value
            setText(label, value)
        end
        Binding:UpdateFontString()
        assert(issecretvalue(handedText) and secretunwrap(handedText) == '8s', 'secret SetText input')
        -- Existing FontString policy returns plain text to a secure caller.
        assert(Label:GetText() == '8s', 'secure FontString read')
        Binding:SetExpiredText('expired'); Clock:SetTime(18)
        local expired = Binding:GetFormattedText()
        assert(issecretvalue(expired) and secretunwrap(expired) == 'expired', 'secret boundary 20')
        Binding:SetZeroDurationText('zero'); Duration:SetTimeFromStart(100, 0)
        local zeroTiming = Binding:GetFormattedText()
        assert(issecretvalue(zeroTiming) and secretunwrap(zeroTiming) == 'zero', 'secret boundary 23')
        Duration:SetToDefaults()
        local zero = secretwrap('hidden-zero')
        Binding:SetZeroDurationText(zero)
        local function readZero()
            local result = Binding:GetFormattedText()
            assert(issecretvalue(result) and not pcall(secretunwrap, result), 'secret boundary 29')
            assert(debug.getstacktaint() == 'BindingZeroAudit', 'secret boundary 30')
        end
        debug.setobjecttaint(readZero, 'BindingZeroAudit'); readZero()
    "#,
    )
    .unwrap();
}

#[test]
fn p1207_has_expired_inherits_zero_span_and_authenticates_modifiers_and_extras() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local clock = C_DurationUtil.CreateManualClock(-5)
        local duration = C_DurationUtil.CreateDuration()
        duration:SetClock(clock)
        -- INFERRED inherited 12.0.5 fully-elapsed semantics; source lists addition only.
        assert(duration:HasExpired())
        duration:SetTimeFromStart(10, 4)
        assert(not duration:HasExpired())
        clock:SetTime(14)
        assert(select('#', duration:HasExpired()) == 1 and duration:HasExpired())
        local modifier, extra = secretwrap(1, 5)
        assert(duration:HasExpired(modifier, extra))
        local function addon()
            local ok, message = pcall(duration.HasExpired, {}, {}, extra)
            assert(not ok and tostring(message):find('untainted', 1, true))
            assert(not pcall(duration.HasExpired, duration, modifier))
            assert(duration:HasExpired(0) and debug.getstacktaint() == 'ExpiredAudit')
        end
        debug.setobjecttaint(addon, 'ExpiredAudit'); assert(securecall(pcall, addon))
        assert(debug.getstacktaint() == nil)
        assert(not pcall(duration.HasExpired, duration, 2))
    "#,
    )
    .unwrap();
}
