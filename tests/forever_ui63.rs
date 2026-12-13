#![cfg(feature = "client-wowforever")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn run_case(inputs: &str, route: &str) {
    let env: WowLuaEnv = crate::common::forever_game_env();
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env.exec(SETUP).unwrap();
    env.exec(inputs).unwrap();
    env.exec(route).unwrap();
}

const SETUP: &str = r#"
    A_Admin.SetManualClock(100)
    local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
    if popup then popup:GetButton2():Click() end
    function Tick() A_Admin.AdvanceTime(.6) end
    function defenseRow(label)
        if not CharacterFrame:IsShown() then
            ToggleCharacter('PaperDollFrame')
            Tick()
        end
        local box = CharacterStatsPaneScrollBox.ScrollBox
        local function seek()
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
        return seek()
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

#[test]
fn dodge_row_refreshes_to_12_5_percent() {
    run_case("chance = 12.5; display = '12.5%'", DODGE);
}

#[test]
fn dodge_row_refreshes_to_23_75_percent() {
    run_case("chance = 23.75; display = '23.8%'", DODGE);
}

const DODGE: &str = r#"
    A_Admin.SetPlayerClass(1)
    A_Admin.SetPlayerLevel(60)
    ToggleCharacter('PaperDollFrame')
    Tick()
    local initial = GetDodgeChance()
    assert(initial > 0)
    A_Admin.SetPlayerDodgeChance(chance)
    Tick()
    assert(GetDodgeChance() == chance, 'supplied dodge getter')
    A_Admin.EquipItem(17, 2217)
    Tick()
    assert(GetDodgeChance() == chance, 'dodge must survive equip recompute')
    local row = defenseRow(format(STAT_FORMAT, STAT_DODGE))
    assert(row.Value:GetText() == display, 'dodge row: ' .. row.Value:GetText())
    local title = hoverLine(row, 1)
    assert(title and title:find(display, 1, true), 'dodge hover: ' .. tostring(title))
"#;

#[test]
fn parry_row_refreshes_to_9_5_percent() {
    run_case("chance = 9.5; display = '9.5%'", PARRY);
}

#[test]
fn parry_row_refreshes_to_21_25_percent() {
    run_case("chance = 21.25; display = '21.2%'", PARRY);
}

const PARRY: &str = r#"
    A_Admin.SetPlayerClass(1)
    A_Admin.SetPlayerLevel(60)
    A_Admin.SetPlayerParryChance(5)
    ToggleCharacter('PaperDollFrame')
    Tick()
    local row = defenseRow(format(STAT_FORMAT, STAT_PARRY))
    assert(row.Value:GetText() == '5.0%', 'initial parry row: ' .. row.Value:GetText())
    A_Admin.SetPlayerParryChance(chance)
    Tick()
    assert(GetParryChance() == chance, 'supplied parry getter')
    A_Admin.EquipItem(17, 2217)
    Tick()
    assert(GetParryChance() == chance, 'parry must survive equip recompute')
    row = defenseRow(format(STAT_FORMAT, STAT_PARRY))
    assert(row.Value:GetText() == display, 'parry row: ' .. row.Value:GetText())
    local title = hoverLine(row, 1)
    assert(title and title:find(display, 1, true), 'parry hover: ' .. tostring(title))
"#;

#[test]
fn defense_row_refreshes_with_positive_modifier() {
    run_case("modifier = 15; level = 60", DEFENSE_POS);
}

#[test]
fn defense_row_refreshes_with_negative_modifier() {
    run_case("modifier = -25; level = 40", DEFENSE_NEG);
}

const DEFENSE_POS: &str = r#"
    A_Admin.SetPlayerClass(1)
    A_Admin.SetPlayerLevel(level)
    A_Admin.SetPlayerDefenseModifier(0)
    ToggleCharacter('PaperDollFrame')
    Tick()
    local base, mod = UnitDefenseSkill('player')
    assert(mod == 0, 'initial defense modifier')
    local row = defenseRow(format(STAT_FORMAT, DEFENSE))
    assert(row.Value:GetText() == (base .. ' / ' .. (level * 5)), 'initial defense row')
    local before = hoverLine(row, 1)
    A_Admin.SetPlayerDefenseModifier(modifier)
    Tick()
    local base2, mod2 = UnitDefenseSkill('player')
    assert(base2 == base and mod2 == modifier, 'supplied defense modifier getter')
    A_Admin.EquipItem(17, 2217)
    Tick()
    assert(select(2, UnitDefenseSkill('player')) == modifier, 'defense modifier must survive equip recompute')
    assert(GetParryChance() >= 0 and GetDodgeChance() > 0, 'defense inputs stay independent')
    row = defenseRow(format(STAT_FORMAT, DEFENSE))
    local effective = base + modifier
    assert(row.Value:GetText():find(tostring(effective), 1, true) ~= nil and row.Value:GetText():find(tostring(level * 5), 1, true) ~= nil,
        'defense row: ' .. row.Value:GetText())
    local after = hoverLine(row, 1)
    assert(after and after:find(tostring(effective), 1, true)
        and after ~= before, 'defense hover: ' .. tostring(after))
"#;

const DEFENSE_NEG: &str = r#"
    A_Admin.SetPlayerClass(1)
    A_Admin.SetPlayerLevel(level)
    A_Admin.SetPlayerDefenseModifier(0)
    ToggleCharacter('PaperDollFrame')
    Tick()
    local base = UnitDefenseSkill('player')
    local row = defenseRow(format(STAT_FORMAT, DEFENSE))
    local before = hoverLine(row, 1)
    A_Admin.SetPlayerDefenseModifier(modifier)
    Tick()
    local base2, mod2 = UnitDefenseSkill('player')
    assert(base2 == base and mod2 == modifier, 'supplied negative modifier getter')
    row = defenseRow(format(STAT_FORMAT, DEFENSE))
    local effective = base + modifier
    assert(row.Value:GetText():find(tostring(effective), 1, true) ~= nil and row.Value:GetText():find(tostring(level * 5), 1, true) ~= nil,
        'defense row: ' .. row.Value:GetText())
    local after = hoverLine(row, 1)
    assert(after and after:find(tostring(effective), 1, true)
        and after ~= before, 'defense hover: ' .. tostring(after))
"#;
