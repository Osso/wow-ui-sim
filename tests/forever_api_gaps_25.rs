#![cfg(feature = "client-wowforever")]

use crate::common::forever_game_env;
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
        env.exec("RunBinding('SITORSTAND', 'up')").unwrap();
        let released = env.state().borrow().player.movement.clone();
        assert_eq!(
            (released.sitting, released.descending, released.moving),
            (sitting, false, false)
        );
    }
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
        env.exec(&format!(
            "SettingsPanel:FinalizeCommit(false, false, false, {reload})"
        ))
        .unwrap();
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
        local _, species, owned, _, _, _, _, name = C_PetJournal.GetPetInfoByIndex(i)
        if owned and species and name then
            edit:SetText('')
            PetJournalListItem_OnClick({index=i}, 'LeftButton')
            local text = edit:GetText()
            assert(text == '|cffffd200|Hnonbattlepet:'..species..'|h['..name..']|h|r', 'link for displayed companion '..name)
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
    env.exec("Gap25Hover(2)").unwrap();
    assert_eq!(
        env.state().borrow().cursor_storage.presentation_display,
        pointer
    );
    env.exec("Gap25Hover(1)").unwrap();
    assert_eq!(env.state().borrow().cursor_storage.presentation_display, 3);
    env.exec("Gap25Hover(2)").unwrap();
    assert_eq!(env.state().borrow().cursor_storage.presentation_display, 3);
    env.exec(
        "assert(C_Container.GetContainerItemInfo(0,1).stackCount == 2 and GetCursorInfo() == nil)",
    )
    .unwrap();
}

const OFFER_ROWS: &str = r#"
    QuestInfoFrame.questLog = false
    QuestInfoFrame.rewardsFrame = QuestInfoRewardsFrame
    assert(C_QuestLog.ShouldShowQuestRewards(GetQuestID()), 'offer reward gate')
    assert(GetNumQuestChoices() == 2, 'offer has two visible choices')
    QuestInfo_ShowRewards()
    local shown = {}
    for _, row in ipairs(QuestInfoRewardsFrame.RewardButtons) do
        if row:IsShown() and row.objectType == 'currency' then
            shown[row.currencyInfo.currencyID] = row.Count:GetText()
        end
    end
    assert(shown[515] == '5' and shown[3402] == '9', 'two currency choices rendered in the quest offer')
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
    sim.gossip.active_quests = vec![wow_ui_sim::lua_api::state::GossipQuestRow {
        quest_id: 80001,
        ..Default::default()
    }];
    sim.quest_log_entries.readiness.dialog = Some((80001, QuestDialogPhase::Rewards));
    let entry = sim
        .quest_log_entries
        .entries
        .iter_mut()
        .find(|entry| entry.quest_id == 80001)
        .unwrap();
    entry.currency_rewards.push(QuestRewardCurrency {
        currency_id: 515,
        name: "Darkmoon Prize Ticket".into(),
        texture: String::new(),
        total_reward_amount: 1,
        base_reward_amount: Some(1),
    });
    for (index, currency_id, amount, name) in [
        (1, 515, 5, "Darkmoon Prize Ticket"),
        (2, 3402, 9, "Merchant's Favor"),
    ] {
        let currency = QuestRewardCurrency {
            currency_id,
            name: name.into(),
            texture: String::new(),
            total_reward_amount: amount,
            base_reward_amount: Some(amount),
        };
        sim.quest_log_entries
            .currency_reward_choices
            .insert((80001, index), currency);
    }
    drop(sim);
    env.exec(OFFER_ROWS).unwrap();
}

const LORE: &str = r#"
    A_Admin.SetQuestCampaignHeaders('[{"id":91001,"name":"Lantern Road"},{"id":91002,"name":"Harbor Watch"}]')
    C_QuestLog.UpdateCampaignHeaders()
    SetCVar('questLogOpen', 1)
    ToggleWorldMap()
    local view = QuestMapFrame.QuestsFrame.CampaignOverview
    for i, text in ipairs({'The lantern stays lit.', 'The harbor bell rings.'}) do
        QuestMapFrame:ShowCampaignOverview(91000 + i)
        local found = false
        for line in view.linePool:EnumerateActive() do
            if line:IsShown() and line:GetText() == text then found = true end
        end
        assert(found, 'campaign overview must show '..text)
    end
"#;

#[test]
fn campaign_overview_displays_the_requested_campaign_lore() {
    use wow_ui_sim::c_api::c_lore_text::LoreTextEntry;
    let env = forever_game_env();
    for (id, text) in [
        (91001, "The lantern stays lit."),
        (91002, "The harbor bell rings."),
    ] {
        env.state().borrow_mut().campaign_lore.insert(
            id,
            vec![LoreTextEntry {
                text: text.into(),
                is_header: false,
            }],
        );
    }
    env.exec(LORE).unwrap();
}

const ORDER_MAIL: &str = r#"
    A_Admin.SetManualClock(100)
    A_Admin.OpenMailbox()
    A_Admin.AdvanceTime(.9)
    for index, message in ipairs({CRAFTING_ORDER_MAIL_CANCELED_BODY, CRAFTING_ORDER_MAIL_EXPIRED_BODY}) do
        local button = assert(_G['MailItem'..index..'Button'])
        button:SetChecked(true)
        InboxFrame_OnClick(button, index)
        assert(OpenMailFrame:IsVisible() and ConsortiumMailFrame:IsShown())
        assert(ConsortiumMailFrame.OpeningText:GetText() == message)
        OpenMailFrame:Hide()
    end
"#;

#[test]
fn inbox_displays_canceled_and_expired_crafting_orders() {
    let env = forever_game_env();
    env.exec("A_Admin.ClearInbox(); A_Admin.AddMail('Consortium', 'An order was canceled', ''); A_Admin.AddMail('Consortium', 'An order expired', '')").unwrap();
    for (index, reason) in [(0, "Cancel"), (1, "Expire")] {
        let reason = env
            .eval::<i32>(&format!("return Enum.RcoCloseReason.{reason}"))
            .unwrap();
        env.state().borrow_mut().player.inbox[index].crafting_order =
            Some(wow_ui_sim::lua_api::state::CraftingOrderMail {
                reason,
                recipe_name: "Expedition tools".into(),
                ..Default::default()
            });
    }
    env.exec(ORDER_MAIL).unwrap();
}
