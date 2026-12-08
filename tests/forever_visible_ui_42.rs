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
    assert_merchant_hover(6948, "Hearthstone", 1728, "Teebu's Blazing Longsword");
}

#[test]
fn merchant_filtered_hover_selects_gloves() {
    assert_merchant_hover(159, "Refreshing Spring Water", 892, "Gnoll Casting Gloves");
}

const MERCHANT: &str = r#"
    A_Admin.SetMerchantItems(localIds)
    A_Admin.OpenMerchant(false)
    SetMerchantFilter(LE_LOOT_FILTER_ALL)
    MerchantFrame_Update()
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

fn assert_timer_hover(first: u32, cleared: &str, surviving: &str) {
    let env = setup();
    env.exec(&format!(
        "first = {first}; cleared = '{cleared}'; surviving = '{surviving}'"
    ))
    .unwrap();
    env.exec(TIMERS).unwrap();
}

#[test]
fn quest_timer_hover_retains_beacon_identity() {
    assert_timer_hover(80100, "Fading Signal", "Beacon Relay");
}

#[test]
fn quest_timer_hover_retains_courier_identity() {
    assert_timer_hover(80200, "Old Survey", "Courier Dispatch");
}

const TIMERS: &str = r#"
    local second = first + 1
    A_Admin.SetQuestLogEntry(first, cleared, false)
    A_Admin.SetQuestLogEntry(second, surviving, false)
    A_Admin.SetQuestTimer(first, 68)
    A_Admin.SetQuestTimer(second, 251)
    local rows = QuestTimerFrame.activeElements
    assert(#rows == 2, 'two active timers must be visible')
    assert(Lane42Hover(rows[1]) == cleared)
    assert(Lane42Hover(rows[2]) == surviving)
    A_Admin.AdvanceTime(4)
    A_Admin.SetQuestTimer(first, nil)
    assert(#rows == 1 and rows[1].Name:GetText() == SecondsToTime(247), 'surviving countdown')
    assert(C_QuestLog.GetTitleForQuestID(first) == cleared, 'clearing a timer must not remove the quest')
    local title = Lane42Hover(rows[1])
    assert(title == surviving, 'surviving countdown has stale title: ' .. title)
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
        tip:Hide()
        tip:ClearHandlerInfo()
        tip:ClearLines()
        assert(chat:GetScript('OnHyperlinkClick'))(chat, payload, text, 'LeftButton')
        assert(tip:IsVisible() and tip:NumLines() > 0, 'chat click did not open tooltip')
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
    local desc = GameTooltip:GetLeftLine(2):GetText()
    assert(desc:find(GetBindLocation(), 1, true), 'Hearthstone description lost bind location: ' .. desc)
    assert(GameTooltip:GetLeftLine(3):GetText() == "You haven't added this to your action bars")
"#;
