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

#[test]
fn a_supplied_specialization_changes_only_the_selected_pet() {
    pet_env()
        .exec(
            r#"
            local set = C_SpecializationInfo.SetPetSpecialization
            local before = C_StableInfo.GetStablePetInfo(3).specID
            set(2, 17)
            assert(C_StableInfo.GetStablePetInfo(2).specID == before)
            A_Admin.SetAvailablePetSpecInfos({{specID = 81, specIndex = 2, specializationName = "Cunning"}})
            set(2, 17)
            local pet = C_StableInfo.GetStablePetInfo(2)
            assert(pet.specID == 81 and pet.specialization == "Cunning")
            assert(C_StableInfo.GetStablePetInfo(3).specID == before)
            "#,
        )
        .unwrap();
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
    local observed = {}
    for i = 1, C_PetJournal.GetNumPets() do
        local _, species, owned = C_PetJournal.GetPetInfoByIndex(i)
        if owned and expected[species] then
            edit:SetText('')
            PetJournalListItem_OnClick({index=i}, 'LeftButton')
            observed[species] = edit:GetText()
        end
    end
    local mismatches = {}
    for species, caption in pairs(expected) do
        local link = ('|cffffd200|Hnonbattlepet:%d|h[%s]|h|r'):format(species, caption)
        if observed[species] ~= link then
            mismatches[#mismatches + 1] = ('species %d inserted %q, expected %q'):format(species, tostring(observed[species]), link)
        end
    end
    assert(#mismatches == 0, table.concat(mismatches, '; '))
"#;

#[test]
fn journal_chat_link_uses_the_clicked_companion_row() {
    let inputs =
        "local expected = { [39] = 'Mechanical Squirrel', [87] = 'Sprite Darter Hatchling' }";
    forever_game_env()
        .exec(&format!("{inputs}\n{JOURNAL_LINKS}"))
        .unwrap();
}

#[test]
fn journal_chat_link_uses_forever_companion_catalog_captions() {
    let inputs = "local expected = { [40] = 'Bombay', [68] = 'Great Horned Owl' }";
    forever_game_env()
        .exec(&format!("{inputs}\n{JOURNAL_LINKS}"))
        .unwrap();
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
    assert(C_QuestLog.ShouldShowQuestRewards(GetQuestID()), 'offer reward gate')
    assert(GetNumQuestChoices() == 2, 'offer has two visible choices')
    QuestInfo_Display(QUEST_TEMPLATE_REWARD, QuestRewardScrollChildFrame, QuestFrameCompleteQuestButton, QuestFrame_GetMaterial())
    local shown, observed = {}, {}
    for _, row in ipairs(QuestInfoFrame.rewardsFrame.activeRewardElements) do
        if row.objectType == 'currency' then
            local id, count = row.currencyInfo.currencyID, row.Count:GetText()
            observed[#observed + 1] = string.format('%s:%d=%s', tostring(row.type), id, tostring(count))
            if row:IsShown() and row.type == 'choice' then
                shown[id] = count
            end
        end
    end
    assert(shown[515] == '5' and shown[3402] == '9', 'Currency rows: '..table.concat(observed, ', '))
"#;

fn supply_reward_offer(env: &WowLuaEnv) {
    use wow_ui_sim::c_api::quest_readiness::QuestDialogPhase;
    use wow_ui_sim::lua_api::state::GossipQuestRow;
    crate::quest_scenario::supply(env);
    let mut sim = env.state().borrow_mut();
    sim.selected_quest_log_id = Some(80001);
    sim.gossip.active = true;
    sim.gossip.active_quests = vec![GossipQuestRow {
        quest_id: 80001,
        ..Default::default()
    }];
    sim.quest_log_entries.readiness.dialog = Some((80001, QuestDialogPhase::Rewards));
    let row = sim
        .quest_log_entries
        .entries
        .iter_mut()
        .find(|row| row.quest_id == 80001)
        .unwrap();
    row.currency_rewards
        .push(reward_currency(3469, "Tarnished Undermine Real", 1));
}

fn reward_currency(
    id: i32,
    name: &str,
    amount: i32,
) -> wow_ui_sim::lua_api::state::QuestRewardCurrency {
    wow_ui_sim::lua_api::state::QuestRewardCurrency {
        currency_id: id,
        name: name.into(),
        texture: String::new(),
        total_reward_amount: amount,
        base_reward_amount: Some(amount),
    }
}

#[test]
fn quest_offer_renders_each_currency_choice() {
    let env = forever_game_env();
    supply_reward_offer(&env);
    env.state()
        .borrow_mut()
        .quest_log_entries
        .currency_reward_choices
        .extend([
            ((80001, 1), reward_currency(515, "Darkmoon Prize Ticket", 5)),
            ((80001, 2), reward_currency(3402, "Merchant's Favor", 9)),
        ]);
    env.exec(OFFER_ROWS).unwrap();
}

#[test]
fn mount_journal_inserts_native_payload_for_distinct_rows() {
    let env = forever_game_env();
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    let mut sim = env.state().borrow_mut();
    for (spell, display, replacement, text) in [(458, 731, 947, "IIJIIs"), (23227, 812, 0, "")] {
        let row = sim
            .world
            .mounts
            .iter_mut()
            .find(|mount| mount.spell_id == spell)
            .unwrap();
        let selection = row.link_selection.insert(Default::default());
        selection.creature_display_id = display;
        selection.replacement = replacement;
        selection.customization_text = text.into();
    }
    drop(sim);
    env.exec(include_str!("fixtures/forever_fix_52/mount_link.lua"))
        .unwrap();
}

#[test]
fn quest_offer_projects_mixed_currency_choices_and_four_fixed_slots() {
    let env = forever_game_env();
    supply_reward_offer(&env);
    let mut sim = env.state().borrow_mut();
    let log = &mut sim.quest_log_entries;
    log.currency_reward_choices.extend([
        ((80001, 2), reward_currency(3468, "Rank Points", 350)),
        (
            (80001, 3),
            reward_currency(515, "Darkmoon Prize Ticket", 350),
        ),
    ]);
    let offer = log
        .entries
        .iter_mut()
        .find(|row| row.quest_id == 80001)
        .unwrap();
    seed_mixed_offer(offer);
    drop(sim);
    env.exec(include_str!("fixtures/forever_fix_52/quest_offer.lua"))
        .unwrap();
}

fn seed_mixed_offer(offer: &mut wow_ui_sim::lua_api::state::QuestLogEntry) {
    use wow_ui_sim::lua_api::state::QuestRewardItem;
    offer.reward_choices = vec![QuestRewardItem {
        name: "Copper Bar".into(),
        texture: "Interface\\Icons\\INV_Ingot_02".into(),
        count: 1,
        quality: 1,
        is_usable: true,
        item_id: Some(2840),
    }];
    let mut scaled = reward_currency(3468, "Rank Points", 300);
    scaled.base_reward_amount = Some(150);
    let mut unscaled = reward_currency(515, "Darkmoon Prize Ticket", 300);
    unscaled.base_reward_amount = Some(150);
    offer.currency_rewards.extend([
        scaled,
        unscaled,
        reward_currency(1792, "Honor Points", 7),
        reward_currency(3402, "Merchant's Favor", 9),
    ]);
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
