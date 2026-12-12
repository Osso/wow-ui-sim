//! PTR 70493 quest-log reward hover through the original small reward button.
//!
//! VERIFIED (PTR cache): `SmallQuestRewardItemButtonTemplate`
//! (`Blizzard_UIPanels_Game/Mainline/QuestInfo.xml`, mixin
//! `SmallQuestInfoRewardItemMixin`) binds its scripts to
//! `QuestInfoRewardItemMixin` (`Mainline/QuestInfo.lua`), which calls
//! `GameTooltip:SetQuestLogItem(self.type, self:GetID(), nil, false)` when
//! `QuestInfoFrame.questLog` is true. `TooltipDataHandler.lua` maps
//! `SetQuestLogItem` to the getter `GetQuestLogItem`, and a nil questID means
//! the selected quest-log entry (`selected_quest_log_id`).
//! The existing Retail/Forever control at `tooltip_quest_items.rs:93` uses a
//! pooled reward button with ids 6948/229181 and no owner, hide, explicit-id,
//! or missing-row checks; this PTR file creates a fresh template button
//! (SetID 1, 2, 1) and checks the exact titles for 6948 and 2840.
//!
//! The panel test below instead drives the original `QuestInfo_ShowRewards`
//! population, so the buttons under test are the ones the panel itself
//! creates from the supplied rows; each panel button's `OnEnter` must then
//! show its own supplied title.
#![cfg(feature = "client-ptr")]

use wow_ui_sim::lua_api::{WowLuaEnv, state::QuestRewardItem};

fn load_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create PTR Lua environment");
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::settle_headless_startup(&env);
    env
}

fn reward(item_id: u32, name: &str, texture: &str) -> QuestRewardItem {
    QuestRewardItem {
        name: name.to_owned(),
        texture: texture.to_owned(),
        count: 1,
        quality: 1,
        is_usable: false,
        item_id: Some(item_id),
    }
}

fn supply_rewards(env: &WowLuaEnv) {
    env.exec("A_Admin.SetQuestLogEntry(80101, 'PTR quest-log hover', false)")
        .unwrap();
    let mut sim = env.state().borrow_mut();
    sim.selected_quest_log_id = Some(80101);
    let entry = sim
        .quest_log_entries
        .entries
        .iter_mut()
        .find(|quest| quest.quest_id == 80101)
        .expect("supplied quest-log entry");
    entry.reward_items = vec![
        reward(6948, "Hearthstone", "Interface\\Icons\\INV_Misc_Rune_01"),
        reward(2840, "Copper Bar", "Interface\\Icons\\INV_Ingot_02"),
    ];
}

fn create_hover_button(env: &WowLuaEnv) {
    env.exec(
        r#"
        local button = CreateFrame('Button', nil, UIParent, 'SmallQuestRewardItemButtonTemplate')
        __ptrHoverButton = button
        local source = debug.getinfo(button.OnEnter, 'S').source:gsub('\\', '/')
        assert(source:find('Blizzard_UIPanels_Game/Mainline/QuestInfo.lua', 1, true), source)
        assert(button:GetScript('OnEnter') and button:GetScript('OnLeave'), 'original template scripts must be bound')
        "#,
    )
    .unwrap();
}

fn assert_hover(env: &WowLuaEnv, id: u32, item_id: u32, title: &str) {
    env.exec(&format!(
        r#"
        QuestInfoFrame.questLog = true
        local button = __ptrHoverButton
        button:SetID({id}); button.type = 'reward'; button.objectType = 'item'
        button:SetAlpha(1); button:Show()
        local parent = button:GetParent()
        while parent do parent:SetAlpha(1); parent:Show(); parent = parent:GetParent() end
        assert(button:GetEffectiveAlpha() > 0, 'original reward button must be active')
        button:OnEnter()
        local info = GameTooltip:GetPrimaryTooltipInfo()
        local data = GameTooltip:GetPrimaryTooltipData()
        assert(info and info.getterName == 'GetQuestLogItem', 'quest-log hover must select GetQuestLogItem, got ' .. tostring(info and info.getterName))
        assert(data and data.type == Enum.TooltipDataType.Item, 'quest reward tooltip must be an item')
        assert(data.id == {item_id}, 'quest reward tooltip must use supplied item {item_id}')
        assert(data.lines[1].leftText == '{title}', 'exact supplied title, got ' .. tostring(data.lines[1].leftText))
        assert(GameTooltip:GetOwner() == button, 'tooltip owner must be the hovered button')
        assert(GameTooltip:IsShown(), 'tooltip must show on OnEnter')
        button:OnLeave()
        assert(not GameTooltip:IsShown(), 'tooltip must hide on OnLeave')
        "#
    ))
    .unwrap();
}

#[test]
fn ptr_quest_log_item_explicit_quest_selects_supplied_reward_rows() {
    let env = load_env();
    supply_rewards(&env);
    env.state().borrow_mut().selected_quest_log_id = None;
    env.exec(
        r#"
        local get = C_TooltipInfo.GetQuestLogItem
        local first = get('reward', 1, 80101)
        local second = get('reward', 2, 80101)
        assert(first and first.id == 6948 and first.lines[1].leftText == 'Hearthstone', 'explicit questID must select the first supplied reward')
        assert(second and second.id == 2840 and second.lines[1].leftText == 'Copper Bar', 'explicit questID must select the second supplied reward')
        assert(first.lines[1].leftText ~= second.lines[1].leftText, 'distinct supplied rows must produce distinct item tooltips')
        "#,
    )
    .unwrap();
}

#[test]
fn ptr_quest_log_hover_nil_selection_shows_supplied_rewards_and_hides_on_leave() {
    let env = load_env();
    supply_rewards(&env);
    create_hover_button(&env);
    assert_hover(&env, 1, 6948, "Hearthstone");
    assert_hover(&env, 2, 2840, "Copper Bar");
    assert_hover(&env, 1, 6948, "Hearthstone");
}

#[test]
fn ptr_quest_log_item_missing_quest_and_index_return_no_data() {
    let env = load_env();
    supply_rewards(&env);
    env.state().borrow_mut().selected_quest_log_id = None;
    env.exec(
        r#"
        local get = C_TooltipInfo.GetQuestLogItem
        assert(select('#', get('reward', 1, 999999)) == 0, 'missing quest must return no data')
        assert(select('#', get('reward', 3, 80101)) == 0, 'index past the supplied rows must return no data')
        assert(select('#', get('reward', 1)) == 0, 'nil selection with no selected quest must return no data')
        "#,
    )
    .unwrap();
}

#[test]
fn ptr_original_reward_panel_populates_supplied_items_and_onenter_shows_titles() {
    let env = load_env();
    supply_rewards(&env);
    env.exec(
        r#"
        local parent = QuestMapFrame.DetailsFrame.RewardsFrameContainer.RewardsFrame
        QuestInfo_Display(QUEST_TEMPLATE_MAP_REWARDS, parent, nil, nil, true)
        assert(MapQuestInfoRewardsFrame:IsShown(), 'original panel must show supplied rewards')
        for _, want in ipairs({{1, 6948, 'Hearthstone'}, {2, 2840, 'Copper Bar'}}) do
            local index, title = want[1], want[3]
            assert(select(6, GetQuestLogRewardInfo(index)) == want[2])
            local button = MapQuestInfoRewardsFrame.RewardButtons[index]
            assert(button, 'original panel must create reward button '..index)
            assert(button:IsShown() and button.type == 'reward' and button.objectType == 'item', 'original panel must populate a reward item row')
            assert(button.questID == 80101, 'original panel must tag the row with the selected quest')
            assert(button:GetID() == index, 'original panel must set the reward-row id')
            assert(button.Name:GetText() == title, 'original panel must populate the supplied name, got '..tostring(button.Name:GetText()))
        end
        "#,
    ).unwrap();
    check_panel_hovers(&env);
}

fn check_panel_hovers(env: &WowLuaEnv) {
    env.exec(r#"
        for index, itemID in ipairs({6948, 2840}) do
            local button = MapQuestInfoRewardsFrame.RewardButtons[index]
            local title = button.Name:GetText()
            local OnEnter = button:GetScript('OnEnter')
            local OnLeave = button:GetScript('OnLeave')
            assert(OnEnter and OnLeave, 'original template scripts must be bound')
            local parent = button:GetParent()
            while parent do parent:SetAlpha(1); parent:Show(); parent = parent:GetParent() end
            assert(button:GetEffectiveAlpha() > 0, 'panel reward button must be active')
            OnEnter(button)
            local info = GameTooltip:GetPrimaryTooltipInfo()
            local data = GameTooltip:GetPrimaryTooltipData()
            assert(info and info.getterName == 'GetQuestLogItem', 'panel hover must select GetQuestLogItem, got '..tostring(info and info.getterName))
            assert(data and data.type == Enum.TooltipDataType.Item, 'panel reward tooltip must be an item')
            assert(data.id == itemID, 'panel hover must use the supplied item id '..itemID)
            assert(data.lines[1].leftText == title, 'panel hover must show the supplied title, got '..tostring(data.lines[1].leftText))
            assert(GameTooltip:GetOwner() == button, 'tooltip owner must be the hovered panel button')
            assert(GameTooltip:IsShown(), 'tooltip must show on OnEnter')
            OnLeave(button)
            assert(not GameTooltip:IsShown(), 'tooltip must hide on OnLeave')
        end
        "#,
    )
    .unwrap();
}
