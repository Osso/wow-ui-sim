#![cfg(feature = "client-wowforever")]

use crate::common::forever_game_env;

fn replay(input: &str, script: &str) {
    let env = forever_game_env();
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env.exec("local p=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED'); if p then p:GetButton2():Click() end; A_Admin.SetManualClock(100)").unwrap();
    env.exec(&format!("{input}\n{script}")).unwrap();
}

#[test]
fn fireball_rank_refreshes_open_spellbook() {
    let input = "local class, spell, higher = 8, 133, {143, 145, 3140, 8400, 8401, 8402}";
    replay(input, RANK);
}

#[test]
fn flash_of_light_rank_refreshes_open_spellbook() {
    replay(
        "local class, spell, higher = 2, 19750, {19939, 19940}",
        RANK,
    );
}

/// `higher` has the other ranks that the class has at level 40.
const RANK: &str = r#"
    A_Admin.SetPlayerClass(class)
    A_Admin.SetPlayerLevel(40)
    SetCVar('ShowAllSpellRanks', 0)
    for _, id in ipairs(higher) do A_Admin.UnlearnSpell(id) end
    PlayerSpellsUtil.ToggleSpellBookFrame(); A_Admin.AdvanceTime(.6)
    local f = PlayerSpellsFrame.SpellBookFrame
    local row = f:GoToSpell(spell, true); A_Admin.AdvanceTime(.6)
    assert(f:IsVisible() and row and row:IsVisible(), 'initial spell row missing: '..spell)
    -- The known spells on all pages of the tab.
    local function rows()
        local seen, index = {}, 1
        local e = f.PagedSpellsFrame:GetElementDataByIndex(index)
        while e do
            if e.slotIndex then
                local kind, id = C_SpellBook.GetSpellBookItemType(e.slotIndex, e.spellBank)
                if kind == Enum.SpellBookItemType.Spell then seen[id] = true end
            end
            index = index + 1
            e = f.PagedSpellsFrame:GetElementDataByIndex(index)
        end
        return seen
    end
    local before, next_rank = rows(), higher[1]
    assert(before[spell] and not before[next_rank])
    A_Admin.LearnSpell(next_rank); A_Admin.AdvanceTime(.6)
    local after = rows()
    assert(not after[spell], 'low-rank spell still visible: '..spell)
    assert(after[next_rank], 'new highest rank missing: '..next_rank)
    local other = 0
    for id in pairs(before) do
        if id ~= spell then assert(after[id], 'another spell disappeared: '..id); other=other+1 end
    end
    assert(other > 0)
    SetCVar('ShowAllSpellRanks', 1)
    f:UpdateDisplayedSpells(true, false); A_Admin.AdvanceTime(.6)
    assert(rows()[spell], 'all ranks setting must display the low rank')
    SetCVar('ShowAllSpellRanks', 0)
    f:UpdateDisplayedSpells(true, false); A_Admin.AdvanceTime(.6)
    assert(not rows()[spell], 'low rank must be hidden again')
    A_Admin.UnlearnSpell(next_rank); A_Admin.AdvanceTime(.6)
    assert(rows()[spell], 'the highest known rank must return')
"#;

#[test]
fn short_pvp_countdown_refreshes_player_portrait() {
    replay("local deadline, seconds = 145000, 45", TIMER);
}

#[test]
fn long_pvp_countdown_refreshes_player_portrait() {
    replay("local deadline, seconds = 175000, 75", TIMER);
}

const TIMER: &str = r#"
    local f = PlayerPVPTimerText
    local flag = UnitIsPVP('player')
    A_Admin.SetPVPTimer(false, 0)
    assert(not f:IsShown())
    A_Admin.SetPVPTimer(true, deadline); A_Admin.AdvanceTime(.6)
    assert(f:IsVisible(), 'active countdown hidden: '..seconds)
    assert(f:GetText() == string.format(SecondsToTimeAbbrev(seconds)), tostring(f:GetText()))
    A_Admin.AdvanceTime(5)
    assert(f:GetText() == string.format(SecondsToTimeAbbrev(seconds-5)), tostring(f:GetText()))
    A_Admin.SetPVPTimer(false, 0); A_Admin.AdvanceTime(.6)
    assert(not f:IsShown() and not IsPVPTimerRunning())
    assert(UnitIsPVP('player') == flag)
"#;

#[test]
fn effective_level_20_refreshes_character_heading() {
    replay("local effective = 20", LEVEL);
}

#[test]
fn effective_level_35_refreshes_character_heading() {
    replay("local effective = 35", LEVEL);
}

const LEVEL: &str = r#"
    A_Admin.SetPlayerLevel(60)
    ToggleCharacter('PaperDollFrame'); A_Admin.AdvanceTime(.6)
    local f = CharacterLevelText
    local initial = f:GetText()
    assert(f:IsVisible() and initial:find('60',1,true))
    A_Admin.SetPlayerEffectiveLevel(effective); A_Admin.AdvanceTime(.6)
    local expected = EFFECTIVE_LEVEL_FORMAT:format(effective, 60)
    assert(f:GetText():find(expected, 1, true), 'effective heading not refreshed: '..f:GetText())
    assert(UnitLevel('player') == 60 and UnitEffectiveLevel('player') == effective)
    A_Admin.SetPlayerEffectiveLevel(0); A_Admin.AdvanceTime(.6)
    assert(f:GetText() == initial and UnitEffectiveLevel('player') == 60)
"#;

#[test]
fn guild_perks_reselection_reads_chain_heal_snapshot() {
    replay("local spell, name = 1064, 'Chain Heal'", PERK);
}

#[test]
fn guild_perks_reselection_reads_frostbolt_snapshot() {
    replay("local spell, name = 116, 'Frostbolt'", PERK);
}

// Preservation: the selected consumer refreshes on show, not on events.
const PERK: &str = r#"
    A_Admin.SetPlayerBattleNetInfo('Uther#1234',42,nil,nil,nil,nil,nil,true,true)
    assert(BNConnected())
    A_Admin.SetGuildInfo('Audit Guild','Guild Master',2)
    A_Admin.SetGuildPerks(430,1)
    ToggleGuildFrame(); A_Admin.AdvanceTime(.6)
    local f = CommunitiesFrame
    f.GuildBenefitsTab:Click(); A_Admin.AdvanceTime(.6)
    local perks = f.GuildBenefitsFrame.Perks
    local function verify(expected)
        local count = 0
        perks.ScrollBox:ForEachFrame(function(row)
            if row:IsVisible() then
                count = count + 1
                assert(row.Name:GetText() == expected)
                A_Admin.SetMouseOverFrame(row)
                row:GetScript('OnEnter')(row)
                assert(GameTooltip:IsVisible() and GameTooltip:GetLeftLine(1):GetText() == expected)
                row:GetScript('OnLeave')(row)
            end
        end)
        assert(count == 1)
    end
    verify('Drink')
    A_Admin.SetGuildPerks(spell,1); A_Admin.AdvanceTime(.6)
    assert(GetGuildPerkInfo(1) == name)
    f.RosterTab:Click(); A_Admin.AdvanceTime(.6)
    f.GuildBenefitsTab:Click(); A_Admin.AdvanceTime(.6)
    verify(name)
"#;
