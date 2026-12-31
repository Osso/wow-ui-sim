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
        assert(not text:find('s1', 1, true), label .. ' leaks s1: ' .. text)
        assert(not text:find('t1', 1, true), label .. ' leaks t1: ' .. text)
        assert(not text:find('a1', 1, true), label .. ' leaks a1: ' .. text)
        assert(not text:find('w1', 1, true), label .. ' leaks w1: ' .. text)
        assert(not text:find('by for', 1, true), label .. ' empty amount: ' .. text)
        assert(not text:find('% for', 1, true), label .. ' empty percent: ' .. text)
        assert(not text:find('Lasts .', 1, true), label .. ' empty lasts: ' .. text)
        assert(not text:find('within yards', 1, true), label .. ' empty radius: ' .. text)
        assert(not text:find('every 1 seconds', 1, true), label .. ' fake tick: ' .. text)
        assert(not text:find('for 0', 1, true), label .. ' shows for 0: ' .. text)
        assert(not text:find('over 0', 1, true), label .. ' shows over 0: ' .. text)
    end
    local function spell_lines(id)
        GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
        GameTooltip:SetSpellByID(id)
        local lines = {}
        for i = 1, GameTooltip:NumLines() do
            lines[#lines + 1] = GameTooltip:GetLeftLine(i):GetText() or ''
        end
        GameTooltip:Hide()
        return table.concat(lines, ' || ')
    end
    local function item_lines(id)
        GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
        GameTooltip:SetItemByID(id)
        local lines = {}
        for i = 1, GameTooltip:NumLines() do
            lines[#lines + 1] = GameTooltip:GetLeftLine(i):GetText() or ''
        end
        GameTooltip:Hide()
        return table.concat(lines, ' || ')
    end
"#;

const BUFF_RANKS: &str = r#"
    local fort2 = C_Spell.GetSpellDescription(1244)
    no_broken(fort2, 'Fortitude R2')
    assert(fort2:find('Stamina by 10 for 1 |4hour:hrs;', 1, true),
        'Fortitude R2 amount/duration: ' .. fort2)
    local fort1 = C_Spell.GetSpellDescription(1243)
    assert(fort1:find('Stamina by 4 for 1 |4hour:hrs;', 1, true),
        'Fortitude R1 control: ' .. fort1)
    local int2 = C_Spell.GetSpellDescription(1460)
    no_broken(int2, 'Intellect R2')
    assert(int2:find('Intellect by 7 for 1 |4hour:hrs;', 1, true),
        'Intellect R2 amount/duration: ' .. int2)
    local int1 = C_Spell.GetSpellDescription(1459)
    assert(int1:find('Intellect by 2 for 1 |4hour:hrs;', 1, true),
        'Intellect R1 control: ' .. int1)
    local prayer = C_Spell.GetSpellDescription(21562)
    no_broken(prayer, 'Prayer of Fortitude')
    assert(prayer:find('Stamina by 56 for 1 |4hour:hrs;', 1, true),
        'Prayer of Fortitude amount/duration: ' .. prayer)
    local brilliance = C_Spell.GetSpellDescription(23028)
    no_broken(brilliance, 'Arcane Brilliance')
    assert(brilliance:find('Intellect by 31 for 1 |4hour:hrs;', 1, true),
        'Arcane Brilliance amount/duration: ' .. brilliance)
    local tip = spell_lines(1244)
    -- The tooltip chooses the word, the getter keeps the code.
    assert(tip:find('Stamina by 10 for 1 hour.', 1, true),
        'Fortitude R2 tooltip lines: ' .. tip)
"#;

#[test]
fn higher_buff_ranks_show_modeled_amount_and_duration() {
    replay(&(LUA_HELPERS.to_owned() + BUFF_RANKS));
}

const WISDOM: &str = r#"
    local wisdom = C_Spell.GetSpellDescription(19742)
    no_broken(wisdom, 'Wisdom')
    assert(wisdom:find('restoring 12 mana every 5 seconds for 1 |4hour:hrs;', 1, true),
        'Wisdom amount/period/duration: ' .. wisdom)
    local greater = C_Spell.GetSpellDescription(25894)
    no_broken(greater, 'Greater Wisdom')
    assert(greater:find('restoring 36 mana every 5 seconds for 1 |4hour:hrs;', 1, true),
        'Greater Wisdom amount/period/duration: ' .. greater)
    local rank2 = C_Spell.GetSpellDescription(19850)
    no_broken(rank2, 'Wisdom R2')
    assert(rank2:find('restoring 18 mana every 5 seconds', 1, true),
        'Wisdom R2 amount/period: ' .. rank2)
    local greater2 = C_Spell.GetSpellDescription(25918)
    no_broken(greater2, 'Greater Wisdom R2')
    assert(greater2:find('restoring 40 mana every 5 seconds', 1, true),
        'Greater Wisdom R2 amount/period: ' .. greater2)
    local tip = spell_lines(19742)
    assert(tip:find('every 5 seconds', 1, true), 'Wisdom tooltip lines: ' .. tip)
"#;

#[test]
fn wisdom_blessings_show_evidenced_tick_period() {
    replay(&(LUA_HELPERS.to_owned() + WISDOM));
}

const SHOUTS_THORNS_MARK: &str = r#"
    -- 5242 grows from level 12 to 21: 21 + 0.3 x 9 = 23.7. `$s1` cuts it, `$w1` of the aura rounds it.
    local shout = C_Spell.GetSpellDescription(5242)
    no_broken(shout, 'Battle Shout')
    assert(shout:find('attack power of all party or raid members within 20 yards by 23', 1, true),
        'Battle Shout amount at level 60: ' .. shout)
    assert(shout:find('Lasts 3 min', 1, true), 'Battle Shout duration: ' .. shout)
    local thorns = C_Spell.GetSpellDescription(467)
    no_broken(thorns, 'Thorns')
    assert(thorns:find('causing 3 Nature damage', 1, true),
        'Thorns amount: ' .. thorns)
    assert(thorns:find('Lasts 10 min', 1, true), 'Thorns duration: ' .. thorns)
    local mark = C_Spell.GetSpellDescription(9885)
    no_broken(mark, 'Mark of the Wild R7')
    assert(mark:find('armor by 385', 1, true), 'Mark armor: ' .. mark)
    assert(mark:find('all attributes by 16', 1, true), 'Mark attributes: ' .. mark)
    assert(mark:find('all resistances by 27 for 1 |4hour:hrs;', 1, true),
        'Mark resistances/duration: ' .. mark)
    local mark1 = C_Spell.GetSpellDescription(1126)
    no_broken(mark1, 'Mark of the Wild R1')
    assert(mark1:find('armor by 34 for 1 |4hour:hrs;', 1, true), 'Mark R1 control: ' .. mark1)
    local tip = spell_lines(5242)
    assert(tip:find('by 23', 1, true), 'Battle Shout tooltip lines: ' .. tip)
    -- Rank 6: 111 + 0.6 for each level of its range = 115.8.
    local strong = C_Spell.GetSpellDescription(11551)
    no_broken(strong, 'Battle Shout R6')
    assert(strong:find('by 115', 1, true), 'Battle Shout R6 at level 60: ' .. strong)
"#;

#[test]
fn battle_shout_thorns_and_mark_show_modeled_clauses() {
    replay(&(LUA_HELPERS.to_owned() + SHOUTS_THORNS_MARK));
}

const AURA_HOVER: &str = r#"
    local function buff_line2(spell, name, icon, duration, stacks)
        pcall(function() A_Admin.ClearBuffs() end)
        A_Admin.AddBuff(spell, name, icon, duration, stacks, 'player')
        local ti = C_TooltipInfo.GetUnitBuff('player', 1)
        assert(ti and ti.lines and ti.lines[2], 'aura line 2 for ' .. spell)
        return ti.lines[2].leftText or ''
    end
    local thorns = buff_line2(467, 'Thorns', 135987, 30, 5)
    no_broken(thorns, 'Thorns aura')
    assert(thorns:find('Causes 3 Nature damage to attackers', 1, true),
        'Thorns aura text: ' .. thorns)
    local shout = buff_line2(5242, 'Battle Shout', 135987, 30, 5)
    no_broken(shout, 'Battle Shout aura')
    -- 23.7, rounded (see SHOUTS_THORNS_MARK).
    assert(shout:find('Increases your melee attack power by 24', 1, true),
        'Battle Shout aura text at level 60: ' .. shout)
    local fort = buff_line2(1244, 'Power Word: Fortitude', 135987, 30, 5)
    no_broken(fort, 'Fortitude R2 aura')
    assert(fort:find('Increases Stamina by 10', 1, true),
        'Fortitude R2 aura text: ' .. fort)
    local wisdom = buff_line2(19742, 'Blessing of Wisdom', 135987, 30, 5)
    no_broken(wisdom, 'Wisdom aura')
    assert(wisdom:find('Restores 12 mana every 5 seconds', 1, true),
        'Wisdom aura text: ' .. wisdom)
    -- AuraDescription_lang has no duration clause (R88h276): the
    -- hover must reject any appended cast duration, not just match.
    local int1 = buff_line2(1459, 'Arcane Intellect', 135987, 60, 2)
    assert(int1:find('Increases Intellect by 2', 1, true),
        'Intellect aura control: ' .. int1)
    assert(not int1:find('for 1 |4hour:hrs;', 1, true),
        'Intellect aura must reject appended cast duration: ' .. int1)
"#;

#[test]
fn buff_aura_hovers_show_modeled_aura_text() {
    replay(&(LUA_HELPERS.to_owned() + AURA_HOVER));
}

const CONSUMABLES: &str = r#"
    local function check(id, name, use_line)
        assert(C_Item.GetItemNameByID(id) == name, 'name for ' .. id)
        local tip = item_lines(id)
        no_broken(tip, 'item ' .. id)
        assert(tip:find(name, 1, true), 'name line for ' .. id .. ': ' .. tip)
        -- Answer 583: a consumable does not show its level.
        assert(not tip:find('Item Level', 1, true), 'level line for ' .. id .. ': ' .. tip)
        assert(tip:find(use_line, 1, true), 'Use line for ' .. id .. ': ' .. tip)
    end
    -- Answer 317: total = amount * duration / period, cut to an integer. A
    -- row without a period has 5200 ms: 17 * 18000 / 5200 and 115 * 24000 / 5200.
    -- An amount with a variance shows both limits.
    check(117, 'Tough Jerky',
        'Use: Restores 58 health over 18 sec.')
    check(422, 'Dwarven Mild',
        'Use: Restores 530 health over 24 sec.')
    check(858, 'Lesser Healing Potion',
        'Use: Restores 140 to 180 health.')
    check(929, 'Healing Potion',
        'Use: Restores 280 to 360 health.')
    local water = item_lines(159)
    assert(water:find('Use: Restores 151 mana over 18 sec', 1, true),
        'Spring Water invariant: ' .. water)
    local minor = item_lines(118)
    assert(minor:find('Use: Restores 70 to 90 health', 1, true),
        'Minor Healing Potion control: ' .. minor)
"#;

#[test]
fn grey_consumables_render_catalog_and_use_lines() {
    replay(&(LUA_HELPERS.to_owned() + CONSUMABLES));
}
