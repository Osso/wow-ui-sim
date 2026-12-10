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
fn audit56_honor_watch_shows_123() {
    audit56_watch(123);
}
#[test]
fn audit56_honor_watch_shows_456() {
    audit56_watch(456);
}
fn audit56_watch(quantity: i32) {
    replay(
        &format!("local target = {quantity}"),
        AUDIT56_WATCH,
    );
}
const AUDIT56_WATCH: &str = r#"
    local id = 1792
    local function set(n)
        A_Admin.SetCurrencyQuantityObservation(string.format([[{"currencyId":1792,"quantity":%d,"maxQuantity":1000,"quantityEarnedThisWeek":3,"maxWeeklyQuantity":100,"totalEarned":%d,"useTotalEarnedForMaxQty":false}]], n, n))
    end
    set(17)
    C_CurrencyInfo.SetCurrencyBackpackByID(id, true)
    OpenBackpack(); A_Admin.AdvanceTime(.6)
    local function row()
        local f = EnumerateFrames()
        while f and not (f:IsVisible() and f.currencyID == id and f.Count and f:GetScript('OnEnter')) do f = EnumerateFrames(f) end
        return assert(f, 'no watcher')
    end
    local before = row()
    assert(before.Count:GetText() == '17', 'initial watch strip')
    assert(BackpackTokenFrame:IsEventRegistered('CURRENCY_DISPLAY_UPDATE'), 'watch consumer selected')
    set(target); A_Admin.AdvanceTime(.6)
    local after = row()
    assert(C_CurrencyInfo.GetCurrencyInfo(id).quantity == target, 'getter must read supplied balance')
    assert(C_CurrencyInfo.GetBackpackCurrencyInfo(after:GetID()).quantity == target, 'backpack getter must read supplied balance')
    assert(after.Count:GetText() == tostring(target), 'stale watched strip for '..target)
"#;

#[test]
fn audit56_divine_shield_action_cooldown() {
    audit56_action("local class, spell, seconds = 'Paladin', 642, 47");
}
#[test]
fn audit56_frostbolt_action_cooldown() {
    audit56_action("local class, spell, seconds = 'Mage', 116, 19");
}
fn audit56_action(input: &str) {
    replay(input, AUDIT56_ACTION);
}
const AUDIT56_ACTION: &str = r#"
    A_Admin.SetPlayerLevel(40)
    A_Admin.ClearActionBars()
    A_Admin.SetActionSlot(12, spell); A_Admin.AdvanceTime(.6)
    local f = assert(ActionButton12)
    assert(ActionBarButtonEventsFrame:IsEventRegistered('ACTIONBAR_UPDATE_COOLDOWN'), 'action consumer selected')
    assert(f:GetScript('OnEvent'), 'action button event handler')
    assert(not f.cooldown:IsVisible(), 'initial cooldown must be hidden')
    A_Admin.SetSpellCooldown(spell, seconds); A_Admin.AdvanceTime(.6)
    local live = C_ActionBar.GetActionCooldown(12)
    assert(live.duration == seconds, 'action getter must read supplied interval')
    local start, duration = f.cooldown:GetCooldownTimes()
    assert(f.cooldown:IsVisible(), 'stale action cooldown hidden for '..spell)
    assert(duration == seconds * 1000, 'stale action cooldown duration for '..spell)
    assert(start == live.startTime * 1000, 'stale action cooldown start for '..spell)
"#;

#[test]
fn audit56_talent_button_false_to_true() {
    audit56_talent("local initial, supplied = false, true");
}
#[test]
fn audit56_talent_button_true_to_false() {
    audit56_talent("local initial, supplied = true, false");
}
fn audit56_talent(input: &str) {
    replay(input, AUDIT56_TALENT);
}
const AUDIT56_TALENT: &str = r#"
    A_Admin.SetPlayerLevel(10)
    A_Admin.SetHasEarnedTalentPoint(initial)
    A_Admin.FireEvent('PLAYER_TALENT_UPDATE'); A_Admin.AdvanceTime(.6)
    local f = assert(TalentMicroButton)
    assert(f.talentsOnly and f:IsEventRegistered('PLAYER_TALENT_UPDATE'), 'talent consumer selected')
    local function hoverText()
        GameTooltip:Hide(); GameTooltip:ClearLines()
        A_Admin.SetMouseOverFrame(f)
        f:GetScript('OnEnter')(f)
        local text = ''
        for i = 1, GameTooltip:NumLines() do
            local line = GameTooltip:GetLeftLine(i)
            if line and line:GetText() then text = text .. line:GetText() .. '\n' end
        end
        GameTooltip:Hide()
        return text
    end
    local function verify(tag)
        assert(C_SpecializationInfo.HasPlayerEarnedATalentPoint() == supplied, tag..' getter')
        assert(f:IsEnabled() == supplied, tag..' enabled state')
        local levelText = format(FEATURE_BECOMES_AVAILABLE_AT_LEVEL, f:GetTalentUnlockLevel())
        assert((hoverText():find(levelText, 1, true) ~= nil) == (not supplied), tag..' hover level line')
    end
    assert(f:IsEnabled() == initial, 'initial talent button state')
    A_Admin.SetHasEarnedTalentPoint(supplied); A_Admin.AdvanceTime(.6)
    verify('supplied talent history')
"#;

#[test]
fn audit56_guild_rank_survey_captain() {
    audit56_guild("local supplied = 'Survey Captain'");
}
#[test]
fn audit56_guild_rank_quartermaster() {
    audit56_guild("local supplied = 'Quartermaster'");
}
fn audit56_guild(input: &str) {
    replay(input, AUDIT56_GUILD);
}
const AUDIT56_GUILD: &str = r#"
    A_Admin.SetGuildInfo('Audit Guild', 'Guild Master', 3)
    A_Admin.SetGuildRoster(string.format([=[ [{"name":"%s","guid":"%s","rankIndex":1,"online":true},{"name":"Audit Member","guid":"Player-0-00000031","rankIndex":3,"online":true}] ]=], UnitName('player'), UnitGUID('player')))
    local function ranks(second)
        A_Admin.SetGuildRanks({{name = 'Guild Master', flags = {}}, {name = second, flags = {}}, {name = 'Member', flags = {}}})
    end
    ranks('Old Officer')
    GuildControlUI_Show(); A_Admin.AdvanceTime(.6)
    assert(GuildControlUI and GuildControlUI:IsVisible(), 'guild control not shown')
    assert(GuildControlUIRankOrderFrame:IsVisible(), 'rank order not visible')
    assert(C_AddOns.IsAddOnLoaded('Blizzard_GuildControlUI'))
    assert(GuildControlUI:IsEventRegistered('GUILD_RANKS_UPDATE'), 'guild rank consumer selected')
    local box = assert(GuildControlUIRankOrderFrameRank2)
    local nameBox = assert(box.nameBox)
    assert(IsGuildLeader() and GuildControlGetRankName(2) == 'Old Officer' and nameBox:GetText() == 'Old Officer', 'initial rank name')
    ranks(supplied); A_Admin.AdvanceTime(.6)
    assert(GuildControlGetRankName(2) == supplied, 'getter must read supplied rank')
    assert(nameBox:GetText() == supplied, 'stale guild rank name for '..supplied)
"#;
