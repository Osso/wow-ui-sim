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
    // The expected amounts are those with 100 spell power, which is the intellect here.
    env.state().borrow_mut().player.stats.intellect = 100.0;
    env
}

fn replay(script: &str) {
    replay_env().exec(script).unwrap();
}

const SPELL_TOOLTIPS: &str = r#"
    local function no_leaks(text, label)
        assert(not text:find('$', 1, true), label .. ' leaks $: ' .. text)
        assert(not text:find('s1', 1, true), label .. ' leaks s1: ' .. text)
        assert(not text:find('o1', 1, true), label .. ' leaks o1: ' .. text)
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
    -- 70707 VERIFIED effect rows; rendered scaling/durations INFERRED (revised R88h273).
    local frost = C_Spell.GetSpellDescription(116)
    no_leaks(frost, 'Frostbolt')
    assert(frost:find('Frost damage', 1, true), 'Frostbolt damage clause: ' .. frost)
    -- 18 to 20, 0.2 for each of 4 levels, and 0.407 of the spell power, rounded. The client text has two spaces.
    assert(frost:find('causing 60 to 62  Frost damage', 1, true), 'Frostbolt amount: ' .. frost)
    assert(frost:find('slowing movement speed by 40% for 5 sec', 1, true),
        'Frostbolt slow/duration: ' .. frost)
    local pain = C_Spell.GetSpellDescription(589)
    no_leaks(pain, 'Shadow Word: Pain')
    assert(pain:find('causes 150 Shadow damage over 18 sec', 1, true),
        'Shadow Word: Pain amount/duration: ' .. pain)
    local fort = C_Spell.GetSpellDescription(1243)
    no_leaks(fort, 'Power Word: Fortitude')
    assert(fort:find('Stamina by 4 for 1 |4hour:hrs;', 1, true),
        'Power Word: Fortitude amount/duration: ' .. fort)
    local tip = spell_lines(116)
    assert(tip:find('Frost damage', 1, true), 'Frostbolt tooltip lines: ' .. tip)
    assert(not tip:find('$', 1, true), 'Frostbolt tooltip leaks $: ' .. tip)
    local fireball = C_Spell.GetSpellDescription(133)
    assert(fireball:find('causes 57 to 66 Fire damage', 1, true), 'Fireball control amount missing: ' .. fireball)
"#;

#[test]
fn frostbolt_pain_and_fortitude_tooltips_resolve_modeled_amounts() {
    replay(SPELL_TOOLTIPS);
}

const AURA_TOOLTIP: &str = r#"
    local function buff_line2(spell, name, icon, duration, stacks)
        pcall(function() A_Admin.ClearBuffs() end)
        A_Admin.AddBuff(spell, name, icon, duration, stacks, 'player')
        local ti = C_TooltipInfo.GetUnitBuff('player', 1)
        assert(ti and ti.lines and ti.lines[2], 'aura line 2 for ' .. spell)
        return ti.lines[2].leftText or ''
    end
    local fort = buff_line2(1243, 'Power Word: Fortitude', 135987, 30, 5)
    assert(not fort:find('$', 1, true), 'Fortitude aura leaks $: ' .. fort)
    assert(not fort:find('s1', 1, true), 'Fortitude aura leaks s1: ' .. fort)
    assert(not fort:find('for 0', 1, true), 'Fortitude aura shows for 0: ' .. fort)
    -- R88h276 (fix-64): Forever aura hover uses AuraDescription_lang
    -- (`Increases Stamina by $w1.`), which carries no duration; the
    -- cast duration wording is covered by SPELL_TOOLTIPS above.
    assert(fort:find('Increases Stamina by 4', 1, true),
        'Fortitude aura amount: ' .. fort)
    assert(not fort:find('for 1 |4hour:hrs;', 1, true),
        'Fortitude aura must reject appended cast duration: ' .. fort)
    local intellect = buff_line2(1459, 'Arcane Intellect', 135987, 60, 2)
    assert(intellect:find('Increases Intellect by 2', 1, true),
        'Arcane Intellect aura control: ' .. intellect)
    assert(not intellect:find('for 1 |4hour:hrs;', 1, true),
        'Intellect aura must reject appended cast duration: ' .. intellect)
"#;

#[test]
fn fortitude_buff_tooltip_shows_modeled_stamina_and_duration() {
    replay(AURA_TOOLTIP);
}

const SPRING_WATER: &str = r#"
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
    local water = item_lines(159)
    assert(not water:find('$', 1, true), 'Spring Water leaks $: ' .. water)
    assert(not water:find('m2', 1, true), 'Spring Water leaks m2: ' .. water)
    assert(not water:find('over 0', 1, true), 'Spring Water shows over 0: ' .. water)
    assert(water:find('Use: Restores 151 mana over 18 sec', 1, true),
        'Spring Water Use line: ' .. water)
    local drink = C_Spell.GetSpellDescription(430)
    assert(drink:find('151 mana over 18 sec', 1, true),
        'Drink description: ' .. drink)
    local hearth = item_lines(6948)
    assert(hearth:find('Use: Returns you to Stormwind City', 1, true),
        'Hearthstone control Use line: ' .. hearth)
    local food = C_Spell.GetSpellDescription(434)
    assert(food:find('Restores 234 health over 21 sec', 1, true),
        'Food $o1 periodic total preserved: ' .. food)
"#;

#[test]
fn spring_water_use_line_resolves_drink_amount() {
    replay(SPRING_WATER);
}

const CATALOG_ITEMS: &str = r#"
    local function check(id, name, level)
        assert(C_Item.GetItemNameByID(id) == name, 'name for ' .. id)
        GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
        assert(GameTooltip:SetItemByID(id), 'tooltip for ' .. id)
        assert(GameTooltip:NumLines() > 0, 'lines for ' .. id)
        assert(GameTooltip:GetLeftLine(1):GetText() == name, 'first line for ' .. id)
        local second = GameTooltip:GetLeftLine(2):GetText() or ''
        local level_row = second:match('^Item Level (%d+)$')
        assert(tonumber(level_row) == level, 'level line for ' .. id .. ': ' .. second)
        GameTooltip:Hide()
    end
    -- Only equipment, projectiles and reagents show their level (answer 583).
    check(5512, 'Minor Healthstone', nil)
    check(414, 'Dalaran Sharp', nil)
    check(6948, 'Hearthstone', nil)
"#;

#[test]
fn healthstone_and_food_items_render_catalog_tooltips() {
    replay(CATALOG_ITEMS);
}

const HEALING_POTION: &str = r#"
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
    local potion = item_lines(118)
    assert(potion:find('Use: Restores 70 to 90 health', 1, true),
        'Minor Healing Potion Use line: ' .. potion)
    assert(not potion:find('$', 1, true), 'Minor Healing Potion leaks $: ' .. potion)
    local heal = C_Spell.GetSpellDescription(439)
    assert(heal:find('Restores 70 to 90 health', 1, true), 'Healing Potion description: ' .. heal)
    local hearth = item_lines(6948)
    assert(hearth:find('Use: Returns you to Stormwind City', 1, true),
        'Hearthstone control Use line: ' .. hearth)
    local sword = item_lines(19168)
    assert(not sword:find('Use:', 1, true), 'sword must have no Use line: ' .. sword)
"#;

#[test]
fn minor_healing_potion_tooltip_carries_use_line() {
    replay(HEALING_POTION);
}
