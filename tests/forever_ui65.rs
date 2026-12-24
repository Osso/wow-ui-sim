#![cfg(feature = "client-wowforever")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn run_case(before: &str, route: &str) {
    let env: WowLuaEnv = crate::common::forever_game_env();
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env.exec(SETUP).unwrap();
    env.exec(before).unwrap();
    env.exec(route).unwrap();
}

fn open_trainer_case(before: &str, supply: &str, route: &str) {
    let env: WowLuaEnv = crate::common::forever_game_env();
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env.exec(SETUP).unwrap();
    env.exec(before).unwrap();
    env.exec(supply).unwrap();
    env.fire_event("TRAINER_SHOW").unwrap();
    env.exec(route).unwrap();
}

const SETUP: &str = r#"
    A_Admin.SetManualClock(100)
    local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
    if popup then popup:GetButton2():Click() end
    function Tick() A_Admin.AdvanceTime(.6) end
    function trainerRows()
        local rows = {}
        if ClassTrainerFrame and ClassTrainerFrame.ScrollBox then
            ClassTrainerFrame.ScrollBox:ForEachFrame(function(f)
                local label = f.name and f.name:GetText()
                if label then rows[#rows + 1] = label end
            end)
        end
        return rows
    end
    function defenseRow(label)
        if not CharacterFrame:IsShown() then
            ToggleCharacter('PaperDollFrame')
            Tick()
        end
        local box = CharacterStatsPaneScrollBox.ScrollBox
        for i = 0, 10 do
            box:SetScrollPercentage(i / 10, true)
            Tick()
            local found
            box:ForEachFrame(function(f)
                if f.Label and f.Label:GetText() == label and f:IsVisible() then found = f end
            end)
            if found then return found end
        end
        error('row not visible: ' .. label)
    end
    function hoverLine(row, index)
        GameTooltip:Hide()
        A_Admin.SetMouseOverFrame(row)
        assert(row:GetScript('OnEnter'))(row)
        assert(GameTooltip:IsVisible() and GameTooltip:GetOwner() == row, 'hover owner')
        local line = GameTooltip:GetLeftLine(index)
        local text = line and line:GetText()
        GameTooltip:Hide()
        return text
    end
"#;

// ── Trainer services ────────────────────────────────────────────────────────

const TRAINER_BEFORE: &str = r#"
    assert(A_Admin.SetTrainerServices ~= nil, 'trainer setter must exist on Forever')
    assert(GetNumTrainerServices() == 0, 'initial trainer services must be empty: ' .. GetNumTrainerServices())
    local name, stype, icon, req, sub, cat = GetTrainerServiceInfo(1)
    assert(name == nil and stype == nil, 'no initial trainer row')
"#;

const TRAINER_SUPPLY: &str = r#"
    A_Admin.SetTrainerServices({
        {spellID = 19750, name = 'Supplied Trainer Alpha', subText = 'Rank I', serviceType = 'available', icon = 134400, cost = 1234, category = 'Destruction'},
        {spellID = 642, name = 'Supplied Trainer Beta', subText = 'Rank II', serviceType = 'available', icon = 134400, cost = 5678},
    })
"#;

const TRAINER_ROUTE: &str = r#"
    Tick()
    assert(ClassTrainerFrame:IsShown(), 'ClassTrainerFrame must open via TRAINER_SHOW')
    assert(GetNumTrainerServices() == 2, 'num services: ' .. GetNumTrainerServices())
    local aName, aType, aIcon, aReq, aSub, aCat = GetTrainerServiceInfo(1)
    assert(aName == 'Supplied Trainer Alpha' and aType == 'available' and aSub == 'Rank I' and aCat == 'Destruction',
        'alpha info: ' .. tostring(aName) .. '|' .. tostring(aType) .. '|' .. tostring(aSub) .. '|' .. tostring(aCat))
    local bName, bType, bIcon2, bReq2, bSub2, bCat2 = GetTrainerServiceInfo(2)
    assert(bName == 'Supplied Trainer Beta' and bType == 'available' and bCat2 == nil, 'beta info')
    local aCost, aProf = GetTrainerServiceCost(1)
    assert(aCost == 1234 and aProf == false, 'alpha cost: ' .. tostring(aCost))
    local rows = trainerRows()
    assert(#rows == 2 and rows[1] == 'Supplied Trainer Alpha' and rows[2] == 'Supplied Trainer Beta',
        'visible rows: ' .. table.concat(rows, '|'))
    -- Replacement: second set replaces the first.
    A_Admin.SetTrainerServices({
        {spellID = 116, name = 'Replacement Frost', subText = '', serviceType = 'available', cost = 42},
    })
    Tick()
    assert(GetNumTrainerServices() == 1, 'num services after replacement: ' .. GetNumTrainerServices())
    local rName = GetTrainerServiceInfo(1)
    assert(rName == 'Replacement Frost', 'replacement row: ' .. tostring(rName))
    local rows2 = trainerRows()
    assert(#rows2 == 1 and rows2[1] == 'Replacement Frost', 'replacement visible rows: ' .. table.concat(rows2, '|'))
"#;

const TRAINER_SUPPLY2: &str = r#"
    A_Admin.SetTrainerServices({
        {spellID = 116, name = 'Replacement Frost', serviceType = 'available', cost = 42},
        {spellID = 133, name = 'Replacement Fire', serviceType = 'unavailable', cost = 99, requiredLevel = 10, subText = 'Rank I'},
    })
"#;

const TRAINER_ROUTE2: &str = r#"
    Tick()
    assert(ClassTrainerFrame:IsShown(), 'ClassTrainerFrame must open via TRAINER_SHOW')
    assert(GetNumTrainerServices() == 2, 'num services: ' .. GetNumTrainerServices())
    local uName, uType, uIcon, uReq = GetTrainerServiceInfo(2)
    assert(uName == 'Replacement Fire' and uType == 'unavailable' and uReq == 10, 'unavailable row info')
    local fCost = GetTrainerServiceCost(1)
    assert(fCost == 42, 'frost cost: ' .. tostring(fCost))
    assert(GetTrainerServiceLevelReq(2) == 10, 'level req getter')
    local rows = trainerRows()
    assert(#rows == 2 and rows[1] == 'Replacement Frost' and rows[2] == 'Replacement Fire',
        'visible rows: ' .. table.concat(rows, '|'))
    -- Unavailable rows render gray text via the original initializer.
    local okGray = false
    ClassTrainerFrame.ScrollBox:ForEachFrame(function(f)
        if f.name and f.name:GetText() == 'Replacement Fire' then
            assert(f.icon:GetDesaturation() == true or f.disabledBG:IsShown(), 'unavailable row desaturated')
            okGray = true
        end
    end)
    assert(okGray, 'unavailable row found')
"#;

#[test]
fn supplied_trainer_services_show_in_class_trainer_frame() {
    open_trainer_case(TRAINER_BEFORE, TRAINER_SUPPLY, TRAINER_ROUTE);
}

#[test]
fn supplied_trainer_services_second_case() {
    open_trainer_case(TRAINER_BEFORE, TRAINER_SUPPLY2, TRAINER_ROUTE2);
}

#[test]
fn invalid_trainer_category_does_not_mutate_rows() {
    run_case(
        TRAINER_BEFORE,
        r#"
    A_Admin.SetTrainerServices({
        {spellID = 19750, name = 'Supplied Trainer Alpha', subText = 'Rank I', serviceType = 'available', icon = 134400, cost = 1234, category = 'Destruction'},
        {spellID = 642, name = 'Supplied Trainer Beta', subText = 'Rank II', serviceType = 'available', icon = 134400, cost = 5678},
    })
    assert(GetNumTrainerServices() == 2, 'seeded rows: ' .. GetNumTrainerServices())
    local okEmpty, errEmpty = pcall(A_Admin.SetTrainerServices, {
        {spellID = 116, name = 'Must Not Appear', serviceType = 'available', cost = 1, category = ''},
    })
    assert(not okEmpty, 'empty category must error: ' .. tostring(errEmpty))
    assert(GetNumTrainerServices() == 2, 'rows unchanged after empty-category failure: ' .. GetNumTrainerServices())
    local firstName = GetTrainerServiceInfo(1)
    assert(firstName == 'Supplied Trainer Alpha', 'first row unchanged: ' .. tostring(firstName))
    local okType, errType = pcall(A_Admin.SetTrainerServices, {
        {spellID = 116, name = 'Must Not Appear', serviceType = 'available', cost = 1, category = 7},
    })
    assert(not okType, 'non-string category must error: ' .. tostring(errType))
    assert(GetNumTrainerServices() == 2, 'rows unchanged after bad-category-type failure: ' .. GetNumTrainerServices())
    local stillFirst = GetTrainerServiceInfo(1)
    assert(stillFirst == 'Supplied Trainer Alpha', 'first row still unchanged: ' .. tostring(stillFirst))
    "#,
    );
}

// (Trainer greeting removed: no Forever consumer in the cached manifest.)

// ── Hit chance ──────────────────────────────────────────────────────────────

const HIT_ROUTE: &str = r#"
    A_Admin.SetPlayerClass(1)
    A_Admin.SetPlayerLevel(60)
    ToggleCharacter('PaperDollFrame')
    Tick()
    local initialMax = math.max(GetCombatRatingBonus(CR_HIT_MELEE) + GetHitModifier(), GetCombatRatingBonus(CR_HIT_RANGED) + GetRangedHitModifier(), GetCombatRatingBonus(CR_HIT_SPELL) + GetSpellHitModifier())
    -- Camelot/PaperDollFrameConstants.lua:71 `{ stat = "HITCHANCE", hideAt = 0 }`:
    -- the vendor hides the row until a hit value exists.
    assert(initialMax == 0, 'initial hit chance: ' .. initialMax)
    defenseRow(format(STAT_FORMAT, STAT_CRITICAL_STRIKE))
    local found, why = pcall(defenseRow, format(STAT_FORMAT, STAT_HIT_CHANCE))
    assert(not found and why:find('row not visible', 1, true), 'hit row must be hidden at 0')
    local hitRow
    assert(A_Admin.SetHitModifier ~= nil, 'melee hit setter must exist on Forever')
    A_Admin.SetHitModifier(2.5)
    Tick()
    assert(GetHitModifier() == 2.5, 'melee hit getter: ' .. tostring(GetHitModifier()))
    local expect1 = math.max(GetCombatRatingBonus(CR_HIT_MELEE) + 2.5, GetCombatRatingBonus(CR_HIT_RANGED) + GetRangedHitModifier(), GetCombatRatingBonus(CR_HIT_SPELL) + GetSpellHitModifier())
    local display1 = string.format('%.1F%%', expect1)
    hitRow = defenseRow(format(STAT_FORMAT, STAT_HIT_CHANCE))
    assert(hitRow.Value:GetText() == display1, 'hit row must refresh on the setter event: ' .. hitRow.Value:GetText() .. ' want ' .. display1)
    local title = hoverLine(hitRow, 1)
    assert(title and title:find(display1, 1, true), 'hit hover: ' .. tostring(title))
    A_Admin.EquipItem(17, 2217)
    Tick()
    assert(GetHitModifier() == 2.5, 'hit modifier must survive equip recompute')
    local expect2 = math.max(GetCombatRatingBonus(CR_HIT_MELEE) + 2.5, GetCombatRatingBonus(CR_HIT_RANGED) + GetRangedHitModifier(), GetCombatRatingBonus(CR_HIT_SPELL) + GetSpellHitModifier())
    hitRow = defenseRow(format(STAT_FORMAT, STAT_HIT_CHANCE))
    assert(hitRow.Value:GetText() == string.format('%.1F%%', expect2), 'hit row after equip: ' .. hitRow.Value:GetText())
    A_Admin.SetHitModifier(30.0)
    Tick()
    assert(GetHitModifier() == 30.0, 'second supplied hit getter')
    local expect3 = math.max(GetCombatRatingBonus(CR_HIT_MELEE) + 30.0, GetCombatRatingBonus(CR_HIT_RANGED) + GetRangedHitModifier(), GetCombatRatingBonus(CR_HIT_SPELL) + GetSpellHitModifier())
    hitRow = defenseRow(format(STAT_FORMAT, STAT_HIT_CHANCE))
    assert(hitRow.Value:GetText() == string.format('%.1F%%', expect3), 'hit row for second value: ' .. hitRow.Value:GetText())
"#;

#[test]
fn hit_row_refreshes_to_supplied_modifier() {
    run_case("", HIT_ROUTE);
}

const HIT_ROUTE_OFFHAND: &str = r#"
    A_Admin.SetPlayerClass(1)
    A_Admin.SetPlayerLevel(60)
    ToggleCharacter('PaperDollFrame')
    Tick()
    assert(A_Admin.SetOffhandHitModifier ~= nil, 'offhand hit setter must exist on Forever')
    A_Admin.SetOffhandHitModifier(1.25)
    Tick()
    assert(GetOffhandHitModifier() == 1.25, 'offhand hit getter: ' .. tostring(GetOffhandHitModifier()))
    assert(GetHitModifier() == 0, 'offhand setter must not alias melee')
    A_Admin.SetSpellHitModifier(40.0)
    Tick()
    assert(GetSpellHitModifier() == 40.0, 'spell hit getter')
    local hitRow = defenseRow(format(STAT_FORMAT, STAT_HIT_CHANCE))
    local expectSpell = math.max(GetCombatRatingBonus(CR_HIT_MELEE) + GetHitModifier(), GetCombatRatingBonus(CR_HIT_RANGED) + GetRangedHitModifier(), GetCombatRatingBonus(CR_HIT_SPELL) + 40.0)
    assert(hitRow.Value:GetText() == string.format('%.1F%%', expectSpell), 'hit row shows max modifier: ' .. hitRow.Value:GetText())
    A_Admin.SetRangedHitModifier(1.0)
    Tick()
    assert(GetRangedHitModifier() == 1.0, 'ranged hit getter')
    A_Admin.EquipItem(17, 2217)
    Tick()
    assert(GetOffhandHitModifier() == 1.25 and GetSpellHitModifier() == 40.0 and GetRangedHitModifier() == 1.0,
        'all hit modifiers must survive equip recompute')
    hitRow = defenseRow(format(STAT_FORMAT, STAT_HIT_CHANCE))
    local expectAfter = math.max(GetCombatRatingBonus(CR_HIT_MELEE) + GetHitModifier(), GetCombatRatingBonus(CR_HIT_RANGED) + 1.0, GetCombatRatingBonus(CR_HIT_SPELL) + 40.0)
    assert(hitRow.Value:GetText() == string.format('%.1F%%', expectAfter), 'hit row after equip: ' .. hitRow.Value:GetText())
"#;

#[test]
fn hit_modifiers_are_independent_and_survive_equip() {
    run_case("", HIT_ROUTE_OFFHAND);
}
