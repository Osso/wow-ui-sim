//! Functions with `SecretReturns`: `docs/specs/secret-returns.md`.
#![cfg(unit_secrecy_api)]

use wow_ui_sim::lua_api::WowLuaEnv;

fn run(script: &str) {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        function AsAddon(body)
            debug.setobjecttaint(body, 'HealthAddon')
            return select(2, assert(securecall(pcall, body)))
        end
        "#,
    )
    .unwrap();
    env.exec(script).unwrap();
}

#[test]
fn an_addon_gets_secret_health_and_secure_code_the_number() {
    run(r#"
        local calls = {
            UnitHealth = 'player', UnitHealthMissing = 'player', UnitHealthPercent = 'player',
            UnitPercentHealthFromGUID = UnitGUID('player'), UnitGetIncomingHeals = 'player',
            UnitGetTotalAbsorbs = 'player', UnitGetTotalHealAbsorbs = 'player',
        }
        for name, argument in pairs(calls) do
            local value = _G[name](argument)
            assert(type(value) == 'number' and not issecretvalue(value), name)
        end
        assert(UnitHealth('player') > 0)
        AsAddon(function()
            for name, argument in pairs(calls) do
                assert(issecretvalue(_G[name](argument)), name)
            end
            assert(UnitPercentHealthFromGUID('no such unit') == nil)
        end)
    "#);
}

#[test]
fn an_addon_cannot_calculate_with_health() {
    run(r#"
        AsAddon(function()
            assert(not pcall(function() return UnitHealth('player') + 1 end), 'add')
            assert(not pcall(function() return UnitHealth('player') / 2 end), 'divide')
            assert(not pcall(function() return UnitHealth('player') > 0 end), 'compare')
            assert(pcall(function() return UnitHealthMax('player') + 1 end), 'maximum')
        end)
    "#);
}

#[test]
fn an_addon_can_show_health_in_a_status_bar() {
    run(r#"
        local bar = CreateFrame('StatusBar')
        AsAddon(function()
            bar:SetMinMaxValues(0, UnitHealthMax('player'))
            bar:SetValue(UnitHealth('player'))
        end)
        assert(bar:GetValue() == UnitHealth('player'))
    "#);
}

#[test]
fn maximum_health_is_public_only_for_units_of_the_player() {
    run(r#"
        TargetUnit('enemy1')
        assert(UnitExists('target'))
        assert(C_Secrets.ShouldUnitHealthMaxBeSecret('target'))
        assert(not C_Secrets.ShouldUnitHealthMaxBeSecret('player'))
        assert(C_Secrets.ShouldUnitSpellCastBeSecret('target', 19750))
        AsAddon(function()
            assert(issecretvalue(UnitHealthMax('target')))
            assert(not issecretvalue(UnitHealthMax('player')))
        end)
        assert(not issecretvalue(UnitHealthMax('target')))
        TargetUnit('player')
        AsAddon(function() assert(not issecretvalue(UnitHealthMax('target'))) end)
    "#);
}

#[test]
fn power_is_public_only_for_flagged_types_and_types_the_unit_does_not_have() {
    run(r#"
        local primary = UnitPowerType('player')
        assert(C_Secrets.GetPowerTypeSecrecy(primary) == Enum.SecrecyLevel.ContextuallySecret)
        AsAddon(function()
            for _, name in ipairs({ 'UnitPower', 'UnitPowerMissing', 'UnitPowerPercent' }) do
                local read = _G[name]
                assert(issecretvalue(read('player')), name)
                assert(issecretvalue(read('player', primary)), name .. ' primary')
                for _, public in ipairs({ 'ComboPoints', 'Insanity' }) do
                    local value = read('player', Enum.PowerType[public])
                    assert(not issecretvalue(value), name .. ' ' .. public)
                end
            end
            assert(not issecretvalue(UnitPowerMax('player')), 'maximum')
            assert(not issecretvalue(UnitPowerMax('player', Enum.PowerType.ComboPoints)), 'maximum 4')
        end)
        assert(not issecretvalue(UnitPower('player')))
    "#);
}

#[test]
fn range_and_raid_target_are_secret_for_add_ons() {
    run(r#"
        SetRaidTarget('player', 8)
        assert(GetRaidTargetIndex('player') == 8)
        AsAddon(function()
            assert(issecretvalue(GetRaidTargetIndex('player')))
            local inRange, checked = UnitInRange('player')
            assert(issecretvalue(inRange) and issecretvalue(checked))
            assert(issecretvalue(C_SpellDiminish.ShouldTrackSpellDiminishCategory(0)))
        end)
        assert(not issecretvalue((UnitInRange('player'))))
    "#);
}

#[test]
fn a_heal_prediction_calculator_with_unit_values_hides_them_from_add_ons() {
    run(r#"
        A_Admin.SetPlayerHealth(75000, 200000)
        local calculator = CreateUnitHealPredictionCalculator()
        calculator:SetPredictedValues({ health = 400, healthMax = 1000 })
        AsAddon(function() assert(calculator:GetMissingHealth() == 600) end)
        assert(not calculator:HasSecretValues())

        UnitGetDetailedHealPrediction('player', nil, calculator)
        assert(calculator:GetMissingHealth() == 125000)
        AsAddon(function()
            assert(calculator:HasSecretValues() == true)
            assert(calculator:GetMaximumHealthMode() == 0)
            assert(issecretvalue(calculator:GetCurrentHealth()))
            assert(issecretvalue(calculator:GetMissingHealthPercent()))
            assert(issecretvalue(calculator:GetPredictedValues().health))
            assert(not pcall(function() return calculator:GetCurrentHealth() + 1 end))
        end)
        calculator:SetToDefaults()
        assert(not calculator:HasSecretValues())
    "#);
}

/// Spell 1283895 has the client flag "cast always secret".
#[test]
fn the_events_of_an_always_secret_cast_hide_the_spell() {
    run(r#"
        local seen = {}
        local frame = CreateFrame('Frame')
        frame:RegisterEvent('UNIT_SPELLCAST_CHANNEL_START')
        frame:SetScript('OnEvent', function(_, _, unit, guid, spell, bar)
            seen = { unit = unit, guid = issecretvalue(guid), spell = issecretvalue(spell),
                bar = issecretvalue(bar) }
        end)
        A_Admin.StartChannel(1283895, 'Channel', '', 5)
        assert(seen.unit == 'player' and seen.guid and seen.spell and not seen.bar)
        A_Admin.StartChannel(15407, 'Channel', '', 5)
        assert(seen.unit == 'player' and not seen.guid and not seen.spell)
    "#);
}

#[test]
fn the_duration_of_a_cast_is_secret_for_add_ons() {
    run(r#"
        A_Admin.SetCasting(19750, 'Flash of Light', 'cast-icon', 20)
        local curve = C_CurveUtil.CreateCurve()
        curve:AddPoint(0, 0)
        curve:AddPoint(100, 1)
        local colors = C_CurveUtil.CreateColorCurve()
        colors:AddPoint(0, { r = 1, g = 0, b = 0, a = 1 })
        colors:AddPoint(100, { r = 0, g = 1, b = 0, a = 1 })
        assert(UnitCastingDuration('player'):GetTotalDuration() == 20)
        AsAddon(function()
            local duration = UnitCastingDuration('player')
            assert(duration:HasSecretValues() == true)
            assert(issecretvalue(duration:GetTotalDuration()))
            assert(issecretvalue(duration:EvaluateTotalDuration(curve)))
            local color = duration:EvaluateTotalDuration(colors)
            assert(issecretvalue(color.r) and issecretvalue(color.g))
            local bar = CreateFrame('StatusBar')
            bar:SetTimerDuration(duration)
            CreateFrame('Cooldown'):SetCooldownFromDurationObject(duration)
        end)
    "#);
}
