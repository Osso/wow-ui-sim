#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

const EXECUTE_CONSOLE: &str = r#"
    RegisterCVar('lane76Brightness', '0')
    RegisterCVar('lane76Contrast', '0')
    DeveloperConsole:ExecuteCommand('lane76Brightness 7')
    DeveloperConsole:ExecuteCommand('lane76Contrast 14')
    assert(GetCVar('lane76Brightness') == '7' and GetCVar('lane76Contrast') == '14')
"#;

const LIST_CONSOLE: &str = r#"
    RegisterCVar('lane76Gamma', '0')
    RegisterCVar('lane76Bloom', '0')
    A_Admin.SetControlKeyDown(true)
    local console = assert(DeveloperConsole)
    for _, key in ipairs({'lane76Gamma', 'lane76Bloom'}) do
        console:Clear()
        local query = key:sub(7):lower()
        console.EditBox:SetText(query)
        console.EditBox:SetCursorPosition(#query)
        console:OnEditBoxTabPressed()
        local found = false
        for _, message in ipairs(console.savedVars.messageHistory) do
            if message[1] == "'" .. key .. "'" then found = true end
        end
        assert(found, 'control-tab must list ' .. key)
    end
"#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn retail_console_exec_writes_two_registered_cvars(env: &WowLuaEnv) {
    env.exec(EXECUTE_CONSOLE).unwrap();
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn retail_console_prints_distinct_control_tab_matches(env: &WowLuaEnv) {
    env.exec(LIST_CONSOLE).unwrap();
}
}

use wow_ui_sim::c_api::c_cinematic_list::UiCinematic;
use wow_ui_sim::screen::ScreenKind;

fn cinematic_menu() -> WowLuaEnv {
    use crate::common::blizzard_addon_harness::{
        blizzard_ui_dir, load_blizzard_addon_closure_for_screen_into_env,
        new_blizzard_addon_glue_env,
    };
    let ui = blizzard_ui_dir();
    let env = new_blizzard_addon_glue_env(&ui);
    env.state().borrow_mut().ui_cinematics = vec![movie(1, 115), movie(2, 294)];
    load_blizzard_addon_closure_for_screen_into_env(
        &env,
        &ui,
        ScreenKind::CharacterSelect,
        &["Blizzard_GlueXML"],
        &[],
    );
    env
}

fn movie(order_id: i32, movie_id: i32) -> UiCinematic {
    UiCinematic {
        expansion: 0,
        movie_ids: vec![movie_id],
        button_up_atlas: "StreamCinematic-Classic-Up".into(),
        button_down_atlas: "StreamCinematic-Classic-Down".into(),
        title: Some(format!("Cinema {order_id}")),
        disable_auto_play: false,
        order_id,
    }
}

const MOVIE_BUTTONS: &str = r#"
    local list = CinematicsMenu.ButtonList
    local function movieButton(index)
        local button = CreateFrame('Button', nil, list, 'CinematicsMenuButtonTemplate')
        button.listIndex = index
        return button
    end
    local first, second = movieButton(2), movieButton(1)
"#;

#[test]
fn retail_cinematics_distinguishes_local_and_partial_movies() {
    let env = cinematic_menu();
    {
        let mut sim = env.state().borrow_mut();
        sim.performance_inputs.movie_file_ids.insert(115, 7115);
        sim.performance_inputs.local_movie_files.insert(7115);
        sim.playable_movies.insert(115);
    }
    env.exec(&format!(
        "{MOVIE_BUTTONS}{}",
        r#"
        A_Admin.SetMovieDownloadProgress(115, false, 120, 120)
        A_Admin.SetMovieDownloadProgress(294, false, 30, 150)
        first:UpdateState()
        second:UpdateState()
        assert(first:GetText() == 'Cinema 1' and first.PlayButton:IsShown())
        assert(not first.DownloadIcon:IsShown())
        assert(second:GetText() == 'Cinema 2' and second.DownloadIcon:IsShown())
        assert(not second.PlayButton:IsShown())
    "#
    ))
    .unwrap();
}

const STREAMING_MOVIES: &str = r#"
    for _, id in ipairs({115, 294}) do A_Admin.SetMovieDownloadProgress(id, true, 10, 150) end
    for _, button in ipairs({first, second}) do button:UpdateState() end
    assert(first.PlayButton:IsShown() and not first.PlayButton:IsDesaturated())
    assert(second.StreamingIcon:IsShown() and second.PlayButton:IsDesaturated())
"#;

#[test]
fn retail_cinematics_distinguishes_playable_streams() {
    let env = cinematic_menu();
    env.state().borrow_mut().playable_movies.insert(115);
    env.exec(&[MOVIE_BUTTONS, STREAMING_MOVIES].concat())
        .unwrap();
}

const START_MOVIES: &str = r#"
    A_Admin.SetMovieDownloadProgress(115, false, 10, 120)
    A_Admin.SetMovieDownloadProgress(294, false, 20, 150)
    first:OnSelected()
    assert(first.StreamingIcon:IsShown() and not second.StreamingIcon:IsShown())
    second:OnSelected()
    assert(second.StreamingIcon:IsShown() and first.StreamingIcon:IsShown())
"#;

#[test]
fn retail_cinematics_starts_only_the_clicked_movie() {
    cinematic_menu()
        .exec(&[MOVIE_BUTTONS, START_MOVIES].concat())
        .unwrap();
}

const CANCEL_MOVIES: &str = r#"
    for _, id in ipairs({115, 294}) do A_Admin.SetMovieDownloadProgress(id, true, 30, 150) end
    second:OnSelected()
    first:UpdateState()
    assert(second.DownloadIcon:IsShown() and first.StreamingIcon:IsShown())
    assert(second.StatusBar:IsShown() and second.StatusBar:GetValue() == 30)
    first:OnSelected()
    assert(first.DownloadIcon:IsShown() and not first.StreamingIcon:IsShown())
"#;

#[test]
fn retail_cinematics_pauses_only_the_clicked_movie() {
    cinematic_menu()
        .exec(&[MOVIE_BUTTONS, CANCEL_MOVIES].concat())
        .unwrap();
}

#[test]
fn retail_unsupplied_expansion_display_comes_from_client_records() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
            assert(GetClientDisplayExpansionLevel() == 11)
            local current = GetExpansionDisplayInfo(11)
            assert(current.logo == 7242277 and current.textureKit == "midnight")
            assert(#current.features == 3 and current.features ~= GetExpansionDisplayInfo(11).features)
            assert(GetExpansionDisplayInfo(0).logo == 538639)
            assert(GetExpansionDisplayInfo(12) == nil and GetExpansionDisplayInfo(11, 2) == nil)
        "#,
        )
        .unwrap();
}

#[test]
fn retail_character_lock_uses_current_expansion_offer() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_glue_smoke_shape(
        &["Blizzard_GlueXML"],
        &[],
        |env, _| {
            for available in [true, false] {
                use wow_ui_sim::client_profile::ACTIVE;
                let highest_owned = ACTIVE.current_expansion_level() - i32::from(available);
                env.state().borrow_mut().account_expansion_level = Some(highest_owned);
                let can_unlock: bool = env.eval(r#"
                    local row = { lockCharacterSelectButton = { isLockedByExpansion = true } }
                    return CharacterSelectListNotificationButtonMixin.CanUnlockByExpansionPurchase(row)
                "#).unwrap();
                assert_eq!(can_unlock, available);
            }
        },
    );
}

const LORE: &str = r#"
    A_Admin.SetQuestCampaignHeaders('[{"id":91001,"name":"Lantern Road"},{"id":91002,"name":"Harbor Watch"}]')
    C_QuestLog.UpdateCampaignHeaders()
    SetCVar('questLogOpen', 1)
    C_Map.OpenWorldMap(2248)
    local view = QuestMapFrame.QuestsFrame.CampaignOverview
    for i, text in ipairs({'The lantern stays lit.', 'The harbor bell rings.'}) do
        QuestMapFrame:ShowCampaignOverview(91000 + i)
        local found = false
        for line in view.linePool:EnumerateActive() do
            if line:IsShown() and line:GetText() == text then found = true end
        end
        assert(found, 'campaign overview must show ' .. text)
    end
"#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn retail_campaign_overview_shows_requested_lore(env: &WowLuaEnv) {
    use wow_ui_sim::c_api::c_lore_text::LoreTextEntry;
    let shared = env.state();
    let mut state = shared.borrow_mut();
    for (id, text) in [(91001, "The lantern stays lit."), (91002, "The harbor bell rings.")] {
        state.campaign_lore.insert(id, vec![LoreTextEntry { text: text.into(), is_header: false }]);
    }
    drop(state);
    env.exec(LORE).unwrap();
}
}

const REPORT_SENDER: &str = r#"
    for i, name in ipairs({'Lyria-TestRealm', 'Maren-TestRealm'}) do
        local id = 91000 + i
        local guid = 'Player-1-0000000' .. i
        A_Admin.SetRetainedChatLineSender(id, guid, name)
        local link = LinkUtil.FormatLink(LinkTypes.ReportCensoredMessage, 'Report chat', id)
        local linkData, display = LinkUtil.SplitLink(link)
        LinkUtil.ProcessLink(linkData, display, {})
        local report = assert(ReportFrame:GetAttribute('initiate_report'))
        assert(report.reportInfo.reportedChatInline)
        assert(report.reportInfo.reportTarget == guid)
        assert(report.playerName == name)
    end
"#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn retail_censored_chat_report_uses_original_line_sender(env: &WowLuaEnv) {
    env.exec(REPORT_SENDER).unwrap();
}
}
