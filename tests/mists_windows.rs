//! Buttons of the original Mists windows that call functions of the Classic clients only.
#![cfg(feature = "client-mists")]

use crate::common::panel_fixtures::{clear_recorded_lua_errors, recorded_lua_errors};
use wow_ui_sim::lua_api::WowLuaEnv;

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

const HUNTER: i32 = 3;

fn mists_env() -> WowLuaEnv {
    let env = selected_game_ui::load_selected_game_ui("", &[]);
    clear_recorded_lua_errors(&env);
    env
}

fn run(env: &WowLuaEnv, script: &str) {
    env.exec(script).unwrap();
    env.process_timers().unwrap();
    assert_eq!(recorded_lua_errors(env), Vec::<String>::new());
}

fn hunter_env() -> WowLuaEnv {
    let env = mists_env();
    env.state().borrow_mut().player.class_index = HUNTER;
    env
}

const OPEN_PET_TAB: &str = "
    ToggleTalentFrame()
    PlayerTalentFrameTab4:Click()
    PetTab = PlayerTalentFramePetSpecialization
    assert(PetTab:IsVisible())
";

#[test]
fn the_pet_tab_lists_the_three_pet_specializations() {
    let env = hunter_env();
    run(&env, OPEN_PET_TAB);
    run(
        &env,
        r#"
        local expected = {
            { 'Ferocity', DAMAGER, 'Rabid' },
            { 'Tenacity', TANK, 'Last Stand' },
            { 'Cunning', DAMAGER, 'Roar of Sacrifice' },
        }
        for index, row in ipairs(expected) do
            local button = PetTab['specButton' .. index]
            assert(button.specName:GetText() == row[1], button.specName:GetText())
            assert(button.roleName:GetText() == row[2], button.roleName:GetText())
            button:Click()
            local ability = PetTab.spellsScroll.child.abilityButton1
            assert(ability.name:GetText() == row[3], tostring(ability.name:GetText()))
        end
        assert(not PetTab.specButton4:IsShown())
        assert(not PetTab.learnButton:IsEnabled(), 'no pet, nothing to learn')
        "#,
    );
}

#[test]
fn a_summoned_pet_learns_a_specialization() {
    let env = hunter_env();
    run(
        &env,
        "A_Admin.SetPet({ icon = 'icon', name = 'Wolf', level = 90, healthMax = 100 })",
    );
    run(&env, OPEN_PET_TAB);
    run(
        &env,
        r#"
        assert(IsPetActive())
        assert(C_SpecializationInfo.GetSpecialization(nil, true, 1) == nil)
        PlayerSpec = C_SpecializationInfo.GetSpecialization()
        PetTab.specButton2:Click()
        PetTab.learnButton:Click()
        assert(StaticPopup1.which == 'CONFIRM_LEARN_SPEC')
        StaticPopup1Button1:Click()
        "#,
    );
    run(
        &env,
        r#"
        assert(C_SpecializationInfo.GetSpecialization(nil, true, 1) == 2)
        assert(PetTab.specButton2.learnedTex:IsShown(), 'the window marks the choice')
        assert(not PetTab.learnButton:IsEnabled())
        assert(C_SpecializationInfo.GetSpecialization() == PlayerSpec, 'the player keeps the choice')
        "#,
    );
    run(
        &env,
        r#"
        A_Admin.SetPet({ icon = 'icon', name = 'Bear', level = 90, healthMax = 100 })
        assert(C_SpecializationInfo.GetSpecialization(nil, true, 1) == nil, 'a new pet has no choice')
        "#,
    );
}

#[test]
fn a_dragged_pet_ability_is_on_the_cursor() {
    let env = hunter_env();
    run(
        &env,
        "A_Admin.SetPet({ icon = 'icon', name = 'Wolf', level = 90, healthMax = 100 })",
    );
    run(&env, OPEN_PET_TAB);
    run(
        &env,
        r#"
        local ability = PetTab.spellsScroll.child.abilityButton1
        assert(not ability.disabled)
        ability:GetScript('OnDragStart')(ability)
        local kind, _, _, spellID = GetCursorInfo()
        assert(kind == 'spell' and spellID == ability.spellID, tostring(kind) .. tostring(spellID))
        "#,
    );
}

#[test]
fn the_challenges_tab_opens_at_the_maximum_level() {
    let env = mists_env();
    run(
        &env,
        r#"
        A_Admin.SetChallengeModeMapInfo(2, {name = 'Temple', id = 2, timeLimit = 1800, texture = 123, backgroundTexture = 456, mapID = 960})
        A_Admin.SetPlayerLevel(89)
        PVEFrame_ToggleFrame('GroupFinderFrame')
        assert(not PVEFrameTab3:IsShown(), 'below the maximum level')
        PVEFrame_ToggleFrame()
        A_Admin.SetPlayerLevel(90)
        PVEFrame_ToggleFrame('GroupFinderFrame')
        PVEFrameTab3:Click()
        assert(ChallengesFrame:IsVisible())
        ChallengesFrameDungeonButton1:Click()
        "#,
    );
    run(
        &env,
        r#"
        assert(ChallengesFrame.details.MapName:GetText() == ChallengesFrameDungeonButton1.text:GetText())
        assert(ChallengesFrame.details.RecordTime:GetText() == CHALLENGES_NO_TIME)
        "#,
    );
}

/// The stock window writes the times, the members in the tooltips and the rewards of each medal.
#[test]
fn the_challenges_window_shows_the_records_and_the_rewards_of_a_map() {
    let env = mists_env();
    // The medal limits of the maps; without them the window updates no reward row.
    env.state().borrow_mut().populate_shipped_scenario();
    run(
        &env,
        r#"
        A_Admin.SetChallengeModeMapInfo(2, {name = 'Temple', id = 2, timeLimit = 1800, texture = 123, backgroundTexture = 456, mapID = 960})
        A_Admin.SetPlayerLevel(90)
        PVEFrame_ToggleFrame('GroupFinderFrame')
        PVEFrameTab3:Click()
        for i = 1, ChallengesFrame.numMaps do
            local button = _G['ChallengesFrameDungeonButton' .. i]
            if button.mapID == 960 then button:Click() end
        end
        assert(ChallengesFrame.selectedMapID == 960)
        local details = ChallengesFrame.details
        assert(details.GuildTime:GetText() == CHALLENGES_NO_TIME)
        assert(details.RealmTime:GetText() == CHALLENGES_NO_TIME)
        assert(not ChallengesFrame.RewardRow5.Reward1:IsShown())

        A_Admin.SetChallengeBestTime('guild', 2, {durationMs = 754200, members = {
            {name = 'Anna', classID = 2, specializationID = 70},
            {name = 'Bert', classID = 8, specializationID = 0},
        }})
        A_Admin.SetChallengeBestTime('realm', 2, {durationMs = 600000, members = {
            {name = 'Cora', classID = 1, specializationID = 71},
        }})
        A_Admin.SetChallengeMapRewards(2, 5, {
            {id = 395, quantity = 120, isCurrency = true},
            {id = 6948, quantity = 1, isCurrency = false},
        })
        assert(details.GuildTime:GetText() == GetTimeStringFromSeconds(755), details.GuildTime:GetText())
        assert(details.RealmTime:GetText() == GetTimeStringFromSeconds(600), details.RealmTime:GetText())

        ChallengesFrameGuild_OnEnter(details)
        assert(GameTooltipTextLeft1:GetText() == CHALLENGE_MODE_GUILD_BEST)
        assert(GameTooltipTextLeft2:GetText():find('^Anna %- .*Retribution.*Paladin'), GameTooltipTextLeft2:GetText())
        assert(GameTooltipTextLeft3:GetText():find('^Bert %- .*Mage'), GameTooltipTextLeft3:GetText())
        ChallengesFrameRealm_OnEnter(details)
        assert(GameTooltipTextLeft1:GetText() == CHALLENGE_MODE_REALM_BEST)
        assert(GameTooltipTextLeft2:GetText():find('^Cora %- .*Arms.*Warrior'), GameTooltipTextLeft2:GetText())

        ChallengesFrame_Update(ChallengesFrame, 960)
        local row = ChallengesFrame.RewardRow5
        assert(row.Reward1:IsShown() and row.Reward2:IsShown())
        assert(row.Reward1.Count:GetText() == '120' and row.Reward1.isCurrency == true)
        assert((row.Reward2.Count:GetText() or '') == '' and row.Reward2.itemID == 6948)
        assert(row.Reward1.Icon:GetTexture() and row.Reward2.Icon:GetTexture())
        assert(not ChallengesFrame.RewardRow4.Reward1:IsShown())
        assert(select(2, C_ChallengeMode.GetChallengeMapRewardInfo(960, 5, 1)) == 'Hearthstone')
        assert(C_ChallengeMode.GetNumChallengeMapRewards(2, 5) == 0, 'a challenge ID is not a map ID')
        assert(C_ChallengeMode.GetChallengeGuildBestTimeInfo(2) == nil)
        "#,
    );
}

#[test]
fn the_banner_of_a_new_level_lists_the_new_spells() {
    const PALADIN: i32 = 2;
    let env = mists_env();
    env.state().borrow_mut().player.class_index = PALADIN;
    run(
        &env,
        r#"
        A_Admin.FireEvent('PLAYER_LEVEL_UP', 72, 0, 0, 0, 0, 0, 0, 0, 0, 0)
        assert(LevelUpDisplay:IsShown())
        local spells = {}
        for _, unlock in ipairs(LevelUpDisplay.unlockList) do
            if unlock.entryType == 'spell' then
                table.insert(spells, unlock.text)
            end
        end
        assert(#spells == 1 and spells[1] == 'Avenging Wrath', table.concat(spells, ', '))
        assert(select('#', GetCurrentLevelSpells(73)) == 0)
        "#,
    );
}

#[test]
fn the_banner_of_a_new_level_lists_a_general_spell_once_as_a_feature() {
    const DEATH_KNIGHT: i32 = 6;
    let env = mists_env();
    env.state().borrow_mut().player.class_index = DEATH_KNIGHT;
    run(
        &env,
        r#"
        local RUNEFORGING = 53428
        assert(select('#', GetCurrentLevelFeatures('55')) == 1 and GetCurrentLevelFeatures(55) == RUNEFORGING)
        assert(select('#', GetCurrentLevelFeatures(54)) == 0)
        assert(not tContains({ GetCurrentLevelSpells(55) }, RUNEFORGING))
        for _, call in ipairs({ GetCurrentLevelFeatures, GetCurrentLevelSpells }) do
            local ok, message = pcall(call, {})
            assert(not ok and message:find('Usage: GetCurrentLevelSpells(level)', 1, true), message)
        end
        A_Admin.FireEvent('PLAYER_LEVEL_UP', 55, 0, 0, 0, 0, 0, 0, 0, 0, 0)
        local rows = {}
        for _, unlock in ipairs(LevelUpDisplay.unlockList) do
            if unlock.text == GetSpellInfo(RUNEFORGING) then table.insert(rows, unlock.subText) end
        end
        assert(#rows == 1 and rows[1] == LEVEL_UP_FEATURE, table.concat(rows, ', '))
        "#,
    );
}

#[test]
fn a_pandaren_joins_a_faction_once() {
    let env = mists_env();
    run(
        &env,
        r#"
        local PANDAREN = 12
        A_Admin.SetPlayerRace(PANDAREN)
        assert(UnitFactionGroup('player') == 'Neutral')
        Results = {}
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('NEUTRAL_FACTION_SELECT_RESULT')
        listener:SetScript('OnEvent', function(_, _, success) table.insert(Results, success) end)
        A_Admin.FireEvent('SHOW_FACTION_SELECT_UI')
        assert(DestinyFrame:IsShown())
        DestinyHordeButton:Click()
        assert(not DestinyFrame:IsShown())
        "#,
    );
    run(
        &env,
        r#"
        assert(#Results == 1 and Results[1] == true)
        assert(UnitFactionGroup('player') == 'Horde')
        NeutralPlayerSelectFaction(2)
        "#,
    );
    run(
        &env,
        r#"
        assert(#Results == 2 and Results[2] == false, 'the choice is final')
        assert(UnitFactionGroup('player') == 'Horde')
        "#,
    );
}

#[test]
fn the_eclipse_bar_of_a_balance_druid_follows_the_energy() {
    const DRUID: i32 = 11;
    const BALANCE: i32 = 1;
    let env = mists_env();
    env.state().borrow_mut().player.class_index = DRUID;
    env.state().borrow_mut().player.active_spec_index = BALANCE;
    run(
        &env,
        r#"
        EclipseBarFrame:UpdateShown()
        assert(EclipseBarFrame:IsShown())
        assert(UnitPowerMax('player', Enum.PowerType.Balance) == 100)
        A_Admin.SetPlayerPower(-50, 100, Enum.PowerType.Balance)
        EclipseBarFrame:Update()
        local _, _, _, x = EclipseBarFrame.marker:GetPoint(1)
        assert(math.abs(x + ECLIPSE_BAR_TRAVEL / 2) < 0.01, x)

        assert(GetEclipseDirection() == 'none')
        A_Admin.SetEclipseDirection('sun')
        assert(GetEclipseDirection() == 'sun')
        local _, top = EclipseBarFrame.marker:GetTexCoord()
        assert(math.abs(top - ECLIPSE_MARKER_COORDS.sun[3]) < 0.001, top)
        assert(not pcall(A_Admin.SetEclipseDirection, 'east'))
        "#,
    );
}

#[test]
fn class_resources_are_not_the_mana_of_the_player() {
    run(
        &mists_env(),
        r#"
        local maxima = { BurningEmbers = 40, DemonicFury = 1000, ShadowOrbs = 3 }
        for name, maximum in pairs(maxima) do
            local power = Enum.PowerType[name]
            assert(UnitPower('player', power) == 0, name)
            assert(UnitPowerMax('player', power) == maximum, name)
        end
        "#,
    );
}

#[test]
fn a_glyph_is_replaced_and_removed_through_its_popups() {
    let env = mists_env();
    run(
        &env,
        r#"
        A_Admin.SetPlayerLevel(90)
        A_Admin.AddBagItem(0, 16, 79249, 2)
        ToggleTalentFrame()
        PlayerTalentFrame_ShowGlyphFrame()
        assert(GlyphFrame:IsVisible())
        Events = {}
        local listener = CreateFrame('Frame')
        for _, event in ipairs({'GLYPH_ADDED', 'GLYPH_UPDATED', 'GLYPH_REMOVED'}) do
            listener:RegisterEvent(event)
        end
        listener:SetScript('OnEvent', function(_, event, id) table.insert(Events, event .. id) end)

        function ClickListRow(glyph)
            for _, button in ipairs(GlyphFrame.scrollFrame.buttons) do
                if button:IsShown() and button.glyphID == glyph then
                    return button:Click('LeftButton')
                end
            end
            error('no row for ' .. glyph)
        end
        ClickListRow(188) -- Avenging Wrath, major
        assert(HasPendingGlyphCast() and SpellIsTargeting())
        assert(GetPendingGlyphInfo() == 'Glyph of Avenging Wrath', GetPendingGlyphInfo())
        assert(select('#', GlyphMatchesSocket(1)) == 0 and GlyphMatchesSocket(2))
        GlyphFrameGlyph1:Click('LeftButton')
        assert(HasPendingGlyphCast(), 'a minor socket does not take it')
        GlyphFrameGlyph2:Click('LeftButton')
        assert(select(6, GetGlyphSocketInfo(2)) == 188)
        assert(not HasPendingGlyphCast())

        ClickListRow(188)
        assert(not HasPendingGlyphCast(), 'one socket for each glyph')
        ClickListRow(701) -- Beacon of Light, major
        GlyphFrameGlyph2:Click('LeftButton')
        assert(StaticPopup_Visible('CONFIRM_GLYPH_PLACEMENT'))
        StaticPopup1Button1:Click()
        assert(select(6, GetGlyphSocketInfo(2)) == 701)
        assert(not HasPendingGlyphCast() and C_Item.GetItemCount(79249) == 1)
        "#,
    );
    run(
        &env,
        r#"
        A_Admin.SetShiftKeyDown(true)
        GlyphFrameGlyph2:Click('RightButton')
        A_Admin.SetShiftKeyDown(false)
        assert(StaticPopup_Visible('CONFIRM_REMOVE_GLYPH'))
        StaticPopup1Button1:Click()
        assert(select(6, GetGlyphSocketInfo(2)) == nil)
        assert(C_Item.GetItemCount(79249) == 0)
        assert(table.concat(Events, ' ') == 'GLYPH_ADDED2 GLYPH_UPDATED2 GLYPH_REMOVED2', table.concat(Events, ' '))
        "#,
    );
}

/// Consecration, which the Glyph of Consecration replaces (clean room answer 638).
const GLYPH_OVERRIDE: &str = "
    BASE, REPLACEMENT, GLYPH_SPELL = 26573, 116467, 54928
    GLYPH, OTHER_GLYPH = 189, 188
    A_Admin.SetPlayerLevel(90)
    A_Admin.AddBagItem(0, 16, 79249, 2)
    A_Admin.SetActionSlot(1, BASE)
    GameTooltip:HookScript('OnTooltipSetSpell', function() TooltipScripts = TooltipScripts + 1 end)
    TooltipScripts = 0
    function Place(glyph)
        CastGlyphByID(glyph)
        assert(PlaceGlyphInSocket(2) == true)
    end
    function LastLine(method, ...)
        GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
        GameTooltip[method](GameTooltip, ...)
        return _G['GameTooltipTextLeft' .. GameTooltip:NumLines()]:GetText()
    end
    function Check(spell)
        assert(select(2, GetActionInfo(1)) == spell, 'action')
        assert(C_SpellBook.FindSpellOverrideByID(BASE) == spell, 'override')
        local base = spell == REPLACEMENT and BASE or REPLACEMENT
        assert(C_SpellBook.FindBaseSpellByID(REPLACEMENT) == base, 'base')
        local slot = FindSpellBookSlotBySpellID(BASE)
        assert(select(2, GetSpellBookItemInfo(slot, 'spell')) == BASE, 'book item')
        local text = LastLine('SetSpellByID', spell)
        assert(LastLine('SetAction', 1) == text, 'action tooltip')
        TooltipScripts = 0
        assert(LastLine('SetSpellBookItem', slot, 'spell') == text, 'book tooltip')
        assert(TooltipScripts == 1, 'one OnTooltipSetSpell')
        local name, id = GameTooltip:GetSpell()
        assert(name == 'Consecration' and id == spell, 'GetSpell of the book tooltip')
        LastLine('SetSpellByID', BASE)
        assert(select(2, GameTooltip:GetSpell()) == spell, 'GetSpell of the numeric base')
        assert(C_SpellBook.IsSpellKnown(BASE))
        assert(not C_SpellBook.IsSpellKnown(REPLACEMENT))
        assert(not C_SpellBook.IsSpellKnown(GLYPH_SPELL))
    end
";

#[test]
fn a_glyph_replaces_a_known_spell_while_a_socket_has_it() {
    let env = mists_env();
    run(&env, GLYPH_OVERRIDE);
    run(
        &env,
        r#"
        assert(LastLine('SetSpellByID', BASE) ~= LastLine('SetSpellByID', REPLACEMENT))
        assert(C_Spell.GetOverrideSpell == nil and C_SpellBook.GetOverrideSpell == nil)
        Place(OTHER_GLYPH)
        Check(BASE)
        Place(GLYPH)
        Check(REPLACEMENT)
        RemoveGlyphFromSocket(2)
        Check(BASE)

        Place(GLYPH)
        Check(REPLACEMENT)
        A_Admin.SetPlayerLevel(33) -- the player learns the base at level 34
        assert(not C_SpellBook.IsSpellKnown(BASE))
        assert(C_SpellBook.FindSpellOverrideByID(BASE) == BASE, 'unknown base')
        "#,
    );
}

#[test]
fn each_way_to_cast_a_spell_casts_the_one_of_its_glyph() {
    let env = mists_env();
    run(&env, "A_Admin.SetManualClock(100)");
    run(&env, GLYPH_OVERRIDE);
    run(
        &env,
        r#"
        local cast
        local listener = CreateFrame('Frame')
        listener:RegisterUnitEvent('UNIT_SPELLCAST_SUCCEEDED', 'player')
        listener:SetScript('OnEvent', function(_, _, _, _, spell) cast = spell end)
        local ways = {
            slot = function() UseAction(1) end,
            name = function() CastSpellByName('Consecration') end,
            id = function() CastSpellByID(BASE) end,
            book = function() CastSpell(FindSpellBookSlotBySpellID(BASE), 'spell') end,
        }
        local function CheckCasts(spell)
            for way, use in pairs(ways) do
                A_Admin.AdvanceTime(60) -- the cooldown of the last cast ends
                cast = nil
                use()
                A_Admin.AdvanceTime(.1)
                assert(cast == spell, way .. ' ' .. tostring(cast))
            end
        end
        CheckCasts(BASE)
        Place(GLYPH)
        CheckCasts(REPLACEMENT)
        "#,
    );
}

#[test]
fn a_glyph_override_sends_its_events_when_it_starts_and_when_it_ends() {
    let env = mists_env();
    run(&env, GLYPH_OVERRIDE);
    run(&env, "A_Admin.SetActionSlot(3, BASE) Place(OTHER_GLYPH)");
    env.fire_on_update(0.016).unwrap();
    run(
        &env,
        r#"
        Seen = {}
        local listener = CreateFrame('Frame')
        for _, event in ipairs({
            'GLYPH_ADDED', 'GLYPH_UPDATED', 'GLYPH_REMOVED', 'ACTIONBAR_SLOT_CHANGED',
            'SPELL_UPDATE_ICON', 'SPELLS_CHANGED',
        }) do
            listener:RegisterEvent(event)
        end
        listener:SetScript('OnEvent', function(_, event, id)
            table.insert(Seen, id and event .. id or event)
        end)
        function ExpectAfter(glyphEvent)
            local seen = table.concat(Seen, ' ')
            local rest = ' ACTIONBAR_SLOT_CHANGED1 ACTIONBAR_SLOT_CHANGED3'
                .. ' SPELL_UPDATE_ICON26573 SPELLS_CHANGED'
            assert(seen == glyphEvent .. rest, seen)
            Seen = {}
        end
        Place(GLYPH)
        "#,
    );
    env.fire_on_update(0.016).unwrap();
    run(
        &env,
        "ExpectAfter('GLYPH_UPDATED2') RemoveGlyphFromSocket(2)",
    );
    env.fire_on_update(0.016).unwrap();
    env.fire_on_update(0.016).unwrap();
    run(&env, "ExpectAfter('GLYPH_REMOVED2')");
}

#[test]
fn a_waiting_glyph_ends_with_stop_targeting() {
    run(
        &mists_env(),
        r#"
        CastGlyphByID(188)
        assert(HasPendingGlyphCast())
        SpellStopTargeting()
        assert(not HasPendingGlyphCast() and GetPendingGlyphInfo() == nil)
        assert(PlaceGlyphInSocket(2) == false)
        "#,
    );
}

/// Glyph 188 is a major one.
#[test]
fn a_refused_socket_reports_its_error() {
    run(
        &mists_env(),
        r#"
        A_Admin.SetPlayerLevel(50)
        local message
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('UI_ERROR_MESSAGE')
        listener:SetScript('OnEvent', function(_, _, _, text) message = text end)
        local function refuse(socket, count, text)
            message = nil
            local answer = {PlaceGlyphInSocket(socket)}
            assert(#answer == count and not answer[1], socket .. ': ' .. #answer)
            assert(message == text, socket .. ': ' .. tostring(message))
            assert(HasPendingGlyphCast())
        end
        CastGlyphByID(188)
        assert(GlyphMatchesSocket(6), 'the type of a closed socket')
        refuse(6, 1, SPELL_FAILED_GLYPH_SOCKET_LOCKED)
        refuse(1, 1, SPELL_FAILED_INVALID_GLYPH)
        assert(PlaceGlyphInSocket(2))
        CastGlyphByID(188)
        assert(GlyphMatchesSocket(4), 'the type with a glyph of another socket')
        refuse(4, 1, SPELL_FAILED_UNIQUE_GLYPH)
        CastGlyphByID(701)
        A_Admin.SetPlayerLevel(86) -- the reagent of this level is not in the bags
        refuse(2, 0, nil)
        assert(select(6, GetGlyphSocketInfo(2)) == 188)
        "#,
    );
}

/// Clean-room answer 414, part 4.2.
#[test]
fn a_socket_function_takes_one_number() {
    run(
        &mists_env(),
        r#"
        for _, name in ipairs({'PlaceGlyphInSocket', 'RemoveGlyphFromSocket'}) do
            for _, call in ipairs({function() _G[name]() end, function() _G[name]({}) end}) do
                local ok, message = pcall(call)
                assert(not ok and message:find('Usage: ' .. name, 1, true), tostring(message))
            end
            assert(select('#', _G[name](0)) == 0 and select('#', _G[name](7)) == 0, name)
        end
        CastGlyphByID(188)
        assert(PlaceGlyphInSocket(2.9) == true)
        assert(select(6, GetGlyphSocketInfo(2)) == 188)
        "#,
    );
}

#[test]
fn use_glyph_follows_each_change_of_the_waiting_glyph() {
    run(
        &mists_env(),
        r#"
        local waiting = {}
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('USE_GLYPH')
        listener:SetScript('OnEvent', function(_, _, number)
            assert(number == 0)
            table.insert(waiting, GetPendingGlyphInfo() or 'none')
        end)
        CastGlyphByID(188)
        SpellStopTargeting()
        assert(table.concat(waiting, ', ') == 'Glyph of Avenging Wrath, none', table.concat(waiting, ', '))
        "#,
    );
}

/// The Paladin has 33 major and 12 minor glyphs.
#[test]
fn the_glyph_list_has_two_groups_and_filters() {
    run(
        &mists_env(),
        r#"
        local function header(index)
            local name, kind, flag = GetGlyphInfo(index)
            assert(name ~= 'header' or flag == kind)
            return name == 'header' and kind
        end
        assert(GetNumGlyphs() == 47 and header(1) == 1 and header(35) == 2, GetNumGlyphs())
        assert(GetGlyphInfo(2) == 'Glyph of Avenging Wrath')
        ToggleGlyphFilter(1)
        assert(not IsGlyphFlagSet(1) and GetNumGlyphs() == 14 and header(2) == 2)
        assert(GetGlyphInfo(15) == 'Glyph of Avenging Wrath', 'a hidden row follows the visible ones')
        assert(GetGlyphInfo(48) == nil)
        ToggleGlyphFilter(1)
        SetGlyphNameFilter('AVENG')
        assert(GetNumGlyphs() == 4, GetNumGlyphs()) -- Avenging Wrath, the Falling Avenger
        SetGlyphNameFilter('')
        assert(GetNumGlyphs() == 47)
        for choice, count in ipairs({35, 14, 2, 47}) do
            SetGlyphFilter(true, true, choice)
            assert(GetNumGlyphs() == count, choice .. ': ' .. GetNumGlyphs())
        end
        SetGlyphFilter(false, true, 4)
        assert(GetNumGlyphs() == 2, 'the player knows each glyph')
        ToggleGlyphFilter(24)
        assert(not IsGlyphFlagSet(16), 'a mask with one set flag is cleared')
        ToggleGlyphFilter(24)
        assert(GetNumGlyphs() == 47)
        "#,
    );
}

/// `GlyphSlot` 21 is the first major socket. The client takes the row of the list for a socket.
#[test]
fn a_glyph_link_names_the_record_of_its_socket() {
    run(
        &mists_env(),
        r#"
        local link = '|cff66bbff|Hglyph:21:188|h[Glyph of Avenging Wrath]|h|r'
        assert(C_GlyphInfo.GetGlyphLink(2, 188) == link, C_GlyphInfo.GetGlyphLink(2, 188))
        assert(select(6, GetGlyphInfo(2)) == link, select(6, GetGlyphInfo(2)))
        assert(select(6, GetGlyphInfo(7)) == '')
        "#,
    );
}

#[test]
fn glyph_sockets_open_in_pairs() {
    run(
        &mists_env(),
        r#"
        for level, open in pairs({[24] = 0, [25] = 2, [50] = 4, [74] = 4, [75] = 6}) do
            A_Admin.SetPlayerLevel(level)
            for socket = 1, GetNumGlyphSockets() do
                local enabled, kind = GetGlyphSocketInfo(socket)
                assert(enabled == (socket <= open), level .. ' ' .. socket)
                assert(kind == (socket % 2 == 1 and 2 or 1))
            end
        end
        "#,
    );
}

const OPEN_WAR_GAMES: &str = "
    TogglePVPFrame()
    PVPQueueFrame.CategoryButton3:Click()
    assert(WarGamesQueueFrame:IsVisible())
    WarGameRows = WarGamesQueueFrame.scrollFrame.buttons
    function WarGameIds()
        local ids = {}
        for index = 1, GetNumWarGameTypes() do
            local name, _, _, id = GetWarGameTypeInfo(index)
            table.insert(ids, name == 'header' and 'h' or id)
        end
        return table.concat(ids, ' ')
    end
";

/// Clean room answer 534: the rows of level 70 by the fewest players and the ID, with the
/// random battleground (32) and all arenas (6) last.
#[test]
fn war_games_list_has_the_rows_of_the_level_of_the_player() {
    let env = mists_env();
    env.exec("A_Admin.SetPlayerLevel(70)").unwrap();
    run(&env, OPEN_WAR_GAMES);
    run(
        &env,
        r#"
        assert(WarGameIds() == 'h 2 3 7 9 1 32 h 4 5 8 10 6', WarGameIds())
        assert(select('#', GetWarGameTypeInfo(1)) == 3)
        assert(select('#', GetWarGameTypeInfo(2)) == 10)
        assert(select('#', GetWarGameTypeInfo(0)) == 0)
        assert(select('#', GetWarGameTypeInfo(14)) == 0)
        assert(WarGameRows[1].Header:IsShown())
        assert(WarGameRows[1].Header.NameText:GetText() == BATTLEGROUND)
        assert(WarGameRows[2].Entry.NameText:GetText() == 'Warsong Gulch')
        assert(WarGameRows[2].Entry.InfoText:GetText() == WARGAME_MINIMUM:format(5, 5))
        "#,
    );
}

#[test]
fn a_collapsed_war_game_group_hides_the_selected_row_and_keeps_the_selection() {
    let env = mists_env();
    env.exec("A_Admin.SetPlayerLevel(70)").unwrap();
    run(&env, OPEN_WAR_GAMES);
    run(
        &env,
        r#"
        assert(GetSelectedWarGameType() == 0)
        WarGameRows[3].Entry:Click()
        assert(GetSelectedWarGameType() == 3)
        assert(WarGameRows[3].Entry.SelectedTexture:IsShown())
        assert(not WarGameStartButton:IsEnabled())
        assert(WarGameStartButton_GetErrorTooltip() == WARGAME_REQ_LEADER
            or WarGameStartButton_GetErrorTooltip() == WARGAME_REQ_TARGET)

        WarGameRows[1].Header:Click()
        assert(WarGameIds() == 'h h 4 5 8 10 6', WarGameIds())
        assert(select(3, GetWarGameTypeInfo(1)) == true)
        assert(GetSelectedWarGameType() == 0)

        WarGameRows[1].Header:Click()
        assert(GetSelectedWarGameType() == 3)
        "#,
    );
}

#[test]
fn a_war_game_request_without_a_target_gives_the_client_error() {
    let env = mists_env();
    run(
        &env,
        r#"
        ClearTarget()
        Errors = {}
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('UI_ERROR_MESSAGE')
        listener:SetScript('OnEvent', function(_, _, _, text) table.insert(Errors, text) end)
        StartWarGame('target', 'Warsong Gulch')
        assert(#Errors == 1 and Errors[1] == ERR_GENERIC_NO_TARGET)
        "#,
    );
}

#[test]
fn a_war_game_challenge_is_answered_through_its_popup() {
    let env = mists_env();
    for button in ["Accept", "Decline"] {
        let script = format!(
            "A_Admin.FireEvent('WARGAME_REQUESTED', 'Rival', 'Warsong Gulch', 60, false)
            assert(PVPFramePopup:IsShown())
            PVPFramePopup{button}Button:Click()
            assert(not PVPFramePopup:IsShown())"
        );
        run(&env, &script);
    }
}

/// The buttons of the rated page need a season and a full group; the minimap menu reads the
/// team size, the rated flag and the queue type.
#[test]
fn the_rated_page_queues_an_arena_team_and_a_battleground_group() {
    let env = mists_env();
    run(
        &env,
        r#"
        A_Admin.SetPlayerLevel(90)
        A_Admin.SetCurrentArenaSeason(15)
        A_Admin.SetPartySize(1)
        TogglePVPFrame()
        PVPQueueFrame.CategoryButton2:Click()
        assert(ConquestQueueFrame:IsVisible())
        ConquestQueueFrame.Arena2v2:Click()
        assert(ConquestQueueFrame.JoinButton:IsEnabled(), ConquestQueueFrame.JoinButton.tooltip)
        ConquestQueueFrame.JoinButton:Click()
        local status, _, _, _, _, size, rated, _, _, kind = GetBattlefieldStatus(1)
        assert(status == 'queued' and size == 2 and rated and kind == 'ARENA')

        A_Admin.SetPartySize(9)
        ConquestQueueFrame.RatedBG:Click()
        assert(ConquestQueueFrame.JoinButton:IsEnabled(), ConquestQueueFrame.JoinButton.tooltip)
        ConquestQueueFrame.JoinButton:Click()
        status, _, _, _, _, size, rated, _, _, kind = GetBattlefieldStatus(1)
        assert(status == 'queued' and size == 0 and rated and kind == 'BATTLEGROUND')
        "#,
    );
}

#[test]
fn the_bonus_page_queues_for_wintergrasp() {
    let env = mists_env();
    run(
        &env,
        r#"
        A_Admin.SetPlayerLevel(90)
        A_Admin.SetPartySize(0)
        TogglePVPFrame()
        HonorQueueFrame_SetType('bonus')
        local empty = {GetWorldPVPQueueStatus(1)}
        assert(empty[1] == 'none' and empty[2] == nil and empty[3] == 0 and empty[4] == 0)
        assert(select('#', GetWorldPVPQueueStatus(1)) == 7)
        assert(select('#', GetWorldPVPQueueStatus(0)) == 0)
        assert(select('#', GetWorldPVPQueueStatus(3)) == 0)
        local slots = {}
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('UPDATE_BATTLEFIELD_STATUS')
        listener:SetScript('OnEvent', function(_, _, slot) table.insert(slots, slot) end)
        HonorQueueFrame.BonusFrame.WorldPVP1Button:Click()
        assert(HonorQueueFrame.SoloQueueButton:IsEnabled())
        HonorQueueFrame.SoloQueueButton:Click()
        local status, name, id, left, _, waited = GetWorldPVPQueueStatus(1)
        assert(status == 'queued' and name == 'Wintergrasp' and id == 1089 and left == 0)
        assert(waited < GetTime() * 1000, 'the wait, not the present tick')
        assert(#slots == 1 and slots[1] == 1)
        assert(GetWorldPVPQueueStatus(2) == 'none')
        "#,
    );
}

#[test]
fn an_offered_world_battlefield_is_joined_through_its_popup() {
    for (is_auto, popup) in [
        (false, "ON_WORLD_PVP_QUEUE"),
        (true, "ON_BATTLEFIELD_AUTO_QUEUE"),
    ] {
        let env = mists_env();
        let script = format!(
            "A_Admin.SetPartySize(0)
            A_Admin.OfferWorldPVPQueue(1116, {is_auto})
            local _, dialog = StaticPopup_Visible('{popup}')
            local text = WORLD_PVP_INVITED_WARMUP:format('Tol Barad')
            assert(dialog:GetTextFontString():GetText() == text)
            assert(not dialog:GetButton2():IsEnabled(), 'no group')
            dialog:GetButton1():Click()
            assert(select(3, GetWorldPVPQueueStatus(1)) == 1116)"
        );
        run(&env, &script);
    }
}

#[test]
fn the_dungeon_finder_gets_its_locks_from_the_reply_to_its_request() {
    let env = mists_env();
    {
        // The requests of the startup must not use up the throttle.
        let requests = &mut env.state().borrow_mut().lfd_lock_requests;
        *requests = Default::default();
        requests.connection_present = true;
    }
    run(
        &env,
        r#"
        LockReplies = 0
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('LFG_LOCK_INFO_RECEIVED')
        listener:SetScript('OnEvent', function() LockReplies = LockReplies + 1 end)
        PVEFrame_ShowFrame('GroupFinderFrame', LFDParentFrame)
        assert(LFDQueueFrame:IsVisible())
        assert(LockReplies == 0, 'a request has no reply in the same call')
        "#,
    );
    run(
        &env,
        r#"
        assert(LockReplies == 1, 'the player and the party request have one reply')
        assert(type(LFGLockList) == 'table')
        LFDQueueFrame_SetType('specific')
        assert(LFDQueueFrameSpecific:IsVisible() and #LFDDungeonList > 0)
        "#,
    );
}
