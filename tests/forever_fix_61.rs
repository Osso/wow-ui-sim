#![cfg(feature = "client-wowforever")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn startup() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env.exec("local p=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED'); if p then p:GetButton2():Click() end; A_Admin.SetManualClock(100)").unwrap();
    env
}

#[test]
fn pet_cast_aura_source_unit_survives_player_projection() {
    let env = startup();
    env.exec(PET_CAST_AURA).unwrap();
}

const PET_CAST_AURA: &str = r#"
assert(C_AddOns.IsAddOnLoaded('Blizzard_BuffFrame'), 'original BuffFrame consumer selected')
AuraUtil.ForEachAura('player', 'HELPFUL', 32, function(auraData) end, true)
local function check(spellID, name, duration, stacks)
    A_Admin.ClearBuffs()
    A_Admin.AddBuff(spellID, name, 135987, duration, stacks, 'pet')
    A_Admin.AdvanceTime(.6)
    local packed = C_UnitAuras.GetAuraDataByIndex('player', 1, 'HELPFUL')
    assert(packed and packed.sourceUnit == 'pet' and packed.isFromPlayerOrPlayerPet,
        'packed sourceUnit for ' .. spellID .. ' got ' .. tostring(packed and packed.sourceUnit))
    assert(packed.duration == duration and packed.applications == stacks, 'packed duration/stacks for ' .. spellID)
    local found = nil
    BuffFrame:UpdateAuras()
    for _, info in ipairs(BuffFrame.auraInfo) do
        if info.auraInstanceID == packed.auraInstanceID then found = info end
    end
    assert(found, 'original BuffFrame auraInfo missing ' .. spellID)
    local slotAura = C_UnitAuras.GetAuraDataBySlot('player', 1)
    assert(found.duration == duration and found.count == stacks, 'BuffFrame entry fields for ' .. spellID)
    assert(slotAura and slotAura.sourceUnit == 'pet', 'slot API sourceUnit for ' .. spellID)
end
check(21562, 'Power Word: Fortitude', 30, 5)
check(1243, 'Power Word: Shield', 45, 2)
"#;

#[test]
fn npc_target_tooltip_omits_class_name_line() {
    let env = startup();
    env.exec(NPC_TOOLTIP).unwrap();
}

const NPC_TOOLTIP: &str = r#"
assert(GameTooltip and debug.getinfo(GameTooltip.SetUnit).what == 'Lua', 'original tooltip consumer selected')
local function check(name, level, classIndex, isEnemy, className)
    A_Admin.SetTarget(name, level, classIndex, isEnemy)
    if isEnemy then A_Admin.SetTargetType(nil, 'Humanoid', 2) end
    assert(UnitIsPlayer('target') == (not isEnemy), 'target player flag for ' .. name)
    GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
    GameTooltip:SetUnit('target')
    local count = GameTooltip:NumLines()
    local texts = {}
    for i = 1, count do texts[i] = _G['GameTooltipTextLeft' .. i]:GetText() end
    assert(texts[1] == name, 'name line for ' .. name .. ' got ' .. tostring(texts[1]))
    if isEnemy then
        assert(count == 2, 'NPC tooltip must have 2 lines for ' .. name .. ', got ' .. count .. ': ' .. table.concat(texts, ' | '))
        local expected = TOOLTIP_UNIT_LEVEL_RACE:format(level, 'Humanoid')
        assert(texts[2] == expected, 'level line for ' .. name .. ' got ' .. tostring(texts[2]))
        for i = 1, count do
            assert(texts[i] ~= className, 'class-name line must not appear for NPC ' .. name)
        end
    else
        -- The model of a target has no race, so the word between the level and the kind is open.
        local first, last = 'Level ' .. level .. ' ', ' (' .. PLAYER .. ')'
        local isLevelRow = texts[2]:sub(1, #first) == first and texts[2]:sub(-#last) == last
        assert(isLevelRow, 'level line for ' .. name .. ' got ' .. tostring(texts[2]))
        assert(texts[3] == className, 'player class line for ' .. name .. ' got ' .. tostring(texts[3]))
    end
end
check('Hogger', 11, 1, true, 'Warrior')
check('Jaina', 70, 8, false, 'Mage')
"#;

#[test]
fn flash_of_light_tooltip_has_no_invented_20000() {
    let env = startup();
    env.exec(FLASH_OF_LIGHT).unwrap();
}

const FLASH_OF_LIGHT: &str = r#"
assert(GameTooltip and debug.getinfo(GameTooltip.SetSpellByID).what == 'Lua', 'original spell tooltip consumer selected')
GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
local function description(spellID)
    local info = C_TooltipInfo.GetSpellByID(spellID)
    assert(info, 'tooltip info for ' .. spellID)
    for _, line in ipairs(info.lines or {}) do
        if line.type == Enum.TooltipDataLineType.SpellDescription then return line.leftText end
    end
    return nil
end
for _, spellID in ipairs({19750, 139, 2050}) do
    local text = assert(description(spellID), 'no description for ' .. spellID)
    assert(not text:find('20000', 1, true), 'invented 20000 for ' .. spellID .. ': ' .. text)
end
local fol = description(19750)
assert(fol:find('^Heals a friendly target for %d+ to %d+%.$'), 'Flash of Light text changed: ' .. fol)
GameTooltip:SetSpellByID(19750)
assert(GameTooltipTextLeft2:GetText() == format(MANA_COST, 35), 'cost row')
assert(GameTooltipTextLeft3:GetText() == format(SPELL_CAST_TIME_SEC, 1.5), 'cast time row')
local shown = GameTooltipTextLeft4:GetText()
assert(shown == fol, 'original tooltip consumer shows producer text')
assert(not shown:find('20000', 1, true), 'invented 20000 in shown tooltip: ' .. shown)
local fireball = description(133)
assert(fireball and fireball:find('Fire damage', 1, true) and not fireball:find('20000', 1, true),
    'Fireball control broken: ' .. tostring(fireball))
"#;

#[test]
fn flash_of_light_amount_follows_spell_power_not_a_constant() {
    let env = startup();
    let amounts = [0.0, 100.0].map(|intellect| {
        env.state().borrow_mut().player.stats.intellect = intellect;
        env.eval::<String>(
            "local info = C_TooltipInfo.GetSpellByID(19750)\nfor _, line in ipairs(info.lines or {}) do if line.type == Enum.TooltipDataLineType.SpellDescription then return line.leftText end end\nreturn ''",
        )
        .unwrap()
    });
    assert_ne!(
        amounts[0], amounts[1],
        "spell-power inputs must change the amount: {amounts:?}"
    );
    for text in &amounts {
        assert!(
            !text.contains("20000"),
            "invented constant remained: {text}"
        );
    }
}
