use wow_ui_sim::lua_api::WowLuaEnv;

const SECRET_INPUT_LIFECYCLE_LUA: &str = r#"
        local d = C_DurationUtil.CreateDuration()
        local clock = C_DurationUtil.CreateManualClock(25)
        d:SetClock(clock)
        assert(not d:HasSecretValues())
        d:SetTimeFromEnd(secretwrap(50, 30, nil))
        assert(d:HasSecretValues() and d:GetStartTime() == 20)
        assert(d:GetEndTime() == 50 and d:GetTotalDuration() == 30)
        assert(d:GetRemainingDuration() == 25 and d:GetModRate() == 1)
        assert(not pcall(rawget, d, -1), 'userdata timing must not be raw-readable')
        local copy = d:Copy()
        local assigned = C_DurationUtil.CreateDuration()
        assigned:Assign(d)
        for _, other in ipairs({copy, assigned}) do
            assert(other ~= d and other:HasSecretValues())
            assert(other:GetClock() == clock and other:GetStartTime() == 20)
            assert(not pcall(rawget, other, -1), 'copy must not be raw-readable')
        end
        d:SetTimeFromStart(10, 20, 2)
        assert(d:HasSecretValues() and d:GetEndTime() == 30)
        d:SetTimeSpan(secretwrap(12), 18)
        assert(d:GetTotalDuration() == 6 and d:HasSecretValues())
        d:Reset()
        assert(d:IsZero() and d:HasSecretValues() and d:GetClock() == clock)
        local plain = C_DurationUtil.CreateDuration()
        plain:SetTimeFromStart(3, 4)
        d:Assign(plain)
        assert(d:HasSecretValues() and d:GetStartTime() == 3)
        assert(d:GetClock() == nil and d:GetTotalDuration() == 4)
        d:SetToDefaults()
        assert(not d:HasSecretValues() and d:IsZero() and d:GetClock() == nil)
        assert(d:GetStartTime() == 0 and d:GetTotalDuration() == 0)
        assert(copy:HasSecretValues() and copy:GetStartTime() == 20)
        assert(assigned:HasSecretValues() and assigned:GetTotalDuration() == 30)
"#;

const SECRET_TAINTED_QUERIES_LUA: &str = r#"
        local d = C_DurationUtil.CreateDuration()
        local clock = C_DurationUtil.CreateManualClock(25)
        d:SetClock(clock)
        d:SetTimeFromStart(secretwrap(20, 30, 1))
        local wrapped = secretwrap(12)
        local plain = C_DurationUtil.CreateDuration()
        plain:SetTimeFromStart(2, 3)
        local function tainted()
            assert(not issecure() and d:HasSecretValues())
            local copied = d:Copy()
            assert(copied:HasSecretValues())
            for _, name in ipairs({
                'GetStartTime', 'GetEndTime', 'GetTotalDuration', 'GetElapsedDuration',
                'GetRemainingDuration', 'GetElapsedPercent', 'GetRemainingPercent',
                'GetModRate', 'GetClockTime', 'IsZero', 'HasStarted', 'HasExpired', 'IsActive'
            }) do
                local ok = pcall(d[name], d)
                assert(not ok, name .. ' disclosed secret timing')
                assert(not pcall(copied[name], copied), name .. ' copy bypass')
            end
            for _, mutate in ipairs({
                function() d:SetTimeFromStart(1,2) end,
                function() d:SetTimeFromEnd(9,2) end,
                function() d:SetTimeSpan(1,2) end,
                function() plain:SetTimeFromStart(wrapped,2) end,
                function() plain:Assign(d) end,
                function() d:Assign(plain) end,
                function() d:Reset() end,
                function() d:SetToDefaults() end,
                function() d:SetClock({time=30}) end,
            }) do assert(not pcall(mutate), 'tainted mutation accepted') end
            assert(not plain:HasSecretValues() and plain:GetStartTime() == 2)
            assert(plain:GetTotalDuration() == 3)
            assert(d:HasSecretValues(), 'rejection preserved secret timing')
            assert(not pcall(rawget, d, -1), 'secret timing must not be raw-readable')
            for _, method in ipairs({'GetStartTime', 'GetRemainingDuration', 'IsZero', 'HasExpired'}) do
                assert(issecretvalue(d[method](d)), method)
            end
        end
        debug.setobjecttaint(tainted, 'DurationCoreProbe')
        tainted()
        assert(issecure() and d:GetStartTime() == 20 and d:GetTotalDuration() == 30)
        assert(d:GetClock() == clock and d:GetClockTime() == 25)
"#;

#[cfg(feature = "client-retail")]
#[test]
fn retail_native_aura_button_preserves_wrapped_duration_arguments() {
    let ui = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path().unwrap();
    let env = crate::common::blizzard_addon_harness::new_blizzard_addon_env(&ui);
    crate::common::blizzard_addon_harness::load_blizzard_addon_closure_into_env(
        &env,
        &ui,
        &["Blizzard_AuraContainer"],
        &[],
    );
    env.exec(
        r#"
        local mixin = __secureenv.AuraButtonPrivateMixin
        assert(mixin and type(mixin.UpdateAuraDuration) == 'function')
        local duration = C_DurationUtil.CreateDuration()
        local button = { auraDuration = duration,
            auraData = { expirationTime = 50, duration = 30, timeMod = 2 } }
        mixin.UpdateAuraDuration(button)
        assert(duration:HasSecretValues())
        assert(duration:GetEndTime() == 50 and duration:GetTotalDuration() == 30)
        assert(duration:GetModRate() == 2)
        local initial = duration
        button.auraData = { expirationTime = 0, duration = 30 }
        mixin.UpdateAuraDuration(button)
        assert(button.auraDuration == initial and duration:HasSecretValues())
        assert(duration:IsZero())
        local function values(...) return select('#', ...), ... end
        local count, first, second, third = values(secretwrap(8, nil, 3))
        assert(count == 3 and issecretvalue(first) and issecretvalue(second)
            and issecretvalue(third))
        assert(secretunwrap(first, second, third) == 8)
        assert(select('#', secretunwrap(first, second, third)) == 3)
        assert(select(2, secretunwrap(first, second, third)) == nil)
        assert(select(3, secretunwrap(first, second, third)) == 3)
        assert(not canaccessvalue(first) and not canaccessallvalues(1, first))
        local function tainted()
            assert(not issecure())
            assert(issecretvalue(first) and not canaccessvalue(first))
            assert(issecretvalue(secretwrap(1)))
            assert(not pcall(secretunwrap, first))
            assert(issecretvalue(duration:GetEndTime()))
            assert(not pcall(duration.SetTimeFromEnd, duration, first, 2, 1))
        end
        debug.setobjecttaint(tainted, 'RetailAuraDurationProbe')
        tainted()
        assert(duration:IsZero() and duration:HasSecretValues())
        "#,
    )
    .expect("unchanged Blizzard aura duration consumer preserves wrapped timing and identity");
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_native_custom_aura_reads_wrapped_asset_fields() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_closure(
        &["Blizzard_AuraContainer"],
        &[],
        |env, _| {
            env.exec(r#"
                local container = CreateFrame('AuraContainer', nil, UIParent, 'CustomAuraContainerTemplate')
                local provider = __secureenv.AuraContainerUtil.CreateCustomFrameProvider(
                    (__secureenv.GetForbiddenObjectTable or GetForbiddenObjectTable)(container), {batchSize=1,
                    templateNames={'CustomAuraButtonTemplate'}, initializeFrame=function(button)
                        CustomAssetTexture = button:CreateTexture(nil, 'OVERLAY')
                        button:AddDispelTypeTexture(CustomAssetTexture, {
                            style=Enum.CustomAuraButtonDispelTypeTextureStyle.CustomAsset,
                            showWhenHelpful=true, showWithoutDispelType=true,
                            customDispelAssetMap={None={asset=134400,
                                texCoords={left=0.1, right=0.9, top=0.2, bottom=0.8}}},
                        })
                    end})
                local button = provider:AcquireFrame()
                local private = (__secureenv.GetForbiddenObjectTable or GetForbiddenObjectTable)(button)
                local aura = {auraInstanceID=9982, spellId=19750, name='Custom asset',
                    duration=8, expirationTime=8, timeMod=1, applications=1,
                    isHelpful=true, sourceUnit='player'}
                private:SetAuraInstance('player', aura)
                private:UpdateAuraDisplay()
                assert(CustomAssetTexture:GetTexture() == 134400, 'wrapped asset was not applied')
                local left, top, _, bottom, right = CustomAssetTexture:GetTexCoord()
                assert(math.abs(left-0.1)<0.001 and math.abs(right-0.9)<0.001)
                assert(math.abs(top-0.2)<0.001 and math.abs(bottom-0.8)<0.001)
                aura.dispelName = 'Curse'
                private:UpdateAuraInstance('player', aura)
                private:UpdateAuraDisplay()
                assert(CustomAssetTexture:GetTexture() == nil, 'wrapped missing asset did not clear texture')
            "#).expect("unchanged aura rendering reads the asset and clears its missing-key branch");
        },
    );
}

// Secret lifecycle/access expectations below are explicit simulator guesses, not native proof.
#[cfg(feature = "client-wowforever")]
#[test]
fn duration_core_secret_inputs_store_wrappers_and_preserve_lifecycle() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(SECRET_INPUT_LIFECYCLE_LUA)
        .expect("secret duration lifecycle preserves opaque timing until defaults clear it");
}

#[cfg(feature = "client-wowforever")]
#[test]
fn duration_core_secret_tainted_queries_and_mutations_reject_atomically() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(SECRET_TAINTED_QUERIES_LUA)
        .expect("tainted callers cannot disclose or mutate secret duration timing");
}

#[cfg(feature = "client-wowforever")]
#[test]
fn duration_core_secret_invalid_arguments_leave_all_slots_unchanged() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local d = C_DurationUtil.CreateDuration()
        d:SetTimeFromStart(secretwrap(20,30,2))
        local invalid = newproxy(true)
        for _, mutate in ipairs({
            function() d:SetTimeFromStart(invalid, 2) end,
            function() d:SetTimeFromEnd(secretwrap(40, -1, 1)) end,
            -- A negative rate: simulator policy, native UNKNOWN.
            function() d:SetTimeFromStart(secretwrap(10, 20, -1)) end,
            function() d:SetTimeFromStart(secretwrap(10, 20, math.huge)) end,
            function() d:SetTimeFromEnd(secretwrap(0/0, 2, 1)) end,
            function() d:SetTimeSpan(secretwrap(5,4)) end,
            function() d:SetTimeFromStart(10,20,invalid) end,
        }) do
            assert(not pcall(mutate))
            assert(d:HasSecretValues())
            assert(d:GetStartTime() == 20 and d:GetTotalDuration() == 30 and d:GetModRate() == 2)
        end
        local plain = C_DurationUtil.CreateDuration()
        plain:SetTimeFromStart(1,2)
        assert(not pcall(plain.SetTimeFromStart, plain, secretwrap(3), -1))
        assert(not plain:HasSecretValues() and plain:GetStartTime() == 1)
        plain:SetTimeSpan(secretwrap(10,20))
        assert(plain:HasSecretValues() and plain:GetTotalDuration() == 10)
    "#,
    )
    .expect("invalid secret duration inputs preserve timing and secrecy atomically");
}

fn seed_zero_span_epoch_expectations(env: &WowLuaEnv) {
    let fully_elapsed = cfg!(feature = "retail-12-0-5");
    // Answer 222 A2: a zero total has elapsed fraction 1 on Retail, PTR, Forever and Mists.
    let elapsed_percent = !cfg!(any(
        feature = "client-wrath",
        feature = "client-era",
        feature = "client-anniversary"
    ));
    env.exec(&format!(
        "zeroFullyElapsed = {fully_elapsed}; zeroElapsedPercent = {}",
        u8::from(elapsed_percent)
    ))
    .expect("configure epoch-specific zero-span assertions");
}

// Fraction, zero-span, and validation expectations are simulator policies, not native proof.
#[test]
fn duration_percent_tracks_clock_boundaries_and_rewind() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local clock = C_DurationUtil.CreateManualClock(5)
        local d = C_DurationUtil.CreateDuration()
        d:SetClock(clock)
        d:SetTimeFromStart(10, 20, 2)
        local real = Enum.DurationTimeModifier.RealTime
        local base = Enum.DurationTimeModifier.BaseTime
        -- time, RealTime elapsed and remaining fraction, BaseTime elapsed and remaining fraction.
        for _, sample in ipairs({
            {5, 0, 1, 0, 1}, {10, 0, 1, 0, 1}, {12.5, 0.125, 0.875, 0.25, 0.75},
            {15, 0.25, 0.75, 0.5, 0.5}, {20, 0.5, 0.5, 1, 0}, {25, 0.75, 0.25, 1, 0},
            {30, 1, 0, 1, 0}, {12.5, 0.125, 0.875, 0.25, 0.75},
        }) do
            clock:SetTime(sample[1])
            local function fractions(modifier, column)
                local elapsed = d:GetElapsedPercent(modifier)
                local remaining = d:GetRemainingPercent(modifier)
                assert(type(elapsed) == 'number' and elapsed == sample[column], 'elapsed fraction')
                assert(type(remaining) == 'number' and remaining == sample[column + 1],
                    'remaining fraction')
            end
            fractions(nil, 2)
            fractions(real, 2)
            fractions(base, 4)
            assert(d:GetStartTime() == 10 and d:GetEndTime() == 30 and d:GetEndTime(base) == 20)
            assert(d:GetModRate() == 2 and d:GetClock() == clock)
            assert(d:GetClockTime() == sample[1])
            assert(d:GetTotalDuration() == 20 and d:GetTotalDuration(base) == 10)
            assert(d:GetElapsedDuration() == sample[2] * 20)
            assert(d:GetRemainingDuration() == sample[3] * 20)
            assert(d:GetElapsedDuration(base) == sample[4] * 10)
            assert(d:GetRemainingDuration(base) == sample[5] * 10)
            assert(not d:IsZero())
            assert(d:HasStarted() == (sample[1] >= 10))
            assert(d:HasExpired() == (sample[1] >= 30))
            assert(d:IsActive() == (sample[1] >= 10 and sample[1] < 30))
        end
    "#,
    )
    .expect("duration fractions follow the clock without changing configured timing");
}

#[test]
fn duration_percent_zero_spans_follow_epoch_elapsed_policy() {
    let env = WowLuaEnv::new().unwrap();
    seed_zero_span_epoch_expectations(&env);
    env.exec(r#"
        local d = C_DurationUtil.CreateDuration()
        local clock = C_DurationUtil.CreateManualClock(15)
        local function zero()
            assert(d:GetElapsedPercent() == zeroElapsedPercent and d:GetRemainingPercent() == 0)
            assert(d:GetElapsedPercent(nil) == zeroElapsedPercent and d:GetRemainingPercent(nil) == 0)
            for _, modifier in ipairs({Enum.DurationTimeModifier.RealTime, Enum.DurationTimeModifier.BaseTime}) do
                assert(d:GetElapsedPercent(modifier) == zeroElapsedPercent)
                assert(d:GetRemainingPercent(modifier) == 0)
            end
            assert(d:IsZero() and d:GetTotalDuration() == 0)
            assert(d:GetElapsedDuration() == 0 and d:GetRemainingDuration() == 0)
        end
        zero()
        d:SetClock(clock)
        d:SetTimeFromStart(10, 20, 2)
        d:Reset()
        zero()
        assert(d:GetClock() == clock and d:GetModRate() == 1)
        assert(d:GetStartTime() == 0 and d:GetEndTime() == 0)
        d:SetTimeFromStart(10, 0, 2)
        zero()
        assert(d:GetClock() == clock and d:GetModRate() == 2)
        assert(d:GetStartTime() == 10 and d:GetEndTime() == 10)
    "#).expect("zero spans follow epoch elapsed policy with zero remaining fraction");
}

#[test]
fn duration_percent_rejects_unknown_modifier_without_mutation() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local clock = C_DurationUtil.CreateManualClock(15)
        local d = C_DurationUtil.CreateDuration()
        d:SetClock(clock)
        d:SetTimeFromStart(10, 20, 2)
        for _, method in ipairs({'GetElapsedPercent', 'GetRemainingPercent'}) do
            assert(not pcall(d[method], d, 2), method .. ' must reject unknown modifier')
            assert(d:GetClock() == clock and d:GetClockTime() == 15)
            assert(d:GetStartTime() == 10 and d:GetEndTime() == 30)
            assert(d:GetModRate() == 2 and d:GetTotalDuration() == 20)
            assert(d:GetElapsedDuration() == 5 and d:GetRemainingDuration() == 15)
        end
    "#,
    )
    .expect("invalid percent modifiers reject without changing duration state");
}

#[test]
fn duration_percent_rejects_invalid_bound_clock_without_mutation() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        -- Deliberately malformed generic clock, not a writable manual-clock instance.
        local clock = {time=15, SetTime=function(self, time) self.time=time end}
        local d = C_DurationUtil.CreateDuration()
        d:SetClock(clock)
        d:SetTimeFromStart(10, 20, 2)
        local function reject(time)
            clock.time = time
            for _, method in ipairs({'GetElapsedPercent', 'GetRemainingPercent'}) do
                assert(not pcall(d[method], d), method .. ' must reject invalid clock')
                assert(d:GetClock() == clock)
                assert(d:GetStartTime() == 10 and d:GetEndTime() == 30)
                assert(d:GetModRate() == 2 and d:GetTotalDuration() == 20)
                if type(time) == 'number' and time ~= time then
                    assert(clock.time ~= clock.time)
                else
                    assert(clock.time == time)
                end
            end
            clock:SetTime(15)
            assert(d:GetElapsedDuration() == 5 and d:GetRemainingDuration() == 15)
        end
        reject(nil)
        for _, time in ipairs({'15', false, {}, math.huge, -math.huge, 0/0}) do
            reject(time)
        end
    "#,
    )
    .expect("malformed and nonfinite clocks reject without changing timing or binding");
}

#[test]
fn duration_core_manual_progress_rate_and_rewind() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local clock = C_DurationUtil.CreateManualClock(8)
        local d = C_DurationUtil.CreateDuration()
        d:SetClock(clock)
        d:SetTimeFromStart(10, 20, 2)
        local base = Enum.DurationTimeModifier.BaseTime
        assert(d:GetStartTime() == 10 and d:GetEndTime() == 30)
        assert(d:GetEndTime(base) == 20 and d:GetModRate() == 2)
        assert(d:GetTotalDuration() == 20 and d:GetTotalDuration(base) == 10)
        assert(d:GetElapsedDuration() == 0 and d:GetRemainingDuration() == 20)
        assert(not d:IsZero() and not d:HasStarted())
        clock:SetTime(15)
        assert(d:GetClock() == clock and d:GetClockTime() == 15)
        assert(d:GetElapsedDuration() == 5 and d:GetElapsedDuration(base) == 5)
        assert(d:GetRemainingDuration() == 15 and d:GetRemainingDuration(base) == 5)
        assert(d:HasStarted() and d:IsActive() and not d:HasExpired())
        clock:AdvanceTime(15)
        assert(d:GetElapsedDuration() == 20 and d:GetRemainingDuration() == 0)
        assert(d:HasExpired() and not d:IsActive() and not d:IsZero())
        clock:RewindTime(10)
        assert(d:GetRemainingDuration() == 10 and d:IsActive())
    "#,
    )
    .unwrap();
}

#[test]
fn duration_core_end_span_reset_and_validation() {
    let env = WowLuaEnv::new().unwrap();
    seed_zero_span_epoch_expectations(&env);
    env.exec(
        r#"
        local d = C_DurationUtil.CreateDuration()
        local c = C_DurationUtil.CreateManualClock(12)
        d:SetClock(c)
        d:SetTimeFromEnd(20, 20, 2)
        assert(d:GetStartTime() == 0 and d:GetEndTime() == 20)
        assert(d:GetStartTime(Enum.DurationTimeModifier.BaseTime) == 10)
        assert(d:GetRemainingDuration() == 8)
        d:SetTimeSpan(10, 30)
        assert(d:GetModRate() == 1 and d:GetTotalDuration() == 20)
        assert(d:GetElapsedDuration() == 2)
        for _, mutate in ipairs({
            function() d:SetTimeFromStart(1, -1) end,
            -- A negative rate: simulator policy, native UNKNOWN.
            function() d:SetTimeFromEnd(1, 4, -1) end,
            function() d:SetTimeSpan(5, 4) end,
            function() d:SetTimeFromStart(0/0, 1) end,
            function() d:SetTimeFromStart(0, math.huge) end,
        }) do
            assert(not pcall(mutate))
            assert(d:GetStartTime() == 10 and d:GetEndTime() == 30)
        end
        d:Reset()
        assert(d:IsZero() and d:GetTotalDuration() == 0 and d:GetModRate() == 1)
        assert(d:GetStartTime() == 0 and d:GetEndTime() == 0)
        assert(d:GetClock() == c and d:GetClockTime() == 12)
        assert(not d:HasStarted() and d:HasExpired() == zeroFullyElapsed and not d:IsActive())
        d:SetTimeFromStart(10, 0)
        assert(d:IsZero() and d:GetRemainingDuration() == 0 and not d:IsActive())
        d:SetToDefaults()
        assert(d:GetClock() == nil and d:IsZero())
    "#,
    )
    .unwrap();
}

#[test]
fn duration_core_set_to_defaults_clears_configured_timing_and_clock() {
    let env = WowLuaEnv::new().unwrap();
    seed_zero_span_epoch_expectations(&env);
    env.exec(
        r#"
        local clock = C_DurationUtil.CreateManualClock(15)
        local d = C_DurationUtil.CreateDuration()
        d:SetClock(clock)
        d:SetTimeFromStart(10, 20, 2)
        assert(d:GetStartTime() == 10 and d:GetEndTime() == 30)
        assert(d:GetTotalDuration() == 20 and d:GetModRate() == 2)
        assert(d:GetClock() == clock)

        d:SetToDefaults()

        assert(d:GetStartTime() == 0 and d:GetEndTime() == 0)
        assert(d:GetTotalDuration() == 0 and d:GetModRate() == 1)
        assert(d:GetClock() == nil and d:IsZero())
        assert(not d:HasStarted() and d:HasExpired() == zeroFullyElapsed and not d:IsActive())
        assert(d:GetElapsedPercent() == zeroElapsedPercent and d:GetRemainingPercent() == 0)
    "#,
    )
    .expect("SetToDefaults clears configured timing, rate, and clock binding");
}

#[test]
fn duration_core_default_clock_and_instances() {
    let env = WowLuaEnv::new().unwrap();
    env.state().borrow_mut().start_time =
        std::time::Instant::now() - std::time::Duration::from_secs(40);
    env.exec(
        r#"
        local before = GetTime()
        local d = C_DurationUtil.CreateDuration()
        assert(type(d) == 'userdata' and getmetatable(d) == false)
        d:SetTimeFromStart(30, 30)
        local now = d:GetClockTime()
        assert(before >= 40 and now >= before)
        assert(d:GetElapsedDuration() >= 10 and d:GetRemainingDuration() <= 20)
        local other = C_DurationUtil.CreateDuration()
        assert(other:IsZero() and other:GetTotalDuration() == 0)
        local clock = C_DurationUtil.CreateManualClock(35)
        d:SetClock(clock)
        assert(d:GetElapsedDuration() == 5)
        d:SetClock(nil)
        assert(d:GetElapsedDuration() >= 10)
    "#,
    )
    .unwrap();
}

#[test]
fn duration_copy_preserves_timing_and_returns_one_independent_object() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local source = C_DurationUtil.CreateDuration()
        source:SetTimeFromStart(10, 20, 2)
        local function check_return(...)
            assert(select('#', ...) == 1, 'Copy must return exactly one value')
            return ...
        end
        local copy = check_return(source:Copy())
        assert(type(copy) == 'userdata' and copy ~= source and not rawequal(copy, source))
        assert(copy:GetStartTime() == 10 and copy:GetEndTime() == 30, 'Copy timing')
        assert(copy:GetModRate() == 2 and copy:GetTotalDuration() == 20)
        assert(copy:GetTotalDuration(Enum.DurationTimeModifier.BaseTime) == 10)
        source:SetTimeFromStart(30, 12, 3)
        assert(copy:GetStartTime() == 10 and copy:GetEndTime() == 30)
        assert(copy:GetModRate() == 2 and copy:GetTotalDuration() == 20)
        copy:SetTimeFromStart(50, 24, 4)
        assert(source:GetStartTime() == 30 and source:GetEndTime() == 42)
        assert(source:GetModRate() == 3 and source:GetTotalDuration() == 12)
        assert(source:GetTotalDuration(Enum.DurationTimeModifier.BaseTime) == 4)
        assert(copy:GetStartTime() == 50 and copy:GetEndTime() == 74)
        "#,
    )
    .expect("Copy preserves configured timing without sharing mutable duration state");
}

#[test]
fn duration_copy_assign_preserves_receiver_identity_and_independent_timing() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local source = C_DurationUtil.CreateDuration()
        source:SetTimeFromStart(10, 20, 2)
        local target = C_DurationUtil.CreateDuration()
        target:SetTimeFromStart(40, 9, 3)
        -- Receiver identity/custom-field retention is simulator policy, not native evidence.
        local identity, marker = target, {}
        target.marker = marker
        source.marker = 'source marker'
        assert(select('#', target:Assign(source)) == 0, 'Assign returns no values')
        assert(rawequal(target, identity) and target.marker == marker)
        assert(target:GetStartTime() == 10 and target:GetEndTime() == 30, 'Assign timing')
        assert(target:GetModRate() == 2 and target:GetTotalDuration() == 20)
        assert(target:GetTotalDuration(Enum.DurationTimeModifier.BaseTime) == 10)
        source:SetTimeFromStart(30, 12, 3)
        assert(target:GetStartTime() == 10 and target:GetEndTime() == 30)
        assert(target:GetModRate() == 2 and target:GetTotalDuration() == 20)
        target:SetTimeFromStart(50, 24, 4)
        assert(source:GetStartTime() == 30 and source:GetEndTime() == 42)
        assert(source:GetModRate() == 3 and source:GetTotalDuration() == 12)
        assert(source:GetTotalDuration(Enum.DurationTimeModifier.BaseTime) == 4)
        assert(target:GetStartTime() == 50 and target:GetEndTime() == 74)
        assert(rawequal(target, identity) and target.marker == marker)
        "#,
    )
    .expect("Assign updates timing while preserving receiver identity and custom fields");
}

#[test]
fn duration_copy_assign_self_keeps_state_and_returns_nothing() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local duration = C_DurationUtil.CreateDuration()
        local clock = C_DurationUtil.CreateManualClock(15)
        duration:SetTimeFromStart(10, 20, 2)
        duration:SetClock(clock)
        -- Clock/custom-field retention is simulator policy, not native evidence.
        local marker = {}
        duration.marker = marker
        assert(select('#', duration:Assign(duration)) == 0)
        assert(duration:GetStartTime() == 10 and duration:GetEndTime() == 30)
        assert(duration:GetModRate() == 2 and duration:GetTotalDuration() == 20)
        assert(duration:GetTotalDuration(Enum.DurationTimeModifier.BaseTime) == 10)
        assert(duration:GetClock() == clock and duration:GetClockTime() == 15)
        assert(duration:GetElapsedDuration() == 5 and duration:GetRemainingDuration() == 15)
        assert(duration.marker == marker)
        "#,
    )
    .expect("self-assignment preserves duration state and returns no values");
}

#[test]
fn duration_copy_shares_clock_reference_but_rebinds_independently() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        -- Clock reference copying (not cloning) is simulator policy, not native evidence.
        local clock = C_DurationUtil.CreateManualClock(12)
        local source = C_DurationUtil.CreateDuration()
        source:SetTimeFromStart(10, 20, 2)
        source:SetClock(clock)
        local copy = source:Copy()
        assert(copy:GetClock() == clock, 'Copy must retain the clock reference')
        assert(copy:GetElapsedDuration() == 2 and source:GetElapsedDuration() == 2)
        clock:AdvanceTime(3)
        assert(copy:GetClockTime() == 15 and source:GetClockTime() == 15)
        assert(copy:GetRemainingDuration() == 15 and source:GetRemainingDuration() == 15)
        local replacement = C_DurationUtil.CreateManualClock(18)
        copy:SetClock(replacement)
        clock:AdvanceTime(1)
        assert(copy:GetClock() == replacement and source:GetClock() == clock)
        assert(copy:GetElapsedDuration() == 8 and source:GetElapsedDuration() == 6)
        "#,
    )
    .expect("Copy shares the clock object but not its binding slot");
}

#[test]
fn duration_copy_assign_shares_clock_reference_but_rebinds_independently() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        -- Clock reference copying (not cloning) is simulator policy, not native evidence.
        local clock = C_DurationUtil.CreateManualClock(12)
        local source = C_DurationUtil.CreateDuration()
        source:SetTimeFromStart(10, 20, 2)
        source:SetClock(clock)
        local target = C_DurationUtil.CreateDuration()
        target:SetClock(C_DurationUtil.CreateManualClock(99))
        target:Assign(source)
        assert(target:GetClock() == clock, 'Assign must replace the clock reference')
        assert(target:GetElapsedDuration() == 2 and source:GetElapsedDuration() == 2)
        clock:AdvanceTime(3)
        assert(target:GetClockTime() == 15 and source:GetClockTime() == 15)
        assert(target:GetRemainingDuration() == 15 and source:GetRemainingDuration() == 15)
        local replacement = C_DurationUtil.CreateManualClock(18)
        source:SetClock(replacement)
        clock:AdvanceTime(1)
        assert(source:GetClock() == replacement and target:GetClock() == clock)
        assert(source:GetElapsedDuration() == 8 and target:GetElapsedDuration() == 6)
        "#,
    )
    .expect("Assign shares the clock object but leaves bindings independently mutable");
}

#[test]
fn duration_copy_assign_unbound_source_clears_target_clock() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        -- Clearing the previous clock binding is simulator policy, not native evidence.
        local source = C_DurationUtil.CreateDuration()
        source:SetTimeFromStart(10, 20, 2)
        local target = C_DurationUtil.CreateDuration()
        target:SetClock(C_DurationUtil.CreateManualClock(15))
        assert(source:GetClock() == nil and target:GetClock() ~= nil)
        target:Assign(source)
        assert(target:GetClock() == nil, 'unbound source must clear target clock')
        assert(target:GetStartTime() == 10 and target:GetEndTime() == 30)
        assert(target:GetModRate() == 2 and target:GetTotalDuration() == 20)
        assert(target:GetTotalDuration(Enum.DurationTimeModifier.BaseTime) == 10)
        "#,
    )
    .expect("Assign replaces a bound receiver with the source's unbound clock state");
}

#[test]
fn duration_copy_assign_rejects_missing_or_wrong_source_without_mutation() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local target = C_DurationUtil.CreateDuration()
        local clock = C_DurationUtil.CreateManualClock(15)
        target:SetTimeFromStart(10, 20, 2)
        target:SetClock(clock)
        -- Identity/custom-field and clock preservation are simulator policy.
        local identity, marker = target, {}
        target.marker = marker
        local invalidCalls = {
            function() target:Assign() end,
            function() target:Assign(nil) end,
            function() target:Assign({}) end,
            function() target:Assign({startTime = 10, duration = 20, modRate = 2}) end,
            function() target:Assign(clock) end,
            function() target:Assign(false) end,
            function() target:Assign(10) end,
            function() target:Assign('duration') end,
        }
        for index, call in ipairs(invalidCalls) do
            local ok = pcall(call)
            assert(not ok, 'Assign must reject invalid source case ' .. index)
            assert(rawequal(target, identity) and target.marker == marker)
            assert(target:GetStartTime() == 10 and target:GetEndTime() == 30)
            assert(target:GetModRate() == 2 and target:GetTotalDuration() == 20)
            assert(target:GetTotalDuration(Enum.DurationTimeModifier.BaseTime) == 10)
            assert(target:GetClock() == clock and target:GetClockTime() == 15)
            assert(target:GetElapsedDuration() == 5 and target:GetRemainingDuration() == 15)
        end
        "#,
    )
    .expect("Assign requires a duration source and leaves the receiver unchanged on error");
}

// These assertions exercise existing simulator clock, modifier, and curve policies.
// Native interpolation/extrapolation, coercion/errors, and secret behavior are unproven.
fn duration_curve_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        clock = C_DurationUtil.CreateManualClock(15)
        duration = C_DurationUtil.CreateDuration()
        duration:SetTimeFromStart(10, 10, 2)
        duration:SetClock(clock)
        secondsCurve = C_CurveUtil.CreateCurve()
        secondsCurve:AddPoint(0, 100)
        secondsCurve:AddPoint(20, 300)
        percentCurve = C_CurveUtil.CreateCurve()
        percentCurve:AddPoint(0, 2)
        percentCurve:AddPoint(1, 6)
        methods = {
            {'EvaluateElapsedDuration', secondsCurve},
            {'EvaluateRemainingDuration', secondsCurve},
            {'EvaluateElapsedPercent', percentCurve},
            {'EvaluateRemainingPercent', percentCurve},
        }
        function AssertDurationCurveState()
            assert(duration:GetStartTime() == 10 and duration:GetEndTime() == 20)
            assert(duration:GetModRate() == 2 and duration:GetClock() == clock)
            assert(secondsCurve:GetPointCount() == 2 and percentCurve:GetPointCount() == 2)
            assert(secondsCurve:Evaluate(0) == 100 and secondsCurve:Evaluate(20) == 300)
            assert(percentCurve:Evaluate(0) == 2 and percentCurve:Evaluate(1) == 6)
        end
        function AssertDurationCurveSamples(method, curve, realValues, baseValues)
            local samples = {5, 10, 12.5, 15, 20, 25, 12.5}
            for index, time in ipairs(samples) do
                clock:SetTime(time)
                local function check(expected, ...)
                    local actual = duration[method](duration, curve, ...)
                    assert(type(actual) == 'number' and actual == expected,
                        method .. ' at ' .. time .. ': expected ' .. expected .. ', got ' .. tostring(actual))
                end
                check(realValues[index])
                check(realValues[index], nil)
                check(realValues[index], Enum.DurationTimeModifier.RealTime)
                check(baseValues[index], Enum.DurationTimeModifier.BaseTime)
                AssertDurationCurveState()
                assert(clock:GetTime() == time)
            end
        end
        function AssertDurationCurveColor(value, r, g, b, a)
            assert(type(value) == 'table' and type(value.r) == 'number',
                'duration color evaluation must return a ColorMixin result')
            local vr, vg, vb, va = value.r, value.g, value.b, value.a
            assert(vr == r and vg == g and vb == b and va == a, 'unexpected evaluated RGBA')
        end
        function NewDurationColorCurve(maximum)
            local curve = C_CurveUtil.CreateColorCurve()
            curve:AddPoint(0, { r = 0, g = 0, b = 1, a = 0.5 })
            curve:AddPoint(maximum, { r = 1, g = 0.5, b = 0, a = 1 })
            return curve
        end
        "#,
    )
    .expect("real duration and curve fixtures should initialize");
    env
}

#[test]
fn duration_curve_elapsed_seconds_follow_clock_and_modifiers() {
    duration_curve_env()
        .exec(
            r#"
        AssertDurationCurveSamples('EvaluateElapsedDuration', secondsCurve,
            {100, 100, 125, 150, 200, 200, 125},
            {100, 100, 125, 150, 150, 150, 125})
    "#,
        )
        .expect("elapsed seconds use 100 + 10 * seconds across clock boundaries and rewind");
}

#[test]
fn duration_curve_remaining_seconds_follow_clock_and_modifiers() {
    duration_curve_env()
        .exec(
            r#"
        AssertDurationCurveSamples('EvaluateRemainingDuration', secondsCurve,
            {200, 200, 175, 150, 100, 100, 175},
            {150, 150, 125, 100, 100, 100, 125})
    "#,
        )
        .expect("remaining seconds use 100 + 10 * seconds across clock boundaries and rewind");
}

#[test]
fn duration_curve_total_seconds_ignore_clock_position() {
    duration_curve_env()
        .exec(
            r#"
        AssertDurationCurveSamples('EvaluateTotalDuration', secondsCurve,
            {200, 200, 200, 200, 200, 200, 200},
            {150, 150, 150, 150, 150, 150, 150})
    "#,
        )
        .expect("total seconds evaluate the full span against the curve at every clock time");
}

#[test]
fn duration_curve_elapsed_percent_follows_modifier() {
    duration_curve_env()
        .exec(
            r#"
        AssertDurationCurveSamples('EvaluateElapsedPercent', percentCurve,
            {2, 2, 3, 4, 6, 6, 3}, {2, 2, 4, 6, 6, 6, 4})
    "#,
        )
        .expect("elapsed percentages use 2 + 4 * fraction of the span each modifier reads");
}

#[test]
fn duration_curve_remaining_percent_follows_modifier() {
    duration_curve_env()
        .exec(
            r#"
        AssertDurationCurveSamples('EvaluateRemainingPercent', percentCurve,
            {6, 6, 5, 4, 2, 2, 5}, {6, 6, 4, 2, 2, 2, 4})
    "#,
        )
        .expect("remaining percentages use 2 + 4 * fraction of the span each modifier reads");
}

#[test]
fn duration_curve_color_results_preserve_rgba_for_all_four_queries() {
    duration_curve_env()
        .exec(
            r#"
        local seconds = NewDurationColorCurve(10)
        local percent = NewDurationColorCurve(1)
        for index, entry in ipairs(methods) do
            local curve = index <= 2 and seconds or percent
            local evaluate = duration[entry[1]]
            AssertDurationCurveColor(evaluate(duration, curve), 0.5, 0.25, 0.5, 0.75)
            AssertDurationCurveColor(evaluate(duration, curve, nil), 0.5, 0.25, 0.5, 0.75)
            AssertDurationCurveColor(evaluate(duration, curve, Enum.DurationTimeModifier.RealTime),
                0.5, 0.25, 0.5, 0.75)
            local base = evaluate(duration, curve, Enum.DurationTimeModifier.BaseTime)
            -- At time 15 the BaseTime span [10,15) is over: remaining 0, elapsed 5.
            if index == 1 then
                AssertDurationCurveColor(base, 0.5, 0.25, 0.5, 0.75)
            elseif index == 3 then
                AssertDurationCurveColor(base, 1, 0.5, 0, 1)
            else
                AssertDurationCurveColor(base, 0, 0, 1, 0.5)
            end
        end
        AssertDurationCurveState()
    "#,
        )
        .expect(
            "duration evaluation preserves real color curve results rather than returning numbers",
        );
}

#[test]
fn duration_curve_live_point_reconfiguration_changes_all_queries() {
    duration_curve_env()
        .exec(
            r#"
        for index, entry in ipairs(methods) do
            local scalar = C_CurveUtil.CreateCurve()
            local maximum = index <= 2 and 10 or 1
            scalar:AddPoint(0, 10)
            scalar:AddPoint(maximum, 30)
            local evaluate = duration[entry[1]]
            assert(evaluate(duration, scalar) == 20, entry[1] .. ' initial scalar')
            scalar:ClearPoints()
            scalar:AddPoint(0, 50)
            scalar:AddPoint(maximum, 90)
            assert(evaluate(duration, scalar) == 70, entry[1] .. ' changed scalar')
            local color = NewDurationColorCurve(maximum)
            AssertDurationCurveColor(evaluate(duration, color), 0.5, 0.25, 0.5, 0.75)
            color:ClearPoints()
            color:AddPoint(0, { r = 1, g = 1, b = 0, a = 0 })
            color:AddPoint(maximum, { r = 0, g = 0, b = 1, a = 0.5 })
            AssertDurationCurveColor(evaluate(duration, color), 0.5, 0.5, 0.5, 0.25)
        end
        AssertDurationCurveState()
    "#,
        )
        .expect("each duration query evaluates the live scalar or color curve points");
}

#[test]
fn duration_curve_invalid_modifiers_preserve_duration_and_curve_state() {
    duration_curve_env()
        .exec(
            r#"
        for _, entry in ipairs(methods) do
            assert(not pcall(duration[entry[1]], duration, entry[2], 2),
                entry[1] .. ' must reject modifier 2')
            AssertDurationCurveState()
            assert(clock:GetTime() == 15)
        end
    "#,
        )
        .expect("invalid modifiers fail without changing duration state or curve points");
}

#[test]
fn duration_curve_invalid_bound_clock_preserves_duration_and_curve_state() {
    duration_curve_env()
        .exec(
            r#"
        -- Keep the invalid-clock query boundary without mutating host-owned manual state.
        clock = {time=15}
        duration:SetClock(clock)
        for _, badTime in ipairs({math.huge, 'not a time'}) do
            clock.time = badTime
            for _, entry in ipairs(methods) do
                assert(not pcall(duration[entry[1]], duration, entry[2]),
                    entry[1] .. ' must reject an invalid bound clock')
                AssertDurationCurveState()
                assert(clock.time == badTime, 'evaluation must not repair the clock')
            end
        end
    "#,
        )
        .expect("invalid clock values propagate errors without changing configured state");
}

#[test]
fn duration_curve_missing_and_wrong_curves_are_rejected_without_mutation() {
    duration_curve_env()
        .exec(
            r#"
        local fakeCalled = false
        local fake = {Evaluate = function() fakeCalled = true; return 999 end}
        local wrong = {{}, fake, clock, duration, false, 12, 'curve'}
        for _, entry in ipairs(methods) do
            local evaluate = duration[entry[1]]
            assert(not pcall(evaluate, duration), entry[1] .. ' missing curve')
            AssertDurationCurveState()
            assert(not pcall(evaluate, duration, nil), entry[1] .. ' nil curve')
            AssertDurationCurveState()
            for _, curve in ipairs(wrong) do
                assert(not pcall(evaluate, duration, curve), entry[1] .. ' wrong curve')
                AssertDurationCurveState()
                assert(clock:GetTime() == 15 and not fakeCalled)
            end
        end
    "#,
        )
        .expect("only genuine curve objects are accepted; fake Evaluate tables are not invoked");
}

#[test]
fn duration_curve_unsupported_color_interpolation_propagates_evaluator_error() {
    duration_curve_env().exec(r#"
        local curve = NewDurationColorCurve(10)
        curve:SetType(99)
        local expected = 'Color curve interpolation type is not modeled'
        local ok, directError = pcall(curve.Evaluate, curve, 5)
        assert(not ok and tostring(directError):find(expected, 1, true),
            'fixture must exercise an unsupported color curve mode')
        for _, entry in ipairs(methods) do
            local succeeded, message = pcall(duration[entry[1]], duration, curve)
            assert(not succeeded, entry[1] .. ' must propagate the curve error')
            assert(tostring(message):find(expected, 1, true), 'original evaluator error must survive')
            AssertDurationCurveState()
            assert(clock:GetTime() == 15 and curve:GetPointCount() == 2)
        end
        curve:SetType(Enum.LuaCurveType.Linear)
        AssertDurationCurveColor(curve:Evaluate(0), 0, 0, 1, 0.5)
        AssertDurationCurveColor(curve:Evaluate(10), 1, 0.5, 0, 1)
    "#).expect("unsupported color interpolation errors are not replaced by zero fallback results");
}

// Native numbers of clean-room answer 222 A2: start = now, 20 s, rate 2, read at now + 5.
#[test]
fn duration_rate_divides_only_base_time_reads() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local now = 100
        local clock = C_DurationUtil.CreateManualClock(now)
        local d = C_DurationUtil.CreateDuration()
        d:SetClock(clock)
        d:SetTimeFromStart(now, 20, 2)
        clock:SetTime(now + 5)
        local real = Enum.DurationTimeModifier.RealTime
        local base = Enum.DurationTimeModifier.BaseTime
        for _, row in ipairs({
            {'GetTotalDuration', 20, 10}, {'GetStartTime', now, now},
            {'GetEndTime', now + 20, now + 10}, {'GetRemainingDuration', 15, 5},
            {'GetElapsedDuration', 5, 5}, {'GetElapsedPercent', 0.25, 0.5},
            {'GetRemainingPercent', 0.75, 0.5},
        }) do
            local name = row[1]
            assert(d[name](d) == row[2], name .. ' default')
            assert(d[name](d, real) == row[2], name .. ' RealTime')
            assert(d[name](d, base) == row[3], name .. ' BaseTime')
        end
        assert(d:GetModRate() == 2)
    "#,
    )
    .expect("RealTime ignores the rate and BaseTime divides the duration by it");
}

#[test]
fn duration_end_set_object_derives_each_start_from_its_end() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local now = 100
        local clock = C_DurationUtil.CreateManualClock(now + 5)
        local d = C_DurationUtil.CreateDuration()
        d:SetClock(clock)
        d:SetTimeFromEnd(now + 20, 20, 2)
        local base = Enum.DurationTimeModifier.BaseTime
        assert(d:GetStartTime() == now and d:GetEndTime() == now + 20)
        assert(d:GetStartTime(base) == now + 10 and d:GetEndTime(base) == now + 20)
        assert(d:GetTotalDuration() == 20 and d:GetTotalDuration(base) == 10)
        assert(d:GetRemainingDuration() == 15 and d:GetRemainingDuration(base) == 10)
        assert(d:GetElapsedDuration() == 5 and d:GetElapsedDuration(base) == 0)
    "#,
    )
    .expect("an end-set object keeps its end for both modifiers");
}

// Answer 223: end 10 and duration 30 at time 5.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn duration_end_set_object_keeps_its_end_when_the_start_is_limited() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local clock = C_DurationUtil.CreateManualClock(5)
        local d = C_DurationUtil.CreateDuration()
        d:SetClock(clock)
        d:SetTimeFromEnd(10, 30, 1)
        assert(d:GetStartTime() == 0 and d:GetEndTime() == 10 and d:GetTotalDuration() == 30)
        assert(d:GetRemainingDuration() == 5 and d:GetElapsedDuration() == 25)
        assert(d:HasStarted() and d:IsActive() and not d:HasExpired())
        clock:SetTime(10)
        assert(d:GetRemainingDuration() == 0 and d:GetElapsedPercent() == 1)
        assert(d:HasStarted() and not d:IsActive() and d:HasExpired())
    "#,
    )
    .expect("the start limit does not move the end");
}

#[test]
fn duration_predicates_use_the_span_of_their_modifier() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local base = Enum.DurationTimeModifier.BaseTime
        local d = C_DurationUtil.CreateDuration()
        d:SetClock(C_DurationUtil.CreateManualClock(125))
        d:SetTimeFromStart(110, 20, 2)
        assert(d:IsActive() and not d:HasExpired())
        assert(not d:IsActive(base) and d:HasExpired(base))
        d:SetTimeFromEnd(130, 20, 4)
        assert(d:HasStarted() and d:HasStarted(base))
        d:SetTimeFromEnd(132, 20, 4)
        assert(d:HasStarted() and not d:HasStarted(base))
        assert(d:IsActive() and not d:IsActive(base))
    "#,
    )
    .expect("each predicate takes its own modifier");
}

// Answer 222 A2: Retail, PTR and Forever stop the start of an end-set object at 0; Mists does
// not. The other Classic clients following Mists is inferred.
#[test]
fn duration_end_set_start_stops_at_zero_by_client() {
    let env = WowLuaEnv::new().unwrap();
    let clamps = cfg!(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ));
    let start = if clamps { 0 } else { -10 };
    env.exec(&format!(
        r#"
        local d = C_DurationUtil.CreateDuration()
        d:SetTimeFromEnd(30, 40, 2)
        assert(d:GetStartTime() == {start} and d:GetEndTime() == 30)
        assert(d:GetTotalDuration() == 40)
        assert(d:GetStartTime(Enum.DurationTimeModifier.BaseTime) == 10)
    "#
    ))
    .expect("the client limit of an end-set start");
}

#[test]
fn duration_rate_zero_is_stored_and_counts_as_one() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local d = C_DurationUtil.CreateDuration()
        d:SetClock(C_DurationUtil.CreateManualClock(15))
        d:SetTimeFromStart(10, 20, 0)
        assert(d:GetModRate() == 0)
        for _, modifier in ipairs({0, 1}) do
            assert(d:GetTotalDuration(modifier) == 20 and d:GetEndTime(modifier) == 30)
            assert(d:GetElapsedDuration(modifier) == 5 and d:GetRemainingDuration(modifier) == 15)
            assert(d:GetElapsedPercent(modifier) == 0.25)
        end
    "#,
    )
    .expect("a stored rate of 0 does not scale any time");
}
