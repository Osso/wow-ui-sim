#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

const TALENTS: &str = r#"
    A_Admin.SetManualClock(100)
    A_Admin.ResetTalents()
    PlayerSpellsUtil.ToggleClassTalentFrame()
    A_Admin.AdvanceTime(.3)
    local frame = PlayerSpellsFrame.TalentsFrame
    assert(frame:IsVisible())
"#;

prefork_full_ui_case! {
fn original_talent_apply_commits_two_visible_rank_changes(env: &WowLuaEnv) {
    env.exec(&format!("{TALENTS}{APPLY_TALENTS}")).unwrap();
}
}

const APPLY_TALENTS: &str = r#"
    local config = frame:GetConfigID()
    local priorNode
    for _ = 1, 2 do
        local candidate
        for button in frame:EnumerateAllTalentButtons() do
            -- The active pool also contains selection buttons, which do not spend on click.
            if button:IsVisible() and button:GetNodeID() ~= priorNode
                and button:GetNodeInfo().type ~= Enum.TraitNodeType.Selection
                and button:CanPurchaseRank() then
                candidate = button
                break
            end
        end
        assert(candidate, 'no distinct purchase-ready node')
        local node = candidate:GetNodeID()
        local old = candidate:GetNodeInfo().ranksPurchased
        candidate:Click('LeftButton')
        A_Admin.AdvanceTime(.3)
        assert(frame.ApplyButton:IsEnabled() and C_Traits.ConfigHasStagedChanges(config))
        frame.ApplyButton:Click()
        A_Admin.AdvanceTime(.5)
        assert(not C_Traits.ConfigHasStagedChanges(config), 'Apply left the rank staged')
        assert(not frame:IsCommitInProgress() and not frame.ApplyButton:IsEnabled())
        local rebuilt = assert(frame:GetTalentButtonByNodeID(node), 'committed node not in tree')
        assert(rebuilt:IsVisible() and rebuilt:GetNodeInfo().ranksPurchased == old + 1,
            'rebuilt tree did not keep the rank')
        priorNode = node
    end
"#;

prefork_full_ui_case! {
fn the_undo_button_drops_a_staged_rank(env: &WowLuaEnv) {
    env.exec(&format!("{TALENTS}{UNDO_TALENT}")).unwrap();
}
}

const UNDO_TALENT: &str = r#"
    local config = frame:GetConfigID()
    local talent
    for button in frame:EnumerateAllTalentButtons() do
        if button:IsVisible() and button:GetNodeInfo().type ~= Enum.TraitNodeType.Selection
            and button:CanPurchaseRank() then
            talent = button
            break
        end
    end
    local node = assert(talent, 'no purchase-ready node'):GetNodeID()
    local old = talent:GetNodeInfo().ranksPurchased
    talent:Click('LeftButton')
    A_Admin.AdvanceTime(.3)
    assert(C_Traits.GetNodeInfo(config, node).ranksPurchased == old + 1)
    assert(frame.UndoButton:IsVisible() and frame.ApplyButton:IsEnabled())

    frame.UndoButton:Click()
    A_Admin.AdvanceTime(.3)
    assert(C_Traits.GetNodeInfo(config, node).ranksPurchased == old, 'the rank is still there')
    assert(not C_Traits.ConfigHasStagedChanges(config))
    assert(not frame.UndoButton:IsShown() and not frame.ApplyButton:IsEnabled())
    local shown = assert(frame:GetTalentButtonByNodeID(node))
    assert(shown:GetNodeInfo().ranksPurchased == old, 'the window shows the old rank')
"#;

const ORIGINAL_MENU: &str = r#"
    local function menuRow(text)
        local frame = EnumerateFrames()
        while frame do
            if frame:IsVisible() and frame:IsObjectType('Button') then
                if frame:GetText() == text then return frame end
                for _, region in ipairs({frame:GetRegions()}) do
                    if region:IsObjectType('FontString') and region:GetText() == text then
                        return frame
                    end
                end
            end
            frame = EnumerateFrames(frame)
        end
    end
"#;

prefork_full_ui_case! {
fn original_talent_loadout_dialog_adds_two_named_dropdown_rows(env: &WowLuaEnv) {
    env.exec(&format!("{TALENTS}{ORIGINAL_MENU}{SAVE_LOADOUTS}")).unwrap();
}
}

const SAVE_LOADOUTS: &str = r#"
    local dropdown = frame.LoadSystem:GetDropdown()
    local dialog = ClassTalentLoadoutCreateDialog
    local saved = {}
    for _, name in ipairs({'Audit Raid Build', 'Audit Dungeon Build'}) do
        dropdown:OpenMenu()
        A_Admin.AdvanceTime(.3)
        assert(menuRow(TALENT_FRAME_DROP_DOWN_NEW_LOADOUT)):Click('LeftButton')
        assert(dialog:IsVisible())
        dialog.NameControl:GetEditBox():SetText(name)
        A_Admin.AdvanceTime(.3)
        assert(dialog.AcceptButton:IsEnabled())
        dialog.AcceptButton:Click()
        A_Admin.AdvanceTime(.5)
        assert(not dialog:IsVisible())
        dropdown:OpenMenu()
        A_Admin.AdvanceTime(.3)
        saved[#saved + 1] = name
        for _, row in ipairs(saved) do assert(menuRow(row), 'saved loadout not listed: '..row) end
        dropdown:CloseMenu()
    end
"#;

prefork_full_ui_case! {
fn original_keystone_activate_starts_two_supplied_runs(env: &WowLuaEnv) {
    env.exec(START_KEYSTONES).unwrap();
}
}

const START_KEYSTONES: &str = r#"
    A_Admin.SetManualClock(100)
    for _, key in ipairs({{2, 960, 17, 'Keystone Map Alpha'}, {56, 961, 12, 'Keystone Map Beta'}}) do
        local id, map, level, name = unpack(key)
        A_Admin.AddBagItem(0,3,180653,1)
        A_Admin.SetChallengeModeMapInfo(id, {name=name,id=id,timeLimit=1800,texture=0,backgroundTexture=0,mapID=map})
        A_Admin.SetChallengePowerLevelMods(level,25,40)
        A_Admin.SetKeystoneItemInfo(0,3,180653,map,id,level,6,9)
        A_Admin.FireEvent('CHALLENGE_MODE_KEYSTONE_RECEPTABLE_OPEN')
        local frame = ChallengesKeystoneFrame
        C_Container.PickupContainerItem(0,3)
        frame.KeystoneSlot:Click()
        for _ = 1, 20 do A_Admin.AdvanceTime(.1) end
        assert(frame:IsVisible() and frame.DungeonName:GetText() == name)
        assert(frame.StartButton:IsEnabled() and not C_ChallengeMode.IsChallengeModeActive())
        frame.StartButton:Click()
        A_Admin.AdvanceTime(.4)
        assert(C_ChallengeMode.IsChallengeModeActive(), 'Activate did not start the run')
        assert(not frame:IsVisible() and not C_ChallengeMode.HasSlottedKeystone())
        assert(C_ChallengeMode.GetActiveChallengeMapID() == id)
        local actualLevel, affixes = C_ChallengeMode.GetActiveKeystoneInfo()
        assert(actualLevel == level and affixes[1] == 6 and affixes[2] == 9)
        A_Admin.ClearChallengeRun()
    end
"#;

prefork_full_ui_case! {
fn original_evoker_hud_starts_and_advances_two_distinct_essence_pips(env: &WowLuaEnv) {
    env.exec(ESSENCE_PIPS).unwrap();
}
}

const ESSENCE_PIPS: &str = r#"
    A_Admin.SetManualClock(100)
    A_Admin.SetPlayerClass(13)
    A_Admin.FireEvent('PLAYER_ENTERING_WORLD', false, false)
    local power = Enum.PowerType.Essence
    local bar = EssencePlayerFrame
    assert(bar:IsVisible())
    for _, points in ipairs({1, 3}) do
        A_Admin.SetPlayerPower(points, 5, power)
        A_Admin.AdvanceTime(.5)
        local filling = bar.classResourceButtonTable[points + 1].EssenceFilling.FillingAnim
        assert(filling:IsPlaying(), 'next pip did not start filling at '..points)
        local progress = filling:GetProgress()
        A_Admin.AdvanceTime(2)
        assert(filling:GetProgress() > progress, 'next pip did not advance')
        assert(UnitPartialPower('player', power) == 500, 'half pip should be 500 raw units')
        assert(GetPowerRegenForPowerType(power) == .2)
        A_Admin.AdvanceTime(2.5)
        assert(UnitPower('player', power) == points + 1)
        assert(bar.classResourceButtonTable[points + 2].EssenceFilling.FillingAnim:IsPlaying())
    end
"#;

prefork_full_ui_case! {
fn original_action_tooltip_resolves_two_distinct_spell_amounts(env: &WowLuaEnv) {
    env.exec(SPELL_TOOLTIPS).unwrap();
}
}

const SPELL_TOOLTIPS: &str = r#"
    A_Admin.SetManualClock(100)
    local function hoverSpellText(id)
        A_Admin.SetActionSlot(1, id)
        A_Admin.AdvanceTime(.2)
        local button = ActionButton1
        A_Admin.SetMouseOverFrame(button)
        button:GetScript('OnEnter')(button)
        assert(GameTooltip:IsVisible())
        assert(GameTooltipTextLeft1:GetText() == C_Spell.GetSpellName(id))
        local text = {}
        for i = 1, GameTooltip:NumLines() do
            text[#text + 1] = _G['GameTooltipTextLeft'..i]:GetText() or ''
        end
        button:GetScript('OnLeave')(button)
        return table.concat(text, ' ')
    end
    A_Admin.SetPlayerClass(13)
    local disintegrate = hoverSpellText(356995)
    assert(disintegrate:match('inflicting [%d,.]+ Spellfrost damage'), disintegrate)
    assert(disintegrate:match('by 50%%'), disintegrate)
    local echo = hoverSpellText(364343)
    assert(echo:match('70%% of normal healing'), echo)
    A_Admin.SetPlayerClass(12)
    local brand = hoverSpellText(204021)
    assert(brand:match('by 40%% and instantly dealing [%d,.]+ Fire damage'), brand)
    A_Admin.SetPlayerClass(6)
    A_Admin.UnequipItem(17)
    local single = hoverSpellText(49143)
    assert(single:match('your weapon with icy power.-dealing [%d,.]+ Frost damage'), single)
    assert(not single:find('weapons with icy power', 1, true), single)
    A_Admin.EquipItem(17, 1728)
    local dual = hoverSpellText(49143)
    assert(dual:match('your weapons with icy power.-dealing a total of [%d,.]+ Frost damage'), dual)
    assert(not dual:find('your weapon with icy power', 1, true), dual)
"#;

prefork_full_ui_case! {
fn original_edit_mode_save_activates_each_new_layout(env: &WowLuaEnv) {
    env.exec(&format!("{ORIGINAL_MENU}{SAVE_LAYOUTS}")).unwrap();
}
}

const SAVE_LAYOUTS: &str = r#"
    A_Admin.SetManualClock(100)
    ShowUIPanel(EditModeManagerFrame)
    local frame, dialog = EditModeManagerFrame, EditModeLayoutDialog
    A_Admin.AdvanceTime(.2)
    for _, name in ipairs({'Audit Raid Layout', 'Audit Dungeon Layout'}) do
        local before = C_EditMode.GetLayouts()
        frame.LayoutDropdown:OpenMenu()
        A_Admin.AdvanceTime(.3)
        local text = EditModeLayoutManagerUtil.GetNewLayoutText(false)
        assert(menuRow(text), 'original New Layout row missing'):Click('LeftButton')
        assert(dialog:IsVisible())
        dialog.LayoutNameEditBox:SetText(name)
        A_Admin.AdvanceTime(.3)
        assert(dialog.AcceptButton:IsEnabled())
        dialog.AcceptButton:Click()
        A_Admin.AdvanceTime(.4)
        local saved = C_EditMode.GetLayouts()
        assert(saved.activeLayout ~= before.activeLayout, 'saved layout did not activate')
        assert(#saved.layouts == #before.layouts + 1, 'presets were duplicated in saved layouts')
        assert(frame:GetActiveLayoutInfo().layoutName == name)
        assert(frame.LayoutDropdown:GetText() == name, 'dropdown did not show the new layout')
    end
"#;
