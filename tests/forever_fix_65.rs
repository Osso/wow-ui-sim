#![cfg(feature = "client-wowforever")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn replay_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env
}

fn replay(script: &str) {
    replay_env().exec(script).unwrap();
}

const LUA_HELPERS: &str = r#"
    local function no_broken(text, label)
        assert(not text:find('$', 1, true), label .. ' leaks $: ' .. text)
        assert(not text:find('by for', 1, true), label .. ' empty amount: ' .. text)
        assert(not text:find('% for', 1, true), label .. ' empty percent: ' .. text)
        assert(not text:find('Lasts .', 1, true), label .. ' empty lasts: ' .. text)
        assert(not text:find('every seconds', 1, true), label .. ' empty tick: ' .. text)
        assert(not text:find('every 1 seconds', 1, true), label .. ' fake tick: ' .. text)
        assert(not text:find('for .', 1, true), label .. ' empty duration: ' .. text)
    end
    local function buff_line2(spell, name, icon, duration, stacks)
        pcall(function() A_Admin.ClearBuffs() end)
        A_Admin.AddBuff(spell, name, icon, duration, stacks, 'player')
        local ti = C_TooltipInfo.GetUnitBuff('player', 1)
        assert(ti and ti.lines and ti.lines[2], 'aura line 2 for ' .. spell)
        return ti.lines[2].leftText or ''
    end
    local function buff_instance(spell, name, icon, duration, stacks)
        pcall(function() A_Admin.ClearBuffs() end)
        A_Admin.AddBuff(spell, name, icon, duration, stacks, 'player')
        local aura = C_UnitAuras.GetUnitAuraBySpellID('player', spell)
        assert(aura and aura.auraInstanceID, 'aura instance for ' .. spell)
        local ti = C_TooltipInfo.GetUnitBuffByAuraInstanceID('player',
            aura.auraInstanceID)
        assert(ti and ti.lines and ti.lines[2],
            'instance aura line 2 for ' .. spell)
        return ti.lines[2].leftText or ''
    end
"#;

const SCRIPT: &str = r#"
    -- Thorns R3/R4 + unchecked R5/R6 (bases 9/12/15/18, DurationIndex 6);
    -- R1/R2 controls 467/782 stay 3/6.
    local thorns3 = C_Spell.GetSpellDescription(1075)
    no_broken(thorns3, 'Thorns R3')
    assert(thorns3:find('causing 9 Nature damage', 1, true),
        'Thorns R3 amount: ' .. thorns3)
    assert(thorns3:find('Lasts 10 min', 1, true), 'Thorns R3 duration: ' .. thorns3)
    local thorns4 = C_Spell.GetSpellDescription(8914)
    no_broken(thorns4, 'Thorns R4')
    assert(thorns4:find('causing 12 Nature damage', 1, true),
        'Thorns R4 amount: ' .. thorns4)
    assert(thorns4:find('Lasts 10 min', 1, true), 'Thorns R4 duration: ' .. thorns4)
    local thorns5 = C_Spell.GetSpellDescription(9756)
    no_broken(thorns5, 'Thorns R5')
    assert(thorns5:find('causing 15 Nature damage', 1, true),
        'Thorns R5 amount: ' .. thorns5)
    local thorns6 = C_Spell.GetSpellDescription(9910)
    no_broken(thorns6, 'Thorns R6')
    assert(thorns6:find('causing 18 Nature damage', 1, true),
        'Thorns R6 amount: ' .. thorns6)
    local thorns1 = C_Spell.GetSpellDescription(467)
    assert(thorns1:find('causing 3 Nature damage', 1, true),
        'Thorns R1 control: ' .. thorns1)

    -- The amounts grow only in the level range of the rank, not up to level 60:
    -- 6673 R1: 9 + 0.3 x (11 - 1) = 12; 6192 R3: 33 + 0.3 x (31 - 22) = 35.7, cut.
    local shout1 = C_Spell.GetSpellDescription(6673)
    no_broken(shout1, 'Battle Shout R1')
    assert(shout1:find('by 12.', 1, true),
        'Battle Shout R1 amount at level 60: ' .. shout1)
    assert(shout1:find('Lasts 3 min', 1, true),
        'Battle Shout R1 duration: ' .. shout1)
    local shout3 = C_Spell.GetSpellDescription(6192)
    no_broken(shout3, 'Battle Shout R3')
    assert(shout3:find('by 35.', 1, true),
        'Battle Shout R3 amount at level 60: ' .. shout3)
"#;

#[test]
fn forever_fix65_thorns_shout_cast_texts() {
    replay(&(LUA_HELPERS.to_owned() + SCRIPT));
}

const SCRIPT2: &str = r#"
    -- Wisdom R3-R5 cast texts: bases 24/30/36, period 5000 ms, DurationIndex 42.
    local w3 = C_Spell.GetSpellDescription(19852)
    no_broken(w3, 'Wisdom R3')
    assert(w3:find('restoring 24 mana every 5 seconds for 1 |4hour:hrs;', 1, true),
        'Wisdom R3 amount/period/duration: ' .. w3)
    local w4 = C_Spell.GetSpellDescription(19853)
    no_broken(w4, 'Wisdom R4')
    assert(w4:find('restoring 30 mana every 5 seconds for 1 |4hour:hrs;', 1, true),
        'Wisdom R4 amount/period/duration: ' .. w4)
    local w5 = C_Spell.GetSpellDescription(19854)
    no_broken(w5, 'Wisdom R5')
    assert(w5:find('restoring 36 mana every 5 seconds for 1 |4hour:hrs;', 1, true),
        'Wisdom R5 amount/period/duration: ' .. w5)
    local w1 = C_Spell.GetSpellDescription(19742)
    assert(w1:find('restoring 12 mana every 5 seconds for 1 |4hour:hrs;', 1, true),
        'Wisdom R1 control: ' .. w1)

    -- Divine Spirit R3/R4 + unchecked R1/R2: bases 33/40/17/23, DurationIndex 42.
    local spirit3 = C_Spell.GetSpellDescription(14819)
    no_broken(spirit3, 'Divine Spirit R3')
    assert(spirit3:find('Spirit by 33 for 1 |4hour:hrs;', 1, true),
        'Divine Spirit R3 amount/duration: ' .. spirit3)
    local spirit4 = C_Spell.GetSpellDescription(27841)
    no_broken(spirit4, 'Divine Spirit R4')
    assert(spirit4:find('Spirit by 40 for 1 |4hour:hrs;', 1, true),
        'Divine Spirit R4 amount/duration: ' .. spirit4)
    local spirit1 = C_Spell.GetSpellDescription(14752)
    assert(spirit1:find('Spirit by 17 for 1 |4hour:hrs;', 1, true),
        'Divine Spirit R1: ' .. spirit1)
    local spirit2 = C_Spell.GetSpellDescription(14818)
    assert(spirit2:find('Spirit by 23 for 1 |4hour:hrs;', 1, true),
        'Divine Spirit R2: ' .. spirit2)

    -- Blessing of Might R3-R7: bases 40/61/83/112/133, DurationIndex 42.
    local might3 = C_Spell.GetSpellDescription(19835)
    no_broken(might3, 'Might R3')
    assert(might3:find('attack power by 40 for 1 |4hour:hrs;', 1, true),
        'Might R3 amount/duration: ' .. might3)
    local might4 = C_Spell.GetSpellDescription(19836)
    assert(might4:find('attack power by 61 for 1 |4hour:hrs;', 1, true),
        'Might R4 amount/duration: ' .. might4)
    local might5 = C_Spell.GetSpellDescription(19837)
    assert(might5:find('attack power by 83 for 1 |4hour:hrs;', 1, true),
        'Might R5 amount/duration: ' .. might5)
    local might6 = C_Spell.GetSpellDescription(19838)
    assert(might6:find('attack power by 112 for 1 |4hour:hrs;', 1, true),
        'Might R6 amount/duration: ' .. might6)
    local might7 = C_Spell.GetSpellDescription(25291)
    assert(might7:find('attack power by 133 for 1 |4hour:hrs;', 1, true),
        'Might R7 amount/duration: ' .. might7)
    local might1 = C_Spell.GetSpellDescription(19740)
    assert(might1:find('attack power by 14 for 1 |4hour:hrs;', 1, true),
        'Might R1: ' .. might1)
    local might2 = C_Spell.GetSpellDescription(19834)
    assert(might2:find('attack power by 25 for 1 |4hour:hrs;', 1, true),
        'Might R2: ' .. might2)

    -- Prayer of Fortitude R2: base 70, DurationIndex 42; R1 control 21562.
    local prayer2 = C_Spell.GetSpellDescription(21564)
    no_broken(prayer2, 'Prayer R2')
    assert(prayer2:find('Stamina by 70 for 1 |4hour:hrs;', 1, true),
        'Prayer R2 amount/duration: ' .. prayer2)
    local prayer1 = C_Spell.GetSpellDescription(21562)
    assert(prayer1:find('Stamina by 56 for 1 |4hour:hrs;', 1, true),
        'Prayer R1 control: ' .. prayer1)
"#;

#[test]
fn forever_fix65_wisdom_spirit_might_prayer_cast_texts() {
    replay(&(LUA_HELPERS.to_owned() + SCRIPT2));
}

const SCRIPT3: &str = r#"
    -- Aura index route (C_TooltipInfo.GetUnitBuff) and instance route
    -- (C_TooltipInfo.GetUnitBuffByAuraInstanceID) must render the same
    -- modeled aura descriptions; the instance route agrees with index.
    local pairs = {
        {1075, 'Thorns', 'Causes 9 Nature damage to attackers.'},
        {8914, 'Thorns', 'Causes 12 Nature damage to attackers.'},
        {6673, 'Battle Shout', 'Increases your melee attack power by 12.'},
        {6192, 'Battle Shout', 'Increases your melee attack power by 36.'},
        {19852, 'Blessing of Wisdom',
            'Restores 24 mana every 5 seconds.'},
        {14819, 'Divine Spirit', 'Increases Spirit by 33.'},
        {19835, 'Blessing of Might',
            'Increases melee attack power by 40.'},
        {21564, 'Prayer of Fortitude', 'Increases Stamina by 70.'},
        {467, 'Thorns', 'Causes 3 Nature damage to attackers.'},
    }
    for _, p in ipairs(pairs) do
        local indexed = buff_line2(p[1], p[2], 135987, 30, 5)
        no_broken(indexed, 'aura index ' .. p[1])
        assert(indexed == p[3],
            'aura index text for ' .. p[1] .. ': ' .. indexed)
        local instanced = buff_instance(p[1], p[2], 135987, 30, 5)
        no_broken(instanced, 'aura instance ' .. p[1])
        assert(instanced == indexed,
            'aura instance disagrees with index for ' .. p[1] .. ': '
                .. instanced .. ' vs ' .. indexed)
    end
"#;

#[test]
fn forever_fix65_aura_index_and_instance_routes_agree() {
    replay(&(LUA_HELPERS.to_owned() + SCRIPT3));
}

const SCRIPT4: &str = r#"
    -- Distinct level 20 through the Rust test harness is covered by the
    -- unit tests; this script pins the level-60 cast contract end to end
    -- for the unchecked candidates beyond the reproduced 12.
    local thorns6 = C_Spell.GetSpellDescription(9910)
    assert(thorns6:find('causing 18 Nature damage', 1, true),
        'Thorns R6 candidate: ' .. thorns6)
    local spirit4 = C_Spell.GetSpellDescription(27841)
    assert(spirit4:find('Spirit by 40 for 1 |4hour:hrs;', 1, true),
        'Divine Spirit R4 candidate: ' .. spirit4)
    local might7 = C_Spell.GetSpellDescription(25291)
    assert(might7:find('attack power by 133 for 1 |4hour:hrs;', 1, true),
        'Might R7 candidate: ' .. might7)
"#;

#[test]
fn forever_fix65_unchecked_candidates_cast_texts() {
    replay(&(LUA_HELPERS.to_owned() + SCRIPT4));
}
