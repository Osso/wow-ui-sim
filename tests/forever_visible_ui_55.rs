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
fn audit55_fireball_membership() {
    audit55_book("local class, spell = 8, 8402", AUDIT55_MEMBERSHIP);
}
#[test]
fn audit55_flash_of_light_membership() {
    audit55_book("local class, spell = 2, 19940", AUDIT55_MEMBERSHIP);
}
#[test]
fn audit55_divine_shield_cooldown() {
    audit55_book("local class, spell, seconds = 2, 642, 47", AUDIT55_COOLDOWN);
}
#[test]
fn audit55_hammer_of_justice_cooldown() {
    audit55_book(
        "local class, spell, seconds = 2, 5589, 29",
        AUDIT55_COOLDOWN,
    );
}
fn audit55_book(input: &str, script: &str) {
    replay(input, &format!("{AUDIT55_BOOK}\n{script}"));
}
/// `spell` is the highest rank at level 40; the book hides the lower ranks.
const AUDIT55_BOOK: &str = r#"
    A_Admin.SetPlayerClass(class)
    A_Admin.SetPlayerLevel(40)
    SetCVar('ShowAllSpellRanks', 0)
    A_Admin.ClearActionBars()
    PlayerSpellsUtil.ToggleSpellBookFrame(); A_Admin.AdvanceTime(.6)
    local book = PlayerSpellsFrame.SpellBookFrame
    book:GoToSpell(spell, true); A_Admin.AdvanceTime(.6)
    local row
    book:ForEachDisplayedSpell(function(r)
        local e = r.elementData
        if e and e.slotIndex then
            local _, id = C_SpellBook.GetSpellBookItemType(e.slotIndex, e.spellBank)
            if id == spell then row = r end
        end
    end)
    assert(row and row:IsVisible() and row.spellBank == 0, 'missing original spell row '..spell)
"#;
const AUDIT55_MEMBERSHIP: &str = r#"
    assert(row:IsEventRegistered('ACTIONBAR_SLOT_CHANGED'))
    local function missing()
        GameTooltip:Hide()
        A_Admin.SetMouseOverFrame(row.Button)
        row.Button:GetScript('OnEnter')(row.Button)
        assert(GameTooltip:IsVisible())
        for i=1,GameTooltip:NumLines() do
            local line = GameTooltip:GetLeftLine(i)
            if line and line:GetText() == "You haven't added this to your action bars" then return true end
        end
        return false
    end
    assert(missing(), 'initial missing membership line absent')
    A_Admin.SetActionSlot(12, spell); A_Admin.AdvanceTime(.6)
    local kind, id = GetActionInfo(12)
    assert(kind == 'spell' and id == spell)
    assert(not missing(), 'stale membership hover for '..spell)
    A_Admin.ClearActionSlot(12); A_Admin.AdvanceTime(.6)
    assert(missing(), 'cleared slot must restore missing membership line')
"#;
const AUDIT55_COOLDOWN: &str = r#"
    assert(row:IsEventRegistered('SPELL_UPDATE_COOLDOWN'))
    local cd = row.Button.Cooldown
    assert(not cd:IsVisible())
    A_Admin.SetSpellCooldown(spell, seconds); A_Admin.AdvanceTime(.6)
    local active = C_Spell.GetSpellCooldown(spell)
    assert(math.abs(active.duration-seconds)<0.000001, 'supplied spell interval missing')
    local book = C_SpellBook.GetSpellBookItemCooldown(row.slotIndex, 0)
    assert(math.abs(book.duration-seconds)<0.000001 and book.startTime == active.startTime and book.isEnabled and book.isActive,
        'original spellbook cooldown projection for '..spell)
    assert(cd:IsVisible() and math.abs(select(2, cd:GetCooldownTimes())-seconds*1000)<0.001,
        'original spellbook cooldown hidden for '..spell)
    A_Admin.AdvanceTime(seconds)
    assert(C_SpellBook.GetSpellBookItemCooldown(row.slotIndex, 0).duration == 0)
    A_Admin.SetSpellCooldown(spell, 0); A_Admin.AdvanceTime(.6)
    assert(not cd:IsVisible(), 'cleared interval must hide original cooldown')
"#;
#[test]
fn audit55_alliance_pvp_badge() {
    replay("local race, faction = 0, 'Alliance'", AUDIT55_PVP);
}
#[test]
fn audit55_horde_pvp_badge() {
    replay("local race, faction = 1, 'Horde'", AUDIT55_PVP);
}
const AUDIT55_PVP: &str = r#"
    A_Admin.SetPlayerRace(race)
    assert(UnitFactionGroup('player') == faction)
    assert(PlayerFrame:IsEventRegistered('UNIT_FACTION'))
    local icon = PlayerFrame.PlayerFrameContent.PlayerFrameContentMain.PvpBackgroundIcon
    A_Admin.SetPvPEnabled(false); A_Admin.AdvanceTime(.6)
    assert(not icon:IsVisible() and not UnitIsPVP('player'))
    local timer = IsPVPTimerRunning()
    local target = UnitIsPVP('target')
    A_Admin.SetPvPEnabled(true); A_Admin.AdvanceTime(.6)
    assert(icon:IsVisible() and icon:GetAtlas() == 'UI-HUD-UnitFrame-SmallCircle-'..faction,
        'original faction badge hidden or incorrect')
    assert(GetPVPDesired() and UnitIsPVP('player'), 'supplied actual flag missing')
    A_Admin.SetPvPEnabled(false); A_Admin.AdvanceTime(.6)
    assert(not UnitIsPVP('player') and not GetPVPDesired() and not icon:IsVisible())
    assert(IsPVPTimerRunning() == timer and UnitIsPVP('target') == target)
"#;
#[test]
fn audit55_fireball_possession_show() {
    replay(
        r#"local spell, title, texture, initial = 133, 'Fireball', [[Interface\Icons\Spell_Fire_FlameBolt]], false"#,
        AUDIT55_POSSESS,
    );
}
#[test]
fn audit55_frostbolt_possession_hide() {
    replay(
        r#"local spell, title, texture, initial = 116, 'Frostbolt', [[Interface\Icons\Spell_Frost_FrostBolt02]], true"#,
        AUDIT55_POSSESS,
    );
}
const AUDIT55_POSSESS: &str = r#"
    SetCVar('UberTooltips', '1')
    A_Admin.SetPossessActionSlot(1, texture, spell, true)
    A_Admin.SetPossessBarVisible(initial)
    A_Admin.FireEvent('UPDATE_POSSESS_BAR'); A_Admin.AdvanceTime(.6)
    local bar = PossessActionBar
    local button = bar.actionButtons[1]
    local function verifyHover()
        button:GetScript('OnEnter')(button, true)
        assert(GameTooltip:IsVisible() and GameTooltip:GetOwner() == button)
        assert(GameTooltip:GetLeftLine(1):GetText() == title)
        button:GetScript('OnLeave')(button)
    end
    assert(bar:IsVisible() == initial and button:IsVisible() == initial)
    if initial then verifyHover() end
    A_Admin.SetPossessBarVisible(not initial); A_Admin.AdvanceTime(.6)
    assert(C_ActionBar.IsPossessBarVisible() == not initial)
    assert(select(2, GetPossessInfo(1)) == spell)
    assert(bar:IsVisible() == not initial and button:IsVisible() == not initial,
        'stale possession bar or button for '..spell)
    if not initial then verifyHover() end
"#;
