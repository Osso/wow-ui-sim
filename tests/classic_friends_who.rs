//! Friend list icons, the Who window and the player report at the original
//! windows of Mists, Era and Anniversary.
#![cfg(classic_client_api)]

use crate::classic_bags_bank::classic_env;
use crate::common::panel_fixtures::recorded_lua_errors;
use wow_ui_sim::lua_api::WowLuaEnv;

fn assert_no_lua_errors(env: &WowLuaEnv) {
    assert_eq!(recorded_lua_errors(env), Vec::<String>::new());
}

#[test]
fn an_online_battle_net_friend_shows_its_product_icon() {
    let env = classic_env();
    env.exec(
        r#"
        ToggleFriendsFrame(1)
        FriendsList_Update(true)
        local found
        for _, row in ipairs(FriendsFrameFriendsScrollFrame.buttons) do
            if row:IsShown() and row.buttonType == FRIENDS_BUTTON_TYPE_BNET and row.id == 1 then
                found = row
            end
        end
        assert(found, 'the online friend has a row')
        local atlas = found.gameIcon:GetAtlas()
        assert(atlas and atlas:lower() == 'battlenet-clienticon-wow', tostring(atlas))

        local title, small = BNET_CLIENT_WOW, Enum.TitleIconVersion.Small
        assert(C_Texture.IsTitleIconTextureReady(title, small))
        local loaded, file
        C_Texture.GetTitleIconTexture(title, small, function(...) loaded, file = ... end)
        assert(loaded == true and file > 0)
        "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}

/// The window lists the two default Battle.net friends and the character friends.
#[test]
fn the_friends_window_lists_both_kinds_of_friends() {
    let env = classic_env();
    env.exec(
        r#"
        ToggleFriendsFrame(1)
        FriendsList_Update(true)
        function friendRows()
            local names, bnet = {}, 0
            for _, row in ipairs(FriendsFrameFriendsScrollFrame.buttons) do
                if row:IsShown() and row.buttonType == FRIENDS_BUTTON_TYPE_WOW then
                    table.insert(names, (row.name:GetText():match('^[^,]+')))
                elseif row:IsShown() and row.buttonType == FRIENDS_BUTTON_TYPE_BNET then
                    bnet = bnet + 1
                end
            end
            return table.concat(names, ','), bnet
        end
        local names, bnet = friendRows()
        assert(names == 'Arthax,Sylvara,Durotan' and bnet == 2, names..' '..bnet)
        "#,
    )
    .unwrap();
    env.exec("A_Admin.SetManualClock(100) C_FriendList.AddFriend('Varian')")
        .unwrap();
    env.exec("A_Admin.AdvanceTime(.1)").unwrap();
    env.exec(
        r#"
        local names, bnet = friendRows()
        assert(names:find('Varian', 1, true) and bnet == 2, names..' '..bnet)
        "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}

const WHO_HELPERS: &str = r#"
function whoNames()
    local names = {}
    for i = 1, WHOS_TO_DISPLAY do
        if _G['WhoFrameButton'..i]:IsShown() then
            table.insert(names, _G['WhoFrameButton'..i..'Name']:GetText())
        end
    end
    return table.concat(names, ',')
end
function search(query)
    WhoFrameEditBox:SetText(query)
    WhoFrameEditBox_OnEnterPressed(WhoFrameEditBox)
    return whoNames()
end
"#;

fn who_env() -> WowLuaEnv {
    let env = classic_env();
    env.exec(WHO_HELPERS).unwrap();
    env.exec("ShowWhoPanel() assert(WhoFrame:IsVisible())")
        .unwrap();
    env
}

#[test]
fn the_who_window_searches_by_name_zone_class_and_level() {
    let env = who_env();
    env.exec(
        r#"
        for query, expected in pairs({
            [''] = 'Alyth,Brennor',
            ['aly'] = 'Alyth',
            ['z-"Duskwood"'] = 'Brennor',
            ['z-"Duskwood" 1-2'] = '',
            ['c-"Warrior"'] = 'Brennor',
            ['r-"Human"'] = 'Alyth,Brennor',
            ['1-2'] = '',
            [WHO_TAG_EXACT..'Alyth'] = 'Alyth',
            [WHO_TAG_EXACT..'Aly'] = '',
        }) do
            local names = search(query)
            assert(names == expected, query..': '..names)
        end
        "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}

#[test]
fn a_who_column_sorts_and_reverses_the_rows() {
    let env = who_env();
    env.exec("A_Admin.SetManualClock(100) search('') WhoFrameColumnHeader1:Click()")
        .unwrap();
    // The sort event is queued.
    env.exec("A_Admin.AdvanceTime(.1) assert(whoNames() == 'Alyth,Brennor', whoNames())")
        .unwrap();
    env.exec("WhoFrameColumnHeader1:Click() A_Admin.AdvanceTime(.1)")
        .unwrap();
    env.exec("assert(whoNames() == 'Brennor,Alyth', whoNames())")
        .unwrap();
    env.exec("WhoFrameColumnHeader4:Click() A_Admin.AdvanceTime(.1)")
        .unwrap();
    env.exec("assert(whoNames() == 'Alyth,Brennor', 'Paladin comes before Warrior')")
        .unwrap();
    assert_no_lua_errors(&env);
}

#[test]
fn a_search_without_the_window_keeps_its_rows() {
    let env = who_env();
    env.exec(
        r#"
        assert(search('aly') == 'Alyth')
        HideUIPanel(FriendsFrame)
        C_FriendList.SendWho(WHO_TAG_EXACT..'Brennor', Enum.SocialWhoOrigin.Item)
        assert(C_FriendList.GetNumWhoResults() == 1)
        assert(C_FriendList.GetWhoInfo(1).fullName == 'Alyth')
        "#,
    )
    .unwrap();
    let query = env.state().borrow().who_routing.last_query.clone();
    assert_eq!(query.as_deref(), Some("x-Brennor"));
    assert_no_lua_errors(&env);
}

const REPORT: &str = r#"
local context = { guid = UnitGUID('player') }
assert(UnitPopupReportInWorldButtonMixin:CanShow(context))
local kind, cheating = Enum.ReportType.InWorld, Enum.ReportMajorCategory.Cheating
A_Admin.SetReportMajorCategories(kind, cheating)
A_Admin.SetReportMinorCategories(kind, cheating, false, Enum.ReportMinorCategory.Botting)
UnitPopupReportInWorldButtonMixin:OnClick(context)
assert(ReportFrame:IsVisible() and not ReportFrame.ReportButton:IsEnabled())
ReportFrame.ReportingMajorCategoryDropdown:OpenMenu()
local row
local frame = EnumerateFrames()
while frame do
    for _, region in ipairs({frame:GetRegions()}) do
        if frame:IsVisible() and region:IsObjectType('FontString')
            and region:GetText() == REPORTING_MAJOR_CATEGORY_CHEATING then
            row = frame
        end
    end
    frame = EnumerateFrames(frame)
end
assert(row, 'the category menu has a row'):Click()
local minor
for button in ReportFrame.MinorCategoryButtonPool:EnumerateActive() do minor = button end
assert(minor.Text:GetText() == REPORTING_MINOR_CATEGORY_BOTTING)
minor:Click()
assert(ReportFrame.ReportButton:IsEnabled())
ReportFrame.ReportButton:Click()
assert(ReportFrame.ThankYouText:IsShown(), 'the result event changes the window')
"#;

#[test]
fn the_unit_menu_reports_a_player() {
    let env = classic_env();
    env.exec(
        "assert(not UnitPopupReportInWorldButtonMixin:CanShow({ guid = UnitGUID('player') }))",
    )
    .unwrap();
    env.state().borrow_mut().report_player_eligible = true;
    env.exec(REPORT).unwrap();
    let guid: String = env.eval("return UnitGUID('player')").unwrap();
    let sim = env.state().borrow();
    let [report] = &sim.submitted_reports[..] else {
        panic!("one report expected: {:?}", sim.submitted_reports);
    };
    assert_eq!((report.report_type, report.major_category), (1, 2));
    assert_eq!(report.minor_flags, 128);
    assert_eq!(report.target_guid.as_deref(), Some(guid.as_str()));
    drop(sim);
    assert_no_lua_errors(&env);
}
