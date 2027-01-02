#![cfg(feature = "client-wowforever")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn setup() -> WowLuaEnv {
    let env = crate::common::forever_game_env();
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env.exec(HELPERS).unwrap();
    env
}

const HELPERS: &str = r#"
    local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
    if popup then popup:GetButton2():Click() end
    A_Admin.SetManualClock(100)

    function Lane42Hover(frame)
        assert(frame:IsVisible(), 'original hover target must be visible')
        GameTooltip:Hide()
        GameTooltip:ClearHandlerInfo()
        GameTooltip:ClearLines()
        A_Admin.SetMouseOverFrame(frame)
        assert(frame:GetScript('OnEnter'))(frame, true)
        assert(GameTooltip:IsVisible() and GameTooltip:NumLines() > 0, 'hover must open tooltip')
        return GameTooltip:GetLeftLine(1):GetText()
    end
"#;

fn assert_merchant_hover(excluded: u32, excluded_name: &str, visible: u32, visible_name: &str) {
    let env = setup();
    env.exec(&format!("localIds = {{{excluded}, {visible}}}; localNames = {{\"{excluded_name}\", \"{visible_name}\"}}"))
        .unwrap();
    env.exec(MERCHANT).unwrap();
}

#[test]
fn merchant_filtered_hover_selects_sword() {
    assert_merchant_hover(6948, "Hearthstone", 19168, "Blackguard");
}

#[test]
fn merchant_filtered_hover_selects_helm() {
    assert_merchant_hover(159, "Refreshing Spring Water", 12640, "Lionheart Helm");
}

const MERCHANT: &str = r#"
    A_Admin.SetMerchantItems(localIds)
    A_Admin.OpenMerchant(false)
    SetMerchantFilter(LE_LOOT_FILTER_ALL)
    MerchantFrame_Update()
    assert(MerchantFrame:IsVisible() and not MerchantFrame.FilterDropdown:IsShown(), 'rule 101')
    A_Admin.SetGameRule('MerchantFilterDisabled', nil)
    MerchantFrame_Update()
    assert(MerchantFrame.FilterDropdown:IsVisible())
    local button = MerchantItem1ItemButton
    local function checkHover(index)
        local expected = localNames[index]
        assert(MerchantItem1Name:GetText() == expected, 'first visible offer: ' .. expected)
        local title = Lane42Hover(button)
        local data = assert(GameTooltip:GetPrimaryTooltipData())
        assert(data.id == localIds[index] and title == expected, 'wrong offer tooltip: ' .. title)
    end
    checkHover(1)
    local dropdown = MerchantFrame.FilterDropdown
    dropdown:GenerateMenu()
    dropdown:OpenMenu()
    local menu = assert(Menu.GetManager():GetOpenMenu())
    local row
    for _, child in ipairs({menu:GetChildren()}) do
        if child.fontString and child.fontString:GetText() == ITEM_BIND_ON_EQUIP then
            row = child
            break
        end
    end
    assert(row and row:IsVisible(), 'Binds when equipped entry not shown')
    row:Click()
    assert(GetMerchantFilter() == LE_LOOT_FILTER_BOE and GetMerchantNumItems() == 1)
    checkHover(2)
"#;

fn assert_timer_expiry(id: u32, title: &str, seconds: u32) {
    let env = setup();
    env.exec(&format!(
        "quest = {id}; title = '{title}'; seconds = {seconds}"
    ))
    .unwrap();
    env.exec(TIMER_EXPIRY).unwrap();
}

#[test]
fn quest_timer_hides_expired_signal() {
    assert_timer_expiry(80100, "Fading Signal", 31);
}

#[test]
fn quest_timer_hides_expired_survey() {
    assert_timer_expiry(80200, "Old Survey", 53);
}

const TIMER_EXPIRY: &str = r#"
    A_Admin.SetQuestLogEntry(quest, title, false)
    A_Admin.SetQuestTimer(quest, seconds)
    local row = QuestTimerFrame.activeElements[1]
    local onUpdate = QuestTimerFrame:GetScript('OnUpdate')
    assert(Lane42Hover(row) == title)
    assert(row.Name:GetText() == SecondsToTime(seconds):gsub('|4(.-):(.-);', '%2'), 'countdown at start')
    A_Admin.AdvanceTime(seconds)
    onUpdate(QuestTimerFrame, seconds)
    assert(row:IsVisible() and row.Name:GetText() == nil, 'exact zero stays visible with blank text')
    A_Admin.AdvanceTime(1)
    onUpdate(QuestTimerFrame, 1)
    assert(not row:IsShown() and not QuestTimerFrame:IsShown(), 'negative remainder must release the row')
    assert(C_QuestLog.GetTitleForQuestID(quest) == title, 'expiry must not remove the quest')
    A_Admin.SetQuestTimer(quest, 0)
    assert(not QuestTimerFrame:IsShown(), 'stored zero must not create a row')
"#;

fn assert_achievement_click(id: u32, title: &str) {
    let env = setup();
    env.exec(&format!("achievement = {id}; expectedTitle = '{title}'"))
        .unwrap();
    env.exec(CHAT_LINKS).unwrap();
}

#[test]
fn achievement_chat_click_opens_dun_morogh_tooltip() {
    assert_achievement_click(627, "Explore Dun Morogh");
}

#[test]
fn achievement_chat_click_opens_durotar_tooltip() {
    assert_achievement_click(728, "Explore Durotar");
}

const CHAT_LINKS: &str = r#"
    local chat = ChatFrame1
    local tip = ItemRefTooltip
    local function click(text, expected)
        assert(chat:IsVisible(), 'original General chat frame must be visible')
        chat:AddMessage(text)
        local payload = assert(text:match('|H([^|]+)|h'))
        A_Admin.AdvanceTime(0.3)
        assert(chat:GetScript('OnHyperlinkClick'))(chat, payload, text, 'LeftButton')
        A_Admin.AdvanceTime(0.3)
        assert(tip:IsVisible() and tip:NumLines() > 0, 'chat click did not open tooltip: ' .. expected)
        local title = tip:GetLeftLine(1):GetText()
        assert(title == expected, 'wrong chat tooltip title: ' .. title)
    end
    click(assert(C_Spell.GetSpellLink(19750)), 'Flash of Light')
    click(assert(GetAchievementLink(achievement)), expectedTitle)
"#;

fn assert_hearthstone_hover(location: &str) {
    let env = setup();
    env.exec(&format!("A_Admin.SetBindLocation('{location}')"))
        .unwrap();
    // Not a class spell: the book has it only when the player learned it.
    env.exec("A_Admin.LearnSpell(8690)").unwrap();
    env.exec(SPELLBOOK).unwrap();
}

#[test]
fn hearthstone_spellbook_hover_shows_northridge() {
    assert_hearthstone_hover("Northridge Inn");
}

#[test]
fn hearthstone_spellbook_hover_shows_wayfarer() {
    assert_hearthstone_hover("Wayfarer Lodge");
}

const SPELLBOOK: &str = r#"
    PlayerSpellsUtil.ToggleSpellBookFrame()
    local book = PlayerSpellsFrame.SpellBookFrame
    local button
    for _, item in book.PagedSpellsFrame:EnumerateFrames() do
        if item:IsVisible() and item.spellBookItemInfo and item.spellBookItemInfo.spellID == 8690 then
            button = item.Button
            break
        end
    end
    assert(button, 'original Hearthstone icon not found')
    assert(Lane42Hover(button) == 'Hearthstone')
    -- Line 2 is the cast time.
    local desc = GameTooltip:GetLeftLine(3):GetText()
    assert(desc:find(GetBindLocation(), 1, true), 'Hearthstone description lost bind location: ' .. desc)
    assert(GameTooltip:GetLeftLine(4):GetText() == "You haven't added this to your action bars")
"#;
