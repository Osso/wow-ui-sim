#![cfg(feature = "client-wowforever")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn startup() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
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
    local legacy = {UnitBuff('player', 1)}
    assert(#legacy >= 10 and legacy[1] == name and legacy[7] == 'pet',
        'legacy caster for ' .. spellID .. ' got ' .. tostring(legacy[7]))
    assert(legacy[3] == stacks and legacy[5] == duration, 'legacy stacks/duration for ' .. spellID)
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
    assert(texts[2] == 'Level ' .. level, 'level line for ' .. name .. ' got ' .. tostring(texts[2]))
    if isEnemy then
        assert(count == 3, 'NPC tooltip must have 3 lines for ' .. name .. ', got ' .. count .. ': ' .. table.concat(texts, ' | '))
        assert(texts[3] == 'Humanoid', 'creature line for ' .. name)
        for i = 1, count do
            assert(texts[i] ~= className, 'class-name line must not appear for NPC ' .. name)
        end
    else
        assert(count == 4, 'player tooltip must keep 4 lines for ' .. name .. ', got ' .. count)
        assert(texts[4] == className, 'player class line for ' .. name .. ' got ' .. tostring(texts[4]))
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
for _, spellID in ipairs({19750, 85673, 130551}) do
    local text = description(spellID)
    if text then
        assert(not text:find('20000', 1, true), 'invented 20000 for ' .. spellID .. ': ' .. text)
    end
end
local fol = description(19750)
assert(fol:find('Quickly heal a friendly target', 1, true), 'Flash of Light text changed: ' .. fol)
GameTooltip:SetSpellByID(19750)
assert(GameTooltipTextLeft2:GetText() == format(SPELL_CAST_TIME_SEC, 1.5), 'cast time row')
local shown = GameTooltipTextLeft3:GetText()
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
