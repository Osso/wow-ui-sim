//! Functions with `SecretReturns`: `docs/specs/secret-returns.md`.
#![cfg(unit_secrecy_api)]

use wow_ui_sim::lua_api::WowLuaEnv;

fn run(script: &str) {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        function AsAddon(body)
            debug.setobjecttaint(body, 'HealthAddon')
            return body()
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
            for _, read in ipairs({ UnitPower, UnitPowerMissing, UnitPowerPercent }) do
                assert(issecretvalue(read('player')) and issecretvalue(read('player', primary)))
                assert(not issecretvalue(read('player', Enum.PowerType.ComboPoints)))
                assert(not issecretvalue(read('player', Enum.PowerType.Insanity)))
            end
            assert(not issecretvalue(UnitPowerMax('player')))
            assert(not issecretvalue(UnitPowerMax('player', Enum.PowerType.ComboPoints)))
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
