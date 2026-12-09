#![cfg(feature = "client-wowforever")]

use crate::common::forever_game_env;
use wow_ui_sim::c_api::modified_instance::ModifiedInstanceInfo;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::MovementState;

#[test]
fn sit_binding_distinguishes_ground_from_flight() {
    let env = forever_game_env();
    for (flying, sitting, moving) in [(false, true, false), (true, false, true)] {
        env.state().borrow_mut().player.movement = MovementState {
            flying,
            ..Default::default()
        };
        env.exec("RunBinding('SITORSTAND', 'down')").unwrap();
        let observed = env.state().borrow().player.movement.clone();
        assert_eq!((observed.sitting, observed.moving), (sitting, moving));
    }
}

const JOURNAL_ROWS: &str = r#"
    if not C_AddOns.IsAddOnLoaded('Blizzard_EncounterJournal') then
        assert(C_AddOns.LoadAddOn('Blizzard_EncounterJournal'))
    end
    local box = EncounterJournal.instanceSelect.ScrollBox
    local rows = CreateDataProvider()
    rows:Insert({name='Merchant District', mapID=601, instanceID=1})
    rows:Insert({name='Old Prison', mapID=602, instanceID=2})
    box:SetDataProvider(rows)
    box:FullUpdate(true)
    for _, case in ipairs({{601, 'Stronger prison guards'}, {602, 'Reinforced cell doors'}}) do
        local row = assert(box:FindFrameByPredicate(function(_, data) return data.mapID == case[1] end))
        assert(row.ModifiedInstanceIcon:IsShown(), 'modified instance badge')
        assert(row.ModifiedInstanceIcon.info.description == case[2], 'matching map description')
    end
"#;

#[test]
fn encounter_journal_badges_follow_each_map() {
    let env = forever_game_env();
    for (map, description) in [
        (601, "Stronger prison guards"),
        (602, "Reinforced cell doors"),
    ] {
        let info = ModifiedInstanceInfo {
            ui_texture_kit: "timewalking".into(),
            description: description.into(),
            ..Default::default()
        };
        env.state()
            .borrow_mut()
            .world
            .modified_instances
            .insert(map, info);
    }
    env.exec(JOURNAL_ROWS).unwrap();
}

const CRAFTER_ORDER: &str = r#"
    if not C_AddOns.IsAddOnLoaded('Blizzard_Professions') then
        assert(C_AddOns.LoadAddOn('Blizzard_Professions'))
    end
    local page = Mixin(CreateFrame('Frame'), ProfessionsCraftingOrderPageMixin)
    page.orderType = Enum.CraftingOrderType.Public
    local browse = CreateFrame('Frame', nil, page)
    page.BrowseFrame = browse
    browse.BackButton = CreateFrame('Button', nil, browse)
    browse.OrderList = {LoadingSpinner = CreateFrame('Frame', nil, browse),
        ResultsText = browse:CreateFontString(nil, 'ARTWORK', 'GameFontNormal'),
        ScrollBox = CreateFrame('Frame', nil, browse)}
    local view = Mixin(CreateFrame('Frame', nil, page), ProfessionsCrafterOrderViewMixin)
    page.OrderView = view
    for _, row in ipairs({{'Player-1-00000092', false}, {'Player-1-00000091', true}}) do
        view:Show()
        browse:Hide()
        view.order = {customerGuid = row[1], orderState = Enum.CraftingOrderState.Created}
        view:OnEvent('IGNORELIST_UPDATE')
        assert(view:IsShown() ~= row[2] and browse:IsShown() == row[2], 'selected customer decides the view')
    end
"#;

#[test]
fn crafter_order_closes_for_only_the_ignored_customer() {
    let env = forever_game_env();
    env.state()
        .borrow_mut()
        .social_ignored_guids
        .insert("Player-1-00000091".into());
    env.exec(CRAFTER_ORDER).unwrap();
}

const INSPECT_PREVIEW: &str = r#"
    A_Admin.SetPartySize(2)
    A_Admin.SetPartyMember(1,'Audit One',2,60)
    A_Admin.SetPartyMember(2,'Audit Two',8,60)
    for i, unit in ipairs({'party1', 'party2'}) do
        local guid = UnitGUID(unit)
        A_Admin.SetInspectTransmog(guid, {{appearanceID=i*100,secondaryAppearanceID=0,illusionID=0}})
        InspectUnit(unit)
        A_Admin.FireEvent('INSPECT_READY', guid)
        assert(InspectFrame:IsVisible() and InspectFrame.unit == unit)
        assert(InspectPaperDollFrame.ViewButton:IsEnabled())
        InspectPaperDollFrame.ViewButton:Click()
        assert(DressUpFrame:IsVisible(), 'original preview opened')
        assert(C_TransmogCollection.GetInspectItemTransmogInfoList()[1].appearanceID == i*100)
        HideUIPanel(DressUpFrame)
        HideUIPanel(InspectFrame)
    end
"#;

#[test]
fn inspect_preview_resolves_each_inspected_guids_outfit() {
    forever_game_env().exec(INSPECT_PREVIEW).unwrap();
}

fn pet_env() -> WowLuaEnv {
    let env = forever_game_env();
    let mut sim = env.state().borrow_mut();
    sim.pet_stables_open = true;
    for (slot, number, name) in [(2, 17, "Fang"), (3, 23, "Birch")] {
        let mut pet = crate::wowforever_stable_reads::wolf();
        pet.name = name.into();
        pet.native_record_id = number;
        pet.pet_number = number;
        sim.stable_reads.pets.insert(slot, pet);
    }
    drop(sim);
    env
}

const RENAME_PETS: &str = r#"
    local rename = StaticPopupDialogs.PETRENAMECONFIRM.OnAccept
    rename(nil, {newName='Ash',petNumber=23})
    assert(C_StableInfo.GetStablePetInfo(2).name == 'Fang')
    assert(C_StableInfo.GetStablePetInfo(3).name == 'Ash')
    rename(nil, {newName='Rowan',petNumber=17})
    assert(C_StableInfo.GetStablePetInfo(2).name == 'Rowan')
    assert(C_StableInfo.GetStablePetInfo(3).name == 'Ash')
"#;

#[test]
fn pet_name_confirmation_changes_the_selected_stable_pet() {
    pet_env().exec(RENAME_PETS).unwrap();
}

const RELEASE_PETS: &str = r#"
    local release = StaticPopupDialogs.RELEASE_PET.OnAccept
    release(nil, {selectedPetNumber=23})
    assert(C_StableInfo.GetStablePetInfo(2).name == 'Fang')
    assert(C_StableInfo.GetStablePetInfo(3) == nil)
    release(nil, {selectedPetNumber=17})
    assert(C_StableInfo.GetStablePetInfo(2) == nil)
    assert(C_StableInfo.GetNumStablePets() == 0)
"#;

#[test]
fn pet_release_confirmation_removes_the_selected_stable_pet() {
    pet_env().exec(RELEASE_PETS).unwrap();
}

#[test]
fn settings_commit_requests_reload_only_when_required() {
    let env = forever_game_env();
    for reload in [false, true] {
        env.exec(&format!("SettingsPanel:FinalizeCommit(false, false, false, {reload})")).unwrap();
        assert_eq!(env.state().borrow().ui_reload_requested, reload);
    }
}

const JOURNAL_LINKS: &str = r#"
    if not C_AddOns.IsAddOnLoaded('Blizzard_Collections') then
        assert(C_AddOns.LoadAddOn('Blizzard_Collections'))
    end
    local edit = ChatFrame1.EditBox or ChatFrame1EditBox
    ChatFrameUtil.OpenChat('', ChatFrame1)
    SetModifiedClick('CHATLINK', 'SHIFT')
    A_Admin.SetShiftKeyDown(true)
    local n = 0
    for i = 1, C_PetJournal.GetNumPets() do
        local _, species, owned, customName, _, _, _, _, name = C_PetJournal.GetPetInfoByIndex(i)
        name = customName or name
        if owned and species and name then
            edit:SetText('')
            PetJournalListItem_OnClick({index=i}, 'LeftButton')
            local text = edit:GetText()
            assert(text:find('['..name..']', 1, true), 'link for displayed companion '..name)
            n = n + 1
            if n == 2 then break end
        end
    end
    assert(n == 2, 'two owned companions')
"#;

#[test]
fn journal_chat_link_uses_the_clicked_companion_row() {
    forever_game_env().exec(JOURNAL_LINKS).unwrap();
}

const BAG_HOVER_SETUP: &str = r#"
    A_Admin.ClearBags()
    A_Admin.AddBagItem(0, 1, 2840, 2)
    A_Admin.OpenMerchant()
    OpenBackpack()
    function Gap25Hover(slot)
        local button = assert(ContainerFrameUtil_GetItemButtonAndContainer(0, slot), 'original bag slot')
        button:OnEnter()
    end
"#;

#[test]
fn merchant_bag_hover_distinguishes_sale_from_empty_slot() {
    let env = forever_game_env();
    env.exec(BAG_HOVER_SETUP).unwrap();
    let pointer = env.state().borrow().cursor_storage.presentation_display;
    env.exec("Gap25Hover(1)").unwrap();
    assert_ne!(env.state().borrow().cursor_storage.presentation_display, pointer);
    env.exec("Gap25Hover(2)").unwrap();
    assert_eq!(env.state().borrow().cursor_storage.presentation_display, pointer);
    env.exec("assert(C_Container.GetContainerItemInfo(0,1).stackCount == 2 and GetCursorInfo() == nil)").unwrap();
}


const OFFER_ROWS: &str = r#"
    QuestInfoFrame.questLog = false
    QuestInfoFrame.rewardsFrame = QuestInfoRewardsFrame
    QuestInfo_ShowRewards()
    local shown = {}
    for _, row in ipairs(QuestInfoRewardsFrame.RewardButtons) do
        if row:IsShown() and row.objectType == 'currency' then
            shown[row.currencyInfo.currencyID] = row.Count:GetText()
        end
    end
    assert(shown[1166] == '5' and shown[1792] == '9', 'two currency choices rendered in the quest offer')
"#;

#[test]
fn quest_offer_renders_each_currency_choice() {
    use wow_ui_sim::c_api::quest_readiness::QuestDialogPhase;
    use wow_ui_sim::lua_api::state::QuestRewardCurrency;
    let env = forever_game_env();
    crate::quest_scenario::supply(&env);
    let mut sim = env.state().borrow_mut();
    sim.selected_quest_log_id = Some(80001);
    sim.gossip.active = true;
    sim.gossip.active_quests = vec![wow_ui_sim::lua_api::state::GossipQuestRow { quest_id: 80001, ..Default::default() }];
    sim.quest_log_entries.readiness.dialog = Some((80001, QuestDialogPhase::Rewards));
    for (index, currency_id, amount, name) in [(1, 1166, 5, "Timewarped Badge"), (2, 1792, 9, "Honor")] {
        let currency = QuestRewardCurrency {
            currency_id, name: name.into(), texture: String::new(),
            total_reward_amount: amount, base_reward_amount: Some(amount),
        };
        sim.quest_log_entries.currency_reward_choices.insert((80001, index), currency);
    }
    drop(sim);
    env.exec(OFFER_ROWS).unwrap();
}
