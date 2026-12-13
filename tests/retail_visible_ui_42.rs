#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn run_original_route(env: &WowLuaEnv, setup: &str, route: &str) {
    env.set_screen_size(1600.0, 1200.0);
    env.exec(&format!("{SETUP}\n{setup}\n{route}")).unwrap();
}

const SETUP: &str = r#"
    A_Admin.SetManualClock(100)
    local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
    if popup then popup:GetButton2():Click() end
    local function check(ok, message, failures)
        if not ok then failures[#failures + 1] = message end
    end
    local failures = {}
"#;

const CHAT: &str = r#"
    SetModifiedClick('CHATLINK','SHIFT')
    ChatFrameUtil.OpenChat('', ChatFrame1); A_Admin.AdvanceTime(.2)
    local edit = assert(ChatFrameUtil.GetActiveWindow())
    local function shiftClick(button, prefix)
        edit:SetText(prefix); edit:SetCursorPosition(#prefix)
        assert(edit:IsVisible() and edit:HasFocus())
        A_Admin.SetShiftKeyDown(true)
        assert(IsModifiedClick('CHATLINK'))
        button:Click('LeftButton')
        A_Admin.SetShiftKeyDown(false)
        return edit:GetText()
    end
"#;

prefork_full_ui_case! {
fn azerite_hover_and_chat_link_share_effective_spell(env: &WowLuaEnv) {
    run_original_route(env, CHAT, AZERITE);
}
}

const AZERITE: &str = r#"
    assert(C_AddOns.LoadAddOn('Blizzard_AzeriteUI'))
    local class = select(3, UnitClass('player'))
    local function inspect(item, power, spell)
        A_Admin.SetAzeriteEmpoweredCatalog(string.format([[{"heartEquipped":true,"heartPowerLevel":25,"items":{"%d":{"%d":[{"azeritePowerIDs":[%d],"unlockLevel":5},{"azeritePowerIDs":[30],"unlockLevel":10},{"azeritePowerIDs":[31],"unlockLevel":15}]}},"powers":{"%d":{"spellID":%d,"specs":[]},"30":{"spellID":853,"specs":[]},"31":{"spellID":100,"specs":[]}}}]], item,class,power,power,spell))
        local _, link = C_Item.GetItemInfo(item); assert(link)
        OpenAzeriteEmpoweredItemUIFromLink(link, class); A_Admin.AdvanceTime(.4)
        local panel = AzeriteEmpoweredItemUI
        assert(panel:IsVisible())
        for _ = 1, 5 do A_Admin.AdvanceTime(.5) end
        local button
        for candidate in panel.powerPool:EnumerateActive() do
            if candidate:GetAzeritePowerID() == power and candidate:IsVisible() then button = candidate end
        end
        assert(button and button:GetSpellID() == spell)
        GameTooltip:Hide(); A_Admin.SetMouseOverFrame(button); button:GetScript('OnEnter')(button)
        local data = GameTooltip:GetPrimaryTooltipData()
        local title = GameTooltipTextLeft1:GetText()
        check(GameTooltip:IsShown() and data and data.id == spell and title == C_Spell.GetSpellName(spell),
            ('power %d hover: expected spell %d, got %s (%s)'):format(power, spell, tostring(data and data.id), tostring(title)), failures)
        assert(shiftClick(button, 'Power: '):find('|Hspell:'..spell, 1, true))
        GameTooltip:Hide(); panel:Hide()
    end
    inspect(221125, 1, 116); inspect(221140, 7, 133)
    inspect(221125, 1, 55564); inspect(221140, 7, 41695)
    assert(#failures == 0, table.concat(failures, '; '))
"#;

prefork_full_ui_case! {
fn original_trade_accepts_funded_cursor_and_typed_offers(env: &WowLuaEnv) {
    run_original_route(env, "", TRADE);
}
}

const TRADE: &str = r#"
    local function openTrade()
        A_Admin.SetMoney(100000)
        A_Admin.RequestTrade('Audit Partner')
        assert(StaticPopup_FindVisible('TRADE'), 'incoming trade popup missing'):GetButton1():Click()
        A_Admin.AdvanceTime(.3)
        assert(TradeFrame:IsVisible(), 'original TradeFrame did not open')
    end
    local function cancelTrade()
        TradeFrameCancelButton:Click(); A_Admin.AdvanceTime(.3)
        assert(not TradeFrame:IsVisible(), 'original Cancel did not close TradeFrame')
        assert(GetMoney() == 100000 and GetCursorMoney() == 0,
            ('Cancel balances: wallet=%d, cursor=%d'):format(GetMoney(), GetCursorMoney()))
    end
    for _, copper in ipairs({60000, 90000, 12000}) do
        openTrade()
        PickupPlayerMoney(copper); assert(GetCursorMoney() == copper, 'cursor pickup: '..copper)
        TradeFrame:GetScript('OnMouseUp')(TradeFrame, 'LeftButton'); A_Admin.AdvanceTime(.3)
        assert(GetCursorMoney() == 0 and GetPlayerTradeMoney() == copper, 'offer custody: '..copper)
        assert(MoneyInputFrame_GetCopper(TradePlayerInputMoneyFrame) == copper, 'offer field: '..copper)
        check(TradeFrameTradeButton:IsEnabled(), 'funded cursor deposit disabled Trade: '..copper, failures)
        cancelTrade()
    end
    for _, gold in ipairs({6, 9}) do
        openTrade()
        TradePlayerInputMoneyFrameGold:SetText(tostring(gold)); A_Admin.AdvanceTime(.3)
        local funded = gold * 10000
        assert(TradeFrameTradeButton:IsEnabled() and GetPlayerTradeMoney() == funded, 'typed offer: '..gold)
        TradePlayerInputMoneyFrameGold:SetText('11'); A_Admin.AdvanceTime(.3)
        assert(GetPlayerTradeMoney() == funded and GetMoney() == 100000, 'unfunded offer changed the prior offer or wallet')
        assert(MoneyInputFrame_GetCopper(TradePlayerInputMoneyFrame) == funded, 'unfunded input was not reverted')
        cancelTrade()
    end
    assert(#failures == 0, table.concat(failures, '; '))
"#;

const PETS: &str = r#"
    -- tooltip-320b: slots 1/2 are locked until spell 119467 is known
    -- and achievement 7433 is earned (Blizzard_PetCollection.lua:7-11).
    A_Admin.LearnSpell(119467); A_Admin.EarnAchievement(7433); A_Admin.AdvanceTime(.3)
    ToggleCollectionsJournal(2); A_Admin.AdvanceTime(.3)
    local pets = {
        {'BattlePet-0-00000001', 'Mechanical Squirrel', 384, 202},
        {'BattlePet-0-00000002', 'Phoenix Hatchling', 420, 421},
    }
    local function findRow(id)
        local row = assert(PetJournal.ScrollBox:FindFrameByPredicate(function(_, data) return data.petID == id end))
        assert(row:IsVisible() and row.owned)
        return row
    end
"#;

prefork_full_ui_case! {
fn original_pet_picker_keeps_each_unlocked_alternate_checked(env: &WowLuaEnv) {
    run_original_route(env, PETS, PET_ABILITY);
}
}

const PET_ABILITY: &str = r#"
    for slot, pet in ipairs(pets) do C_PetJournal.SetPetLoadOutInfo(slot, pet[1]) end
    A_Admin.AdvanceTime(.3)
    for slot, pet in ipairs(pets) do
        local id, name, baseline, desired = unpack(pet)
        findRow(id):Click('LeftButton')
        local plate = PetJournal.Loadout['Pet'..slot]
        local otherSlot = 3 - slot
        local o, oa, ob, oc = C_PetJournal.GetPetLoadOutInfo(otherSlot)
        local _, ability, second, third = C_PetJournal.GetPetLoadOutInfo(slot)
        assert(plate.petID == id and plate.spell1:IsVisible() and ability == baseline)
        plate.spell1:Click('LeftButton'); A_Admin.AdvanceTime(.2)
        local menu = PetJournal.SpellSelect
        local alternate = menu.Spell2
        assert(alternate:IsVisible() and alternate:IsEnabled() and alternate.abilityID == desired)
        alternate:Click('LeftButton'); A_Admin.AdvanceTime(.2)
        local newId, newAbility, newSecond, newThird = C_PetJournal.GetPetLoadOutInfo(slot)
        assert(not menu:IsShown() and newId == id and second == newSecond and third == newThird)
        local no, noa, nob, noc = C_PetJournal.GetPetLoadOutInfo(otherSlot)
        assert(no == o and noa == oa and nob == ob and noc == oc)
        check(newAbility == desired and plate.spell1.abilityID == desired,
            ('%s: expected ability %d, got %d'):format(name, desired, newAbility), failures)
        plate.spell1:Click('LeftButton'); A_Admin.AdvanceTime(.2)
        check(menu:IsShown() and not menu.Spell1:GetChecked() and menu.Spell2:GetChecked(), name..': wrong radio choice', failures)
        menu:Hide()
    end
    assert(#failures == 0, table.concat(failures, '; '))
"#;

prefork_full_ui_case! {
fn original_pet_rows_insert_two_distinct_chat_links(env: &WowLuaEnv) {
    run_original_route(env, &format!("{PETS}\n{CHAT}"), PET_LINK);
}
}

const PET_LINK: &str = r#"
    local prefix = 'Pet: '
    local cases = {
        {pets[1][1], '|cff1eff00|Hbattlepet:39:25:2:630:63:38:BattlePet-0-00000001:39|h[Mechanical Squirrel]|h|r'},
        {pets[2][1], '|cff1eff00|Hbattlepet:87:25:2:630:63:38:BattlePet-0-00000002:87|h[Sprite Darter Hatchling]|h|r'},
    }
    for slot, pet in ipairs(cases) do
        local id, expected = unpack(pet)
        C_PetJournal.SetCustomName(id, 'Journal Alias '..slot)
        C_PetJournal.SetPetLoadOutInfo(slot, id)
        A_Admin.AdvanceTime(.3)
        local row = findRow(id)
        row:Click('LeftButton'); A_Admin.AdvanceTime(.3)
        local plate = PetJournal.Loadout['Pet'..slot]
        assert(PetJournalPetCard.petID == id and plate.petID == id)
        for route, button in pairs({row = row, drag = row.dragButton,
                loadout = plate.dragButton, card = PetJournalPetCard.PetInfo}) do
            assert(button:IsVisible(), 'hidden pet link control: '..route)
            local draft = shiftClick(button, prefix)
            check(draft == prefix..expected, id..' '..route..': wrong owned link in '..draft, failures)
        end
    end
    check(select('#', C_PetJournal.GetBattlePetLink('BattlePet-0-FFFFFFFF')) == 0,
        'unknown pet link must return no values', failures)
    assert(#failures == 0, table.concat(failures, '; '))
"#;

prefork_full_ui_case! {
fn original_loot_history_retains_dungeon_greed_and_raid_pass(env: &WowLuaEnv) {
    run_original_route(env, "", LOOT_HISTORY);
}
}

const LOOT_HISTORY: &str = r#"
    local cases = {
        {'Freehold', 'party', 2, 5, 2096, 'Freehold Audit Boss', 901, 1728, 'Greed', 2, 121},
        {'Nerub-ar Palace', 'raid', 14, 10, 2902, 'Nerub-ar Palace Audit Boss', 902, 2840, 'Pass', 0, 122},
    }
    for _, case in ipairs(cases) do
        local instance, kind, difficulty, size, encounter, name, roll, item, choice, vote, dropId = unpack(case)
        A_Admin.SetInstanceInfo(instance, kind, difficulty, size); A_Admin.SetPartySize(1)
        assert(IsInInstance()); A_Admin.SimulateBossKill(encounter, name, difficulty, size)
        local itemName, link = C_Item.GetItemInfo(item); assert(link)
        local duration = 60
        A_Admin.StartLootRoll(roll, duration * 1000, itemName, 'Interface\\Icons\\INV_Misc_QuestionMark', 2, 29, link)
        A_Admin.AdvanceTime(.3)
        local frame
        for _, candidate in pairs(GroupLootContainer.rollFrames) do
            if candidate.rollID == roll then frame = candidate end
        end
        assert(frame and frame:IsVisible() and frame.Name:GetText() == itemName)
        local button = frame[choice..'Button']; assert(button:IsEnabled()); button:Click('LeftButton')
        A_Admin.AdvanceTime(.3)
        assert(not frame:IsVisible() and A_Admin.GetLastLootRollChoice() == vote and #GetActiveLootRollIDs() == 0)
        assert(C_LootHistory.GetInfoForEncounter(encounter) == nil, 'a local choice must not create a host reply')
        A_Admin.EndLootRoll(roll, string.format([[{"encounterID":%d,"encounterName":%q,"startTime":%f,"duration":%d,"drop":{"lootListID":%d,"itemHyperlink":%q,"playerRollState":%d}}]],
            encounter, name, GetTime(), duration, dropId, link, Enum.EncounterLootDropRollState[choice]))
        A_Admin.AdvanceTime(.3)
    end
    ToggleLootHistoryFrame(); A_Admin.AdvanceTime(.3)
    local panel = GroupLootHistoryFrame
    assert(panel:IsVisible())
    for _, case in ipairs(cases) do
        local encounter, name, roll, item, choice, _, dropId = unpack(case, 5, 11)
        local info = C_LootHistory.GetInfoForEncounter(encounter)
        local drop = C_LootHistory.GetSortedInfoForDrop(encounter, dropId)
        assert(C_LootHistory.GetSortedInfoForDrop(encounter, roll) == nil)
        check(info and drop and info.encounterName == name, name..': original history has no supplied drop', failures)
        if info and drop then
            assert(drop.playerRollState == Enum.EncounterLootDropRollState[choice])
            assert(not drop.winner and not drop.currentLeader and not drop.allPassed and #drop.rollInfos == 0)
            panel:OpenToEncounter(encounter); A_Admin.AdvanceTime(.3)
            local row = panel.ScrollBox:FindFrameByPredicate(function(_, data) return data.lootListID == dropId end)
            assert(row and row:IsVisible() and row.ItemName:GetText() == C_Item.GetItemInfo(item))
            assert(not panel.NoInfoString:IsVisible() and row.PendingRollInfo:IsShown())
            assert(row.PlayerRoll:IsShown() == (choice == 'Greed'))
        end
    end
    assert(#failures == 0, table.concat(failures, '; '))
    assert(#C_LootHistory.GetAllEncounterInfos() == 2)
"#;
