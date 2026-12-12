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
        assert(type(text) == 'string', label .. ' must be text')
        assert(not text:find('$', 1, true), label .. ' leaks $: ' .. text)
        assert(not text:find('by for', 1, true), label .. ' empty amount: ' .. text)
        assert(not text:find('by %', 1, true), label .. ' empty percent: ' .. text)
        assert(not text:find('for 0', 1, true), label .. ' zero duration: ' .. text)
        assert(not text:find('for .', 1, true), label .. ' empty duration: ' .. text)
    end
    local function spell_lines(spell)
        GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
        assert(GameTooltip:SetSpellByID(spell), 'spell tooltip for ' .. spell)
        local lines = {}
        for i = 1, GameTooltip:NumLines() do
            lines[#lines + 1] = GameTooltip:GetLeftLine(i):GetText() or ''
        end
        GameTooltip:Hide()
        return table.concat(lines, ' || ')
    end
    local function spell_cast(spell, needle, label)
        local desc = C_Spell.GetSpellDescription(spell)
        no_broken(desc, label)
        assert(desc:find(needle, 1, true), label .. ' cast text: ' .. desc)
        local tip = spell_lines(spell)
        no_broken(tip, label .. ' tooltip')
        local spell_name = C_Spell.GetSpellName(spell)
        assert(type(spell_name) == 'string' and spell_name ~= '',
            label .. ' spell name for ' .. spell)
        assert(tip:find(spell_name, 1, true), label .. ' tooltip name: ' .. tip)
        assert(tip:find(needle, 1, true), label .. ' tooltip text: ' .. tip)
        return desc
    end
    local function buff_line(spell, name, by_instance)
        pcall(function() A_Admin.ClearBuffs() end)
        A_Admin.AddBuff(spell, name, 135987, 30, 5, 'player')
        if by_instance then
            local aura = C_UnitAuras.GetUnitAuraBySpellID('player', spell)
            assert(aura and aura.auraInstanceID, 'aura instance for ' .. spell)
            GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
            assert(GameTooltip:SetUnitBuffByAuraInstanceID('player', aura.auraInstanceID),
                'instance buff tooltip for ' .. spell)
        else
            GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
            assert(GameTooltip:SetUnitBuff('player', 1), 'buff tooltip for ' .. spell)
        end
        local text = GameTooltip:GetLeftLine(2):GetText() or ''
        GameTooltip:Hide()
        return text
    end
    local function check_buff(spell, name, expected, label)
        local indexed = buff_line(spell, name, false)
        no_broken(indexed, label .. ' index')
        assert(indexed == expected, label .. ' index text: ' .. indexed)
        local instanced = buff_line(spell, name, true)
        no_broken(instanced, label .. ' instance')
        assert(instanced == indexed,
            label .. ' instance differs from index: ' .. instanced)
    end
    local function check_original_accessors()
        assert(GameTooltip and debug.getinfo(GameTooltip.SetSpellByID).what == 'Lua',
            'original SetSpellByID accessor is not Lua')
        assert(debug.getinfo(GameTooltip.SetUnitBuff).what == 'Lua',
            'original SetUnitBuff accessor is not Lua')
        assert(debug.getinfo(GameTooltip.SetUnitBuffByAuraInstanceID).what == 'Lua',
            'original SetUnitBuffByAuraInstanceID accessor is not Lua')
    end
    check_original_accessors()
"#;

const BREATH_SCRIPT: &str = r#"
    -- 131/5697: DurationIndex 6, $d-only cast templates.
    spell_cast(131, 'breathe underwater for 10 min.', 'Water Breathing')
    spell_cast(5697, 'breathe underwater for 10 min.', 'Unending Breath')
    check_buff(131, 'Water Breathing', 'Waterbreathing.', 'Water Breathing')
    check_buff(5697, 'Unending Breath', 'Underwater Breathing.', 'Unending Breath')
"#;

#[test]
fn forever_fix66_breathe_cast_and_buff_tooltips() {
    replay(&(LUA_HELPERS.to_owned() + BREATH_SCRIPT));
}

const PRAYER_SCRIPT: &str = r#"
    -- 27681: DurationIndex 42. 27683: DurationIndex 40 (20 min).
    spell_cast(27681, 'increasing their Spirit by 40 for 1 hour.', 'Prayer of Spirit')
    spell_cast(27683, 'increasing their Shadow resistance by 60 for 20 min.',
        'Prayer of Shadow Protection')
    check_buff(27681, 'Prayer of Spirit', 'Increases Spirit by 40.',
        'Prayer of Spirit')
    check_buff(27683, 'Prayer of Shadow Protection',
        'Increases Shadow Resistance by 60.', 'Prayer of Shadow Protection')
"#;

#[test]
fn forever_fix66_prayer_cast_and_buff_tooltips() {
    replay(&(LUA_HELPERS.to_owned() + PRAYER_SCRIPT));
}

const MIGHT_SCRIPT: &str = r#"
    -- 25782/25916: coefficient 1.0 is not modeled as an amount; omit only
    -- ` by $s1`, keep duration on cast and the clause stem on the aura.
    local might1 = spell_cast(25782, 'increasing melee attack power for 1 hour.',
        'Greater Might R1')
    assert(not might1:find('by for', 1, true), 'Greater Might R1 empty clause: ' .. might1)
    local might2 = spell_cast(25916, 'increasing melee attack power for 1 hour.',
        'Greater Might R2')
    assert(not might2:find('by for', 1, true), 'Greater Might R2 empty clause: ' .. might2)
    check_buff(25782, 'Greater Blessing of Might', 'Increases melee attack power.',
        'Greater Might R1')
    check_buff(25916, 'Greater Blessing of Might', 'Increases melee attack power.',
        'Greater Might R2')
"#;

#[test]
fn forever_fix66_greater_might_omits_amount_only() {
    replay(&(LUA_HELPERS.to_owned() + MIGHT_SCRIPT));
}

const CENARION_SCRIPT: &str = r#"
    -- 30754: selected cast description is empty; only the aura carries text.
    local desc = C_Spell.GetSpellDescription(30754)
    assert(type(desc) == 'string', 'Cenarion Favor cast description must be text')
    assert(desc == '', 'Cenarion Favor cast description must be empty: ' .. desc)
    local tip = spell_lines(30754)
    assert(tip:find('Cenarion Favor', 1, true), 'Cenarion Favor tooltip name: ' .. tip)
    assert(not tip:find('reputation gained', 1, true),
        'Cenarion Favor cast tooltip must not invent aura text: ' .. tip)
    check_buff(30754, 'Cenarion Favor',
        'Increases Cenarion Circle reputation gained from killing monsters by 25%.',
        'Cenarion Favor')
"#;

#[test]
fn forever_fix66_cenarion_empty_cast_and_aura_amount() {
    replay(&(LUA_HELPERS.to_owned() + CENARION_SCRIPT));
}
