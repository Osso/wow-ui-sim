-- name, valid arguments, exact current modeled/placeholder return values
-- no weapon: 600 attack power, 3.5 for 1 damage per second, 2 seconds
local weaponPower = 600 / 3.5 * 2
-- The ratings for one percent at level 10.
local crit, haste = 360 / 3.056530805, 510 / 2.923638162
statFixtures = {
    {'GetAttackPowerForStat', {1, 37}, {37}},
    {'GetAvoidance', {}, {0}},
    {'GetBlockChance', {}, {0}},
    {'GetCombatRating', {9}, {360}},
    {'GetCombatRatingBonus', {9}, {crit}},
    {'GetCritChance', {}, {5 + crit}},
    {'GetDodgeChance', {}, {7}},
    {'GetDodgeChanceFromAttribute', {}, {2}},
    {'GetExpertise', {}, {0, 0, 0}},
    {'GetExpertisePercent', {}, {0, 0, 0}},
    {'GetHaste', {}, {haste}},
    {'GetHitModifier', {}, {0}},
    {'GetLifesteal', {}, {0}},
    {'GetManaRegen', {}, {2, 1}},
    {'GetMasteryEffect', {}, {8 + 520 / 3.056530805, 1}},
    {'GetMeleeHaste', {}, {haste}},
    {'GetModResilienceDamageReduction', {}, {0}},
    {'GetParryChance', {}, {8}},
    {'GetParryChanceFromAttribute', {}, {3}},
    {'GetPetSpellBonusDamage', {}, {0}},
    {'GetPvpPowerDamage', {}, {0}},
    {'GetPvpPowerHealing', {}, {0}},
    {'GetRangedCritChance', {}, {5 + crit}},
    {'GetRangedHaste', {}, {haste}},
    {'GetShieldBlock', {}, {0}},
    {'GetSpeed', {}, {0}},
    {'GetSpellBonusDamage', {2}, {500}},
    {'GetSpellBonusHealing', {}, {500}},
    {'GetSpellCritChance', {2}, {5 + crit}},
    {'GetSpellHitModifier', {}, {0}},
    {'GetVersatilityBonus', {14}, {1025 / 3.58810138}},
    {'UnitArmor', {'player'}, {1234, 1234, 1234, 0, 0}},
    {'UnitAttackPower', {'player'}, {600, 0, 0}},
    {'UnitAttackSpeed', {'player'}, {2, 2}},
    {'UnitDamage', {'player'}, {1 + weaponPower, 2 + weaponPower, 0, 0, 0, 0, 1}},
    {'UnitRangedAttackPower', {'player'}, {600, 0, 0}},
    {'UnitRangedDamage', {'player'}, {2, 1 + weaponPower, 2 + weaponPower, 0, 0, 1}},
    {'UnitSpellHaste', {'player'}, {haste}},
    {'UnitStat', {'player', 1}, {300, 300, 0, 0}},
}

local function pack(...) return {n = select('#', ...), ...} end
function assertStatOutputs(restricted)
    for _, fixture in ipairs(statFixtures) do
        local name, args, expected = unpack(fixture)
        local query = _G[name]
        assert(type(query) == 'function', name)
        local actual = pack(query(unpack(args)))
        assert(actual.n == #expected, name .. ' arity')
        for index, value in ipairs(expected) do
            local result = actual[index]
            assert(issecretvalue(result) == restricted, name .. ' secrecy ' .. index)
            assert(canaccessvalue(result) == not restricted, name .. ' access ' .. index)
            if restricted then result = secretunwrap(result) end
            assert(math.abs(result - value) < 1e-10, name .. ' value ' .. index)
        end
    end
end
