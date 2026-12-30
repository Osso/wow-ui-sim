#![cfg(feature = "gui")]

use crate::common;
use crate::common::blizzard_ui_dir;

#[cfg(not(feature = "client-wrath"))]
use iced::Point;
#[cfg(not(feature = "client-wrath"))]
use sim_gui::iced_app::{build_hittable_rects, frame_collect::collect_hittable_frames};
use wow_ui_sim::loader::{discover_blizzard_addons_for_screen, load_addon};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::startup::settle_headless_startup;

fn load_blizzard_screen(screen: ScreenKind) -> common::LockedEnv {
    load_blizzard_screen_with_setup(screen, |_| {})
}

fn load_blizzard_screen_with_setup(
    screen: ScreenKind,
    configure: impl FnOnce(&WowLuaEnv),
) -> common::LockedEnv {
    common::lock_env(move || {
        let env = WowLuaEnv::new_for_screen(screen).expect("Failed to create Lua environment");
        #[cfg(any(
            feature = "client-retail",
            feature = "client-ptr",
            feature = "client-wowforever"
        ))]
        env.exec("SetCVar('showScreenNarrationDialog', '0')")
            .expect("the player answered the narrator question of the first login");
        configure(&env);
        env.set_screen_size(1024.0, 768.0);
        env.set_screen_mode(screen);

        let ui = blizzard_ui_dir();
        let addons = discover_blizzard_addons_for_screen(&ui, screen);
        for (name, toc_path) in &addons {
            if let Err(err) = load_addon(&env.loader_env(), toc_path) {
                panic!("[load {name}] FAILED: {err}");
            }
        }

        env.apply_post_load_workarounds();
        settle_headless_startup(&env);
        env
    })
}

#[cfg(feature = "client-mists")]
fn new_mists_api_env() -> common::LockedEnv {
    common::lock_env(|| WowLuaEnv::new().expect("Mists API environment should initialize"))
}

#[cfg(not(feature = "client-wrath"))]
fn hit_test_like_gui(env: &WowLuaEnv, pos: Point) -> Option<u64> {
    let mut state = env.state().borrow_mut();
    state.ensure_layout_rects();
    let strata_buckets = state
        .get_strata_buckets()
        .expect("visible strata buckets should exist")
        .clone();
    let collected = collect_hittable_frames(&state.widgets, &strata_buckets);
    let hittable = build_hittable_rects(&collected, &state.widgets);

    let rect_for = |id| {
        hittable
            .iter()
            .find_map(|(hid, rect, _)| (*hid == id).then_some(*rect))
    };

    let mut current = hittable
        .iter()
        .rev()
        .find_map(|(id, rect, _)| rect.contains(pos).then_some(*id))?;

    loop {
        let next = state.widgets.get(current).and_then(|frame| {
            frame.children.iter().rev().find_map(|child_id| {
                rect_for(*child_id)
                    .filter(|rect| rect.contains(pos))
                    .map(|_| *child_id)
            })
        });

        match next {
            Some(child_id) => current = child_id,
            None => return Some(current),
        }
    }
}

#[cfg(not(feature = "client-wrath"))]
fn frame_chain(env: &WowLuaEnv, frame_id: u64) -> Vec<String> {
    let state = env.state().borrow();
    let mut chain = Vec::new();
    let mut current = Some(frame_id);

    while let Some(id) = current {
        let Some(frame) = state.widgets.get(id) else {
            break;
        };
        chain.push(frame.name.clone().unwrap_or_else(|| format!("#{id}")));
        current = frame.parent_id;
    }

    chain
}

#[cfg(not(feature = "client-wrath"))]
fn frame_center(env: &WowLuaEnv, frame_path: &str) -> Point {
    let mut state = env.state().borrow_mut();
    state.ensure_layout_rects();

    let mut segments = frame_path.split('.');
    let root_name = segments.next().expect("frame path should have a root");
    let mut frame_id = state
        .widgets
        .get_id_by_name(root_name)
        .expect("root frame should exist in the widget registry");

    for segment in segments {
        frame_id = state
            .widgets
            .get(frame_id)
            .and_then(|frame| frame.children_keys.get(segment))
            .copied()
            .unwrap_or_else(|| panic!("frame path segment `{segment}` should exist: {frame_path}"));
    }

    let rect = state
        .widgets
        .get(frame_id)
        .and_then(|frame| frame.layout_rect)
        .expect("frame should have a layout rect");

    Point::new(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0)
}

// VERIFIED (simulator): a default Mists Game environment keeps its placeholder.
#[cfg(feature = "client-mists")]
#[test]
fn mists_game_bootstrap_keeps_synthetic_chat_frame() {
    let env = new_mists_api_env();
    let chat_frame_exists: bool = env
        .eval("return type(ChatFrame1) == 'table'")
        .expect("Mists Game ChatFrame1 presence should be queryable");
    assert!(chat_frame_exists);
}

// VERIFIED (R88ao, Mists Classic 5.5.4.70631): display expansion level is 4.
// INFERRED (R88ao, Mists Classic 5.5.4.70631 applied to cached
// 5.5.4.70268): the level applies to its Glue consumer.
#[cfg(feature = "client-mists")]
#[test]
fn mists_client_display_expansion_level_returns_four() {
    test_timeout! {
        let env = common::lock_env(|| WowLuaEnv::new().unwrap());
        let level: i32 = env.eval("return GetClientDisplayExpansionLevel()").unwrap();
        assert_eq!(level, 4, "R88ao verifies the Mists display expansion level");
    }
}

#[cfg(feature = "client-wowforever")]
const FOREVER_LOGIN_BACKGROUND: &str = r#"
    local file
    hooksecurefunc(LoginBackgroundModel, "SetModel", function(_, value) file = value end)
    SetLoginScreenModel(LoginBackgroundModel)
    return file
"#;

// The simulator records no login sound requests on Forever, so the test watches the calls of the stock code.
#[cfg(feature = "client-wowforever")]
const FOREVER_LOGIN_SOUND: &str = r#"
    local music, ambience
    hooksecurefunc("PlayGlueMusic", function(kit) music = kit end)
    hooksecurefunc("PlayGlueAmbience", function(kit) ambience = kit end)
    GlueParent_SetScreen("login")
    return music, ambience
"#;

// Forever 1.60.1.70707 UIExpansionDisplayInfo, level 0: what the login screen uses.
#[cfg(feature = "client-wowforever")]
#[test]
fn forever_login_screen_uses_the_display_record_assets() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::Login);
        let logo: i32 = env.eval("return AccountLogin.UI.GameLogo:GetTexture()").unwrap();
        assert_eq!(logo, 8205333);
        let background: i32 = env.eval(FOREVER_LOGIN_BACKGROUND).unwrap();
        assert_eq!(background, 7955575);
        let sound: (i32, i32) = env.eval(FOREVER_LOGIN_SOUND).unwrap();
        assert_eq!(sound, (47598, 9902));
    }
}

// INFERRED (R88ao, Mists Classic 5.5.4.70631 applied to cached 5.5.4.70268):
// startup opens MovieFrame; the absent-result pair (false, 2) takes the cached
// failed-start close path.
// UNKNOWN (R88ao, Mists Classic 5.5.4.70631): results for available records and
// files depend on data and playback state.
// INFERRED (R88ar, Mists Classic 5.5.4.70631 applied to cached 5.5.4.70268):
// the Game-only chat TOCs are absent on Mists Glue.
// The Wrath cache has no GlueXML, so there is no AccountLogin frame.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn login_boot_hides_non_login_frontend_frames() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::Login);

        assert_glue_login_account_helpers_available(&env);

        assert_glue_login_helper_errors_absent(&env);

        assert_account_login_visible(&env);

        #[cfg(classic_client_api)]
        assert_classic_glue_chat_frame_absent(&env);

        // R62: Retail AccountLogin chat visibility is UNKNOWN. Its unconditional
        // shared definition must not be replaced or forced hidden. Other profiles
        // retain their independently supported visibility assertion.
        #[cfg(not(feature = "client-retail"))]
        assert_login_chat_frame_hidden(&env);

        // R62 / tracker107: Retail chat-role dock visibility has the same
        // UNKNOWN native filtering/parent-visibility boundary as ChatFrame1.
        #[cfg(not(feature = "client-retail"))]
        assert_login_chat_dock_hidden(&env);

        assert_character_customization_hidden(&env);
    }
}

#[cfg(not(feature = "client-wrath"))]
fn assert_glue_login_account_helpers_available(env: &WowLuaEnv) {
    let stubs_present: bool = env
        .eval(
            r#"
                return type(GetSavedAccountName) == "function"
                    and type(SetSavedAccountName) == "function"
                    and type(GetSavedAccountList) == "function"
                    and type(SetUsesToken) == "function"
                    and type(WasScreenFirstDisplayed) == "function"
                    and type(C_Login.IsLoginReady) == "function"
                "#,
        )
        .expect("glue login stubs should be callable");
    assert!(
        stubs_present,
        "login boot should expose required glue account helpers"
    );
}

#[cfg(not(feature = "client-wrath"))]
fn assert_glue_login_helper_errors_absent(env: &WowLuaEnv) {
    let missing_stub_errors: Vec<String> = env
        .state()
        .borrow()
        .lua_errors
        .iter()
        .filter(|msg| {
            msg.contains("GetSavedAccountName")
                || msg.contains("IsLoginReady")
                || msg.contains("WasScreenFirstDisplayed")
        })
        .cloned()
        .collect();
    assert!(
        missing_stub_errors.is_empty(),
        "login boot should not error on glue account helpers: {missing_stub_errors:#?}"
    );
}

#[cfg(not(feature = "client-wrath"))]
fn assert_account_login_visible(env: &WowLuaEnv) {
    let account_login_visible: bool = env
        .eval("return AccountLogin ~= nil and AccountLogin:IsShown()")
        .expect("AccountLogin visibility should be queryable");
    assert!(
        account_login_visible,
        "login screen should show AccountLogin"
    );
}

#[cfg(classic_client_api)]
fn assert_classic_glue_chat_frame_absent(env: &WowLuaEnv) {
    let chat_frame_exists: bool = env
        .eval("return ChatFrame1 ~= nil")
        .expect("ChatFrame1 presence should be queryable");
    assert!(
        !chat_frame_exists,
        "the glue screens must not create a chat placeholder"
    );
    let chat_addons_loaded: (bool, bool) = env
        .eval(
            r#"
                    return C_AddOns.IsAddOnLoaded('Blizzard_ChatFrameBase'),
                        C_AddOns.IsAddOnLoaded('Blizzard_ChatFrame')
                    "#,
        )
        .expect("chat addon load state should be queryable");
    assert_eq!(chat_addons_loaded, (false, false));
}

#[cfg(not(any(feature = "client-retail", feature = "client-wrath")))]
fn assert_login_chat_frame_hidden(env: &WowLuaEnv) {
    let chat_frame_visible: bool = env
        .eval("return ChatFrame1 ~= nil and ChatFrame1:IsShown()")
        .expect("ChatFrame1 visibility should be queryable");
    assert!(
        !chat_frame_visible,
        "plain login screen should not show the front-end chat frame"
    );
}

#[cfg(not(any(feature = "client-retail", feature = "client-wrath")))]
fn assert_login_chat_dock_hidden(env: &WowLuaEnv) {
    let chat_dock_visible: bool = env
        .eval("return GeneralDockManager ~= nil and GeneralDockManager:IsShown()")
        .expect("GeneralDockManager visibility should be queryable");
    assert!(
        !chat_dock_visible,
        "plain login screen should not show the chat dock"
    );
}

#[cfg(not(feature = "client-wrath"))]
fn assert_character_customization_hidden(env: &WowLuaEnv) {
    let char_customize_visible: bool = env
        .eval("return CharCustomizeFrame ~= nil and CharCustomizeFrame:IsShown()")
        .expect("CharCustomizeFrame visibility should be queryable");
    assert!(
        !char_customize_visible,
        "plain login screen should not show character customization"
    );
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn login_boot_skips_current_known_glue_errors() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::Login);
        env.exec("assert(AccountLogin, 'no glue screen')").unwrap();

        let errors = env.state().borrow().lua_errors.clone();
        let unexpected: Vec<String> = errors
            .into_iter()
            .filter(|msg| {
                msg.contains("CHARACTER_DUPLICATE_LOGON")
                    || msg.contains("previewPanel")
                    || msg.contains("AlertFrame_SetDuration")
                    || msg.contains("PlayerLocation")
                    || msg.contains("QuickJoinToastButton")
            })
            .collect();

        assert!(
            unexpected.is_empty(),
            "login boot should not hit the current glue runtime gaps: {unexpected:#?}"
        );
    }
}

#[test]
#[cfg(feature = "client-wowforever")]
fn forever_login_state_supports_glue_screen_transitions() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::Login);
        env.exec(r#"
            assert(GlueParent_IsScreenValid("login"))
            assert(GlueParent_GetBestScreen() == "login")
        "#).expect("Forever login consumers should accept the login-state table");

        env.set_screen_mode(ScreenKind::CharacterSelect);
        env.exec(r#"
            assert(not GlueParent_IsScreenValid("login"))
            assert(GlueParent_IsScreenValid("charselect"))
        "#).expect("Forever glue consumers should observe the connected screen state");

        env.set_screen_mode(ScreenKind::Login);
        env.exec(r#"
            assert(GlueParent_IsScreenValid("login"))
            assert(GlueParent_GetBestScreen() == "login")
        "#).expect("Forever glue consumers should observe the return to login");

        let login_state_errors: Vec<String> = env.state().borrow().lua_errors.iter()
            .filter(|error| error.contains("loginState"))
            .cloned()
            .collect();
        assert!(login_state_errors.is_empty(),
            "login boot should not fail to read login state: {login_state_errors:#?}");
    }
}

#[test]
#[cfg(feature = "client-wowforever")]
fn forever_login_boot_has_no_lua_errors() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::Login);
        let errors = env.state().borrow().lua_errors.clone();
        assert!(errors.is_empty(), "Forever login Lua errors: {errors:#?}");
        assert!(env.eval::<bool>("return AccountLogin:IsShown() and GlueParent_GetBestScreen() == 'login'")
            .expect("login screen should remain selected and visible"));
    }
}

// The Wrath cache has no SettingsPanel.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn login_boot_keeps_settings_preview_panels_wired_to_settings_panel() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::Login);

        let (font_preview, quest_preview): (bool, bool) = env
            .eval(
                r#"
                return SettingsPanel ~= nil and SettingsPanel.AccessibilityFontPreview ~= nil,
                       SettingsPanel ~= nil and SettingsPanel.QuestTextPreview ~= nil
                "#,
            )
            .expect("settings preview panel wiring should be queryable");

        assert!(
            font_preview,
            "login boot should keep SettingsPanel.AccessibilityFontPreview wired"
        );
        assert!(
            quest_preview,
            "login boot should keep SettingsPanel.QuestTextPreview wired"
        );
    }
}

// INFERRED (R88ao, Mists Classic 5.5.4.70631 applied to cached 5.5.4.70268):
// the absent-result pair (false, 2) follows the cached close path, so AccountLogin's
// original hit targets are used.
// UNKNOWN (R88ao, Mists Classic 5.5.4.70631): results for available records and
// files depend on data and playback state.
// The Wrath cache has no GlueXML, so it has no AccountLogin frame.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn the_first_login_asks_once_about_the_screen_narrator() {
    test_timeout! {
        let env = load_blizzard_screen_with_setup(ScreenKind::Login, |env| {
            env.exec("SetCVar('showScreenNarrationDialog', '1')").unwrap();
        });
        env.exec(
            r#"
            local dialog = assert(StaticPopup_Visible('SCREEN_NARRATOR_CHOICE'))
            assert(GetCVar('showScreenNarrationDialog') == '0')
            StaticPopup_Hide('SCREEN_NARRATOR_CHOICE')
            GlueParent_CheckScreenNarrator()
            assert(not StaticPopup_Visible('SCREEN_NARRATOR_CHOICE'))
            "#,
        )
        .unwrap();
    }
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn login_editboxes_gain_focus_when_clicking_their_visible_centers() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::Login);

        let account_center = frame_center(&env, "AccountLogin.UI.AccountEditBox");
        let password_center = frame_center(&env, "AccountLogin.UI.PasswordEditBox");

        let account_hit = hit_test_like_gui(&env, account_center)
            .expect("account edit box center should hit some widget");
        let password_hit = hit_test_like_gui(&env, password_center)
            .expect("password edit box center should hit some widget");

        click_account_editbox_and_assert_focus(&env, account_hit);
        click_password_editbox_and_assert_focus(&env, password_hit);
    }
}

#[cfg(not(feature = "client-wrath"))]
fn click_account_editbox_and_assert_focus(env: &WowLuaEnv, account_hit: u64) {
    env.send_click(account_hit)
        .expect("clicking the account edit box center should dispatch");
    let account_has_focus: bool = env
        .eval("return AccountLogin.UI.AccountEditBox:HasFocus()")
        .expect("AccountEditBox focus should be queryable");
    assert!(
        account_has_focus,
        "account edit box should gain focus when clicked; hit chain={:?}",
        frame_chain(env, account_hit)
    );
}

#[cfg(not(feature = "client-wrath"))]
fn click_password_editbox_and_assert_focus(env: &WowLuaEnv, password_hit: u64) {
    env.send_click(password_hit)
        .expect("clicking the password edit box center should dispatch");
    let password_has_focus: bool = env
        .eval("return AccountLogin.UI.PasswordEditBox:HasFocus()")
        .expect("PasswordEditBox focus should be queryable");
    assert!(
        password_has_focus,
        "password edit box should gain focus when clicked; hit chain={:?}",
        frame_chain(env, password_hit)
    );
}

// INFERRED (R88am, Mists Classic 5.5.4.70631; Era and Anniversary have the same
// AccountLogin.lua): the original consumer hides cached-login rows after a zero-return query.
#[cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn classic_cached_login_consumer_hides_rows_and_query_is_glue_only() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::Login);
        let row_visible: bool = env
            .eval(
                r#"
                local container = AccountLogin.UI.CachedLoginFrameContainer
                local row = CreateFrame("Frame", nil, container, "CachedLoginFrameTemplate")
                container.Frames = { row }
                row:Show()
                CachedLoginFrameContainer_Update(container)
                for _, cachedRow in ipairs(container.Frames) do
                    if cachedRow:IsShown() then return true end
                end
                return false
                "#,
            )
            .expect("Classic cached-login consumer should hide rows without credentials");
        assert!(!row_visible, "Classic Login must hide cached-account rows");
        env.set_screen_mode(ScreenKind::Game);
        let absent: bool = env
            .eval("return C_Login.GetCachedCredentials == nil")
            .unwrap();
        assert!(absent, "GetCachedCredentials must be Glue-only");
    }
}

// INFERRED: a supported start of a Classic client shows the login screen and no
// Lua error; no user action is necessary to reach the failing calls.
#[cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn classic_login_boot_has_no_lua_errors() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::Login);
        let errors = env.state().borrow().lua_errors.clone();
        assert!(errors.is_empty(), "Classic login Lua errors: {errors:#?}");
        assert!(env.eval::<bool>("return AccountLogin:IsShown()")
            .expect("login screen should be visible"));
    }
}

#[cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn classic_glue_character_members_follow_the_screen() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::Login);
        env.state().borrow_mut().character_services.queued_upgrade_guid_type_nonzero = true;
        env.exec(r#"
            C_CharacterCreation.SetSelectedPreviewGearType(1)
            C_CharacterCreation.UpdateCustomizationScene()
            SetInCharacterCreate(true)
            assert(C_CharacterServices.HasQueuedUpgrade() == true)
            assert(GetNumVisibleCharacters() == GetNumCharacters())
        "#).expect("Classic Glue character members should be callable");
        assert!(env.state().borrow().in_character_create);
        env.set_screen_mode(ScreenKind::Game);
        let absent: bool = env.eval(r#"
            return SetInCharacterCreate == nil
                and C_CharacterCreation.SetSelectedPreviewGearType == nil
                and C_CharacterCreation.UpdateCustomizationScene == nil
                and C_CharacterServices.HasQueuedUpgrade == nil
        "#).unwrap();
        assert!(absent, "character members must be Glue-only");
    }
}

#[cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
fn assert_classic_glue_api_scopes(env: &WowLuaEnv) {
    let cursor_globals: bool = env
        .eval("return type(HideCursor) == 'function' and type(ShowCursor) == 'function'")
        .unwrap();
    assert!(
        cursor_globals,
        "cursor visibility globals must be available in Glue"
    );
    let cinematic_started_available: bool = env
        .eval("return type(CinematicStarted) == 'function'")
        .unwrap();
    assert!(
        cinematic_started_available,
        "CinematicStarted should be available in Glue"
    );
    let returns_none: bool = env
        .eval("return select('#', HideCursor()) == 0 and select('#', ShowCursor()) == 0")
        .unwrap();
    assert!(
        returns_none,
        "cursor visibility globals must return no values"
    );
}

#[cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
fn assert_classic_game_api_scopes(env: &WowLuaEnv) {
    let cursor_globals_absent: bool = env
        .eval("return HideCursor == nil and ShowCursor == nil")
        .unwrap();
    assert!(
        cursor_globals_absent,
        "cursor visibility globals must be Glue-only"
    );
    let cinematic_started_available: bool = env
        .eval("return type(CinematicStarted) == 'function'")
        .unwrap();
    assert!(
        cinematic_started_available,
        "CinematicStarted must be available in Game"
    );
}

#[cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn classic_cursor_and_cinematic_globals_follow_the_screen() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::Login);
        assert_classic_glue_api_scopes(&env);
        env.set_screen_mode(ScreenKind::Game);
        assert_classic_game_api_scopes(&env);
    }
}

// VERIFIED (R88ao, Mists Classic 5.5.4.70631): StartMovie returns a Boolean and numeric code;
// no accepted movie record returns code 2, "Missing Rec".
// INFERRED (simulator mapping): no simulator Movie records take that native path.
// INFERRED: Era and Anniversary load the same Glue MovieFrame.lua as Mists.
#[cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn classic_movie_missing_record_returns_false_and_code() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::Login);
        let result: (bool, i32) = env
            .eval("return MovieFrame:StartMovie(999)")
            .expect("an absent Movie record should return the Missing Rec pair");
        assert_eq!(result, (false, 2));
    }
}

#[cfg(feature = "client-mists")]
#[test]
fn mists_movie_start_returns_boolean_and_code() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::Login);
        {
            let mut state = env.state().borrow_mut();
            for code in 0..=4 {
                state.movie_playback.start_results.insert(115 + code, code);
            }
        }
        env.exec(r#"
            for code = 0, 4 do
                local success, resultCode = MovieFrame:StartMovie(115 + code)
                assert(type(success) == "boolean")
                assert(type(resultCode) == "number")
                assert(success == (code == 0))
                assert(resultCode == code)
            end
        "#).expect("configured StartMovie outcomes should match the native return pair");
    }
}

// VERIFIED (R88aq-b, Mists 5.5.4.70631): cinematic type values are stable.
#[cfg(feature = "client-mists")]
#[test]
fn mists_cinematic_type_enum_matches_native_values() {
    test_timeout! {
        let env = new_mists_api_env();
        let values: (i32, i32, i32, i32) = env.eval(
            "return Enum.CinematicType.GlueMovie, Enum.CinematicType.GameMovie, Enum.CinematicType.GameClientScene, Enum.CinematicType.GameCinematicSequence",
        ).expect("CinematicType values should be readable");
        assert_eq!(values, (0, 1, 2, 3));
    }
}

// VERIFIED (R88aq, Mists 5.5.4.70631): numeric strings truncate toward zero; Started returns no values.
#[cfg(feature = "client-mists")]
#[test]
fn mists_cinematic_started_parses_arguments_and_returns_nothing() {
    test_timeout! {
        let env = new_mists_api_env();
        let returns: i32 = env.eval(
            "return select('#', CinematicStarted('2.9', '-9.7', false, 'ignored'))",
        ).expect("CinematicStarted should accept numeric strings");
        assert_eq!(returns, 0);
        {
            let state = env.state().borrow();
            let record = &state.movie_playback.cinematic_records[&2];
            assert_eq!((record.movie_type, record.movie_id), (2, -9));
            assert!(!record.can_cancel);
            assert!(record.active);
            assert_eq!(state.movie_playback.manager_movie_id, Some(-9));
        }
        let hex_return: i32 = env
            .eval("return select('#', CinematicStarted('0x3', '0xA'))")
            .expect("Lua hexadecimal strings should convert to cinematic integers");
        assert_eq!(hex_return, 0);
        let state = env.state().borrow();
        assert_eq!(state.movie_playback.cinematic_records[&3].movie_id, 10);
        assert_eq!(state.movie_playback.manager_movie_id, Some(10));
    }
}

#[cfg(feature = "client-mists")]
#[test]
fn mists_cinematic_started_defaults_cancel_and_skips_zero_id() {
    test_timeout! {
        let env = new_mists_api_env();
        env.exec("CinematicStarted(0, 10); CinematicStarted(1, 20, nil); CinematicStarted(2, 30, false); CinematicStarted(3, 40, 0, 'extra'); CinematicStarted(3, 0, false)")
            .expect("valid cinematic starts should update their records");
        let state = env.state().borrow();
        assert!(state.movie_playback.cinematic_records[&0].can_cancel);
        assert!(state.movie_playback.cinematic_records[&1].can_cancel);
        assert!(!state.movie_playback.cinematic_records[&2].can_cancel);
        assert!(state.movie_playback.cinematic_records[&3].can_cancel);
        assert!(state.movie_playback.cinematic_records[&3].active);
        assert_eq!(state.movie_playback.cinematic_records[&3].movie_id, 40);
        assert!(state.movie_playback.last_cinematic_finish.is_none());
        assert_eq!(state.movie_playback.manager_movie_id, Some(40));
    }
}

#[cfg(feature = "client-mists")]
#[test]
fn mists_cinematic_started_restarts_active_type_without_manager_id() {
    test_timeout! {
        let env = new_mists_api_env();
        env.exec("CinematicStarted(2, 10, false); CinematicStarted(2, 11, true)")
            .expect("restarting an active type should finish before starting again");
        let state = env.state().borrow();
        let record = &state.movie_playback.cinematic_records[&2];
        assert_eq!(record.movie_id, 11);
        assert!(record.can_cancel && record.active);
        assert_eq!(state.movie_playback.manager_movie_id, None);
        let finished = state.movie_playback.last_cinematic_finish.as_ref().unwrap();
        assert_eq!(finished.movie_type, 2);
        assert!(!finished.user_canceled && !finished.did_error);
    }
}

#[cfg(feature = "client-mists")]
#[test]
fn mists_cinematic_started_rejects_invalid_arguments_and_ranges() {
    test_timeout! {
        let env = new_mists_api_env();
        env.exec(r#"
            local usage = "Usage: CinematicStarted(movieType, movieID [, canCancel])"
            local invalid = {
                function() CinematicStarted() end,
                function() CinematicStarted(1) end,
                function() CinematicStarted(nil, 1) end,
                function() CinematicStarted(1, nil) end,
                function() CinematicStarted(1, "bad") end,
                function() CinematicStarted(-1, 1) end,
                function() CinematicStarted(4, 1) end,
            }
            for _, call in ipairs(invalid) do
                local ok, err = pcall(call)
                assert(not ok and string.find(tostring(err), usage, 1, true))
            end
            -- INFERRED (answer 350): a type that is no number is 0.
            assert(pcall(CinematicStarted, "bad", 1) and pcall(CinematicStarted, {}, 1))
            local okId, errId = pcall(CinematicStarted, 1, 2147483648)
            assert(not okId and string.find(tostring(errId), "outside of expected range -2147483648 to 2147483647", 1, true))
            local okLowId, errLowId = pcall(CinematicStarted, 1, -2147483649)
            assert(not okLowId and string.find(tostring(errLowId), "outside of expected range -2147483648 to 2147483647", 1, true))
            local okType, errType = pcall(CinematicStarted, 1e100, 1)
            assert(not okType and string.find(tostring(errType), "integer overflow attempting to store", 1, true))
        "#).expect("CinematicStarted should reject invalid inputs with native errors");
    }
}

#[cfg(feature = "client-mists")]
#[test]
fn mists_cinematic_finished_inactive_type_still_clears_manager_id() {
    test_timeout! {
        let env = new_mists_api_env();
        env.exec("CinematicStarted(2, 9, true); CinematicFinished(3)")
            .expect("inactive type completion should still clear manager movie ID");
        let state = env.state().borrow();
        assert_eq!(state.movie_playback.manager_movie_id, None);
        assert!(state.movie_playback.cinematic_records[&2].active);
        assert!(state.movie_playback.last_cinematic_finish.is_none());
    }
}

// VERIFIED (R88ao, Mists Classic 5.5.4.70631): an error return does not dispatch
// OnMovieFinished; StopMovie can dispatch for the installed handle.
#[cfg(feature = "client-mists")]
#[test]
fn mists_movie_failed_start_defers_finish_until_stop() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::Login);
        env.state().borrow_mut().movie_playback.start_results.insert(115, 3);
        env.exec(r#"
            local finishCount = 0
            MovieFrame:SetScript("OnMovieFinished", function() finishCount = finishCount + 1 end)
            local success, resultCode = MovieFrame:StartMovie(115)
            assert(not success and resultCode == 3)
            assert(finishCount == 0)
            MovieFrame:StopMovie()
            assert(finishCount == 1)
        "#).expect("StopMovie should dispatch only for the installed handle");
    }
}

// INFERRED (R88ao, Mists Classic 5.5.4.70631 applied to cached 5.5.4.70268):
// an explicit success result keeps MovieFrame open until its finish callback.
#[cfg(feature = "client-mists")]
#[test]
fn mists_movie_success_consumes_stop_and_restores_login() {
    test_timeout! {
        let env = load_blizzard_screen_with_setup(ScreenKind::Login, |env| {
            env.state().borrow_mut().movie_playback.start_results.insert(115, 0);
        });
        let shown: (bool, bool) = env.eval(
            "return MovieFrame:IsShown(), AccountLogin:IsShown()",
        ).expect("the successful movie should keep the secondary screen open");
        assert_eq!(shown, (true, false));

        env.exec("MovieFrame:StopMovie()")
            .expect("StopMovie should dispatch the original finish callback");
        let shown: (bool, bool) = env.eval(
            "return MovieFrame:IsShown(), AccountLogin:IsShown()",
        ).expect("the finished movie should close its secondary screen");
        assert_eq!(shown, (false, true));
        let state = env.state().borrow();
        let finished = state.movie_playback.last_cinematic_finish.as_ref()
            .expect("natural finish should record the active movie");
        assert!(!finished.user_canceled && !finished.did_error);
    }
}

#[cfg(feature = "client-mists")]
#[test]
fn mists_cinematic_finished_clears_matching_active_type() {
    test_timeout! {
        let env = load_blizzard_screen_with_setup(ScreenKind::Login, |env| {
            env.state().borrow_mut().movie_playback.start_results.insert(115, 0);
        });
        env.exec("CinematicStarted(3, 42, true)")
            .expect("CinematicStarted should create an active record");
        {
            let mut state = env.state().borrow_mut();
            state.movie_playback.cinematic_records.get_mut(&3).unwrap().started_at =
                std::time::Instant::now() - std::time::Duration::from_millis(10);
        }
        let returns: i32 = env
            .eval("return select('#', CinematicFinished(3, true, true))")
            .expect("CinematicFinished should record an active completion");
        assert_eq!(returns, 0);
        let movie_shown: bool = env
            .eval("return MovieFrame:IsShown()")
            .expect("MovieFrame visibility should remain queryable");
        assert!(movie_shown, "CinematicFinished must not close MovieFrame");
        let state = env.state().borrow();
        assert_eq!(state.movie_playback.manager_movie_id, None);
        assert!(!state.movie_playback.cinematic_records[&3].active);
        let finished = state.movie_playback.last_cinematic_finish.as_ref()
            .expect("active completion should be recorded");
        assert_eq!(finished.movie_type, 3);
        assert!(finished.elapsed >= std::time::Duration::from_millis(10));
        assert_eq!((finished.user_canceled, finished.did_error), (true, true));
    }
}

// VERIFIED (R88ao, Mists Classic 5.5.4.70631): StopMovie without a handle returns no values.
#[cfg(feature = "client-mists")]
#[test]
fn mists_movie_stop_without_handle_returns_no_values() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::Login);
        env.exec("assert(select('#', MovieFrame:StopMovie()) == 0)")
            .expect("StopMovie without a handle should return no values");
    }
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn enter_credentials_and_submit(env: &WowLuaEnv, click_button: bool) {
    for (path, text) in [
        ("AccountLogin.UI.AccountEditBox", "sim@example.invalid"),
        ("AccountLogin.UI.PasswordEditBox", "arbitrary-password"),
    ] {
        let hit = hit_test_like_gui(env, frame_center(env, path))
            .expect("edit box center should be hittable");
        env.send_click(hit).expect("edit box click should dispatch");
        for character in text.chars() {
            let text = character.to_string();
            env.send_key_press(&text.to_uppercase(), Some(&text))
                .expect("typing should reach the focused edit box");
        }
        assert_eq!(
            env.eval::<String>(&format!("return {path}:GetText()"))
                .expect("typed text should be readable"),
            text
        );
    }
    if click_button {
        let hit = hit_test_like_gui(env, frame_center(env, "AccountLogin.UI.LoginButton"))
            .expect("login button center should be hittable");
        env.send_click(hit)
            .expect("login button click should dispatch");
    } else {
        env.send_key_press("ENTER", None)
            .expect("Enter should submit the password edit box");
    }
    wow_ui_sim::startup::run_extra_update_ticks(env, 3);
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn submit_login_through_ui(click_button: bool) {
    let env = load_blizzard_screen(ScreenKind::Login);
    #[cfg(feature = "client-wowforever")]
    env.exec("SetCVar('hasSelectedExperiencePreset', '1')")
        .unwrap();
    // Explicit host fixture: login never borrows the unrelated social roster.
    let fixture = env
        .state()
        .borrow()
        .bnet_friends
        .iter()
        .flat_map(|friend| &friend.game_accounts)
        .find(|account| account.client_program == "WoW")
        .unwrap()
        .clone();
    env.state().borrow_mut().glue_login.characters = vec![fixture.into()];
    env.state().borrow_mut().glue_login.connection_info =
        wow_ui_sim::c_api::c_login::ConnectionInfo {
            ready: true,
            character_limit: 2,
        };
    enter_credentials_and_submit(&env, click_button);
    let current: String = env
        .eval("return tostring(GlueParent.currentScreen)")
        .unwrap();
    let best: String = env
        .eval("return tostring(GlueParent_GetBestScreen())")
        .unwrap();
    assert!(
        env.eval::<bool>("return C_GameRules.GetGameModeGlueScreenName() == nil")
            .unwrap()
    );
    assert_eq!(
        best, "charselect",
        "original GlueParent must apply the fallback"
    );
    let (character_select, login): (bool, bool) = env
        .eval("return CharacterSelect ~= nil and CharacterSelect:IsShown(), AccountLogin:IsShown()")
        .expect("screen visibility should be readable");
    assert!(
        character_select && !login,
        "submit should show character select and hide login; character_select={character_select}, login={login}, current={current}, best={best}, errors={:#?}",
        env.state().borrow().lua_errors
    );
    let errors = env.state().borrow().lua_errors.clone();
    assert!(
        errors.is_empty(),
        "login submission should not introduce Lua errors: {errors:#?}"
    );
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn login_submit_enter_reaches_character_select() {
    test_timeout! { submit_login_through_ui(false); }
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn login_submit_button_reaches_character_select() {
    test_timeout! { submit_login_through_ui(true); }
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn login_api_validates_and_clears_password_synchronously() {
    let env = common::lock_env(|| WowLuaEnv::new().unwrap());
    env.set_screen_mode(ScreenKind::Login);
    env.exec(
        r#"
        local usage = 'Usage: C_Login.Login("accountName", AccountLoginPasswordEdit)'
        local box = CreateFrame("EditBox")
        for _, args in ipairs({{false, box}, {{}, box}, {"name", false}, {"name", {}},
            {"name", nil}}) do
            local ok, err = pcall(C_Login.Login, unpack(args))
            assert(not ok and err == usage, tostring(err))
        end
        local ok, err = pcall(C_Login.Login, "name", CreateFrame("Frame"))
        assert(not ok and err:find("Wrong object type for function", 1, true))
        box:SetText("arbitrary-password")
        assert(select('#', C_Login.Login(42, box)) == 0)
        assert(box:GetText() == "")
        assert(select('#', C_Login.Login("", box)) == 0)
    "#,
    )
    .expect("R40 argument contract and synchronous password clearing");
    assert!(env.state().borrow().glue_login.characters.is_empty());
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn login_rejects_addon_tainted_access_to_forbidden_editbox() {
    let env = common::lock_env(|| WowLuaEnv::new().unwrap());
    env.set_screen_mode(ScreenKind::Login);
    common::set_xml_forbidden_scope(&env, true);
    env.exec(
        "LoginForbiddenPassword = CreateFrame('EditBox'); LoginForbiddenPassword:SetText('not-retained')",
    ).unwrap();
    common::set_xml_forbidden_scope(&env, false);
    env.exec(r#"
        local box = LoginForbiddenPassword
        local function addonLogin()
            return C_Login.Login("name", box)
        end
        debug.setobjecttaint(addonLogin, "LoginResolverProbe")
        local ok, message = pcall(addonLogin)
        assert(not ok and message == "Attempt to access forbidden object from code tainted by an AddOn", tostring(message))
    "#).unwrap();
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn login_policy_publishes_states_and_empty_list_payload() {
    let env = common::lock_env(|| WowLuaEnv::new().unwrap());
    env.set_screen_mode(ScreenKind::Login);
    env.exec(r#"
        loginObservations = {}
        listObservations = {}
        local listener = CreateFrame("Frame")
        listener:RegisterEvent("LOGIN_STATE_CHANGED")
        listener:RegisterEvent("CHARACTER_LIST_UPDATE")
        listener:SetScript("OnEvent", function(_, event, ...)
            if event == "LOGIN_STATE_CHANGED" then
                assert(select('#', ...) == 0)
                local a, connected, connection, realms, waiting = C_Login.GetState()
                if type(a) == "table" then
                    local count = 0
                    for _ in pairs(a) do count = count + 1 end
                    assert(count == 9)
                    assert(not a.superDistrictChoicePending and not a.waitingForRuleSets)
                    assert(not a.hasSelectedExperiencePreset and not a.keepingCharacterListOnRealmJoin)
                    a, connected, connection, realms, waiting = a.auroraState,
                        a.connectedToWoW, a.wowConnectionState, a.hasRealmList, a.waitingForRealmList
                else
                    assert(select('#', C_Login.GetState()) == 5)
                end
                assert(connection == LE_WOW_CONNECTION_STATE_NONE)
                assert(not realms and not waiting)
                loginObservations[a] = connected and "wow" or "bnet"
            else
                assert(select('#', ...) == 1)
                table.insert(listObservations, (...))
            end
        end)
        local box = CreateFrame("EditBox")
        box:SetText("anything")
        C_Login.Login("any-account", box)
        assert(loginObservations[LE_AURORA_STATE_CONNECTING] == "bnet")
    "#).unwrap();
    // Drive to completion without asserting a native frame count or callback ordering.
    for _ in 0..10 {
        env.fire_on_update(0.016).unwrap();
    }
    env.exec(
        r#"
        assert(loginObservations[LE_AURORA_STATE_CONNECTED] == "bnet")
        assert(loginObservations[LE_AURORA_STATE_NONE] == "wow")
        assert(#listObservations == 1 and listObservations[1] == 0)
        assert(GetNumCharacters() == 0)
    "#,
    )
    .unwrap();
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn login_policy_replaces_pending_attempt_and_cancels_on_screen_boot() {
    let env = common::lock_env(|| WowLuaEnv::new().unwrap());
    env.set_screen_mode(ScreenKind::Login);
    let fixture = env
        .state()
        .borrow()
        .bnet_friends
        .iter()
        .flat_map(|friend| &friend.game_accounts)
        .find(|account| account.client_program == "WoW")
        .unwrap()
        .clone();
    {
        let mut sim = env.state().borrow_mut();
        sim.glue_login.characters = vec![fixture.into()];
        sim.glue_login.realm_list_available = true;
    }
    env.exec(
        r#"
        policyListUpdates = 0
        local listener = CreateFrame("Frame")
        listener:RegisterEvent("CHARACTER_LIST_UPDATE")
        listener:SetScript("OnEvent", function(_, _, count)
            policyListUpdates = policyListUpdates + 1
            assert(count == 1)
        end)
        policyPasswordBox = CreateFrame("EditBox")
        C_Login.Login("first", policyPasswordBox)
        local state, _, _, realmList = C_Login.GetState()
        if type(state) == "table" then realmList = state.hasRealmList end
        assert(realmList == true)
    "#,
    )
    .unwrap();
    env.fire_on_update(0.016).unwrap();
    // Explicit host boot cancels the offline policy, not a claimed native logout.
    env.set_screen_mode(ScreenKind::Login);
    for _ in 0..10 {
        env.fire_on_update(0.016).unwrap();
    }
    assert_eq!(env.eval::<i32>("return policyListUpdates").unwrap(), 0);
    assert_eq!(env.state().borrow().glue_login.characters.len(), 1);
    assert!(env.state().borrow().glue_login.realm_list_available);
    env.exec(r#"C_Login.Login("replacement-one", policyPasswordBox)"#)
        .unwrap();
    env.fire_on_update(0.016).unwrap();
    env.exec(
        r#"
        C_Login.Login("replacement-two", policyPasswordBox)
        local state = C_Login.GetState()
        if type(state) == "table" then state = state.auroraState end
        assert(state == LE_AURORA_STATE_CONNECTING)
    "#,
    )
    .unwrap();
    for _ in 0..10 {
        env.fire_on_update(0.016).unwrap();
    }
    assert_eq!(env.eval::<i32>("return policyListUpdates").unwrap(), 1);
    assert_eq!(env.eval::<i32>("return GetNumCharacters()").unwrap(), 1);
    let errors = env.state().borrow().lua_errors.clone();
    assert!(
        errors.is_empty(),
        "policy callbacks should succeed: {errors:#?}"
    );
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn login_queue_uses_host_snapshots_separate_from_wow_connection_state() {
    use wow_ui_sim::c_api::c_login::{LogonQueue, update_logon_queue};
    let env = common::lock_env(|| WowLuaEnv::new().unwrap());
    env.set_screen_mode(ScreenKind::Login);
    assert_eq!(
        env.eval::<(bool, f64, f64)>("return C_Login.GetLogonQueueInfo()")
            .unwrap(),
        (false, 0.0, 0.0)
    );
    env.exec(
        r#"
        queueUpdateEvents = 0
        local listener = CreateFrame("Frame")
        listener:RegisterEvent("LOGIN_STATE_CHANGED")
        listener:SetScript("OnEvent", function(_, _, ...)
            queueUpdateEvents = queueUpdateEvents + 1
            assert(select('#', ...) == 0)
        end)
    "#,
    )
    .unwrap();
    let queue = LogonQueue {
        server_position: 5,
        estimated_seconds: 90,
    };
    update_logon_queue(&env, Some(queue)).unwrap();
    update_logon_queue(&env, Some(queue)).unwrap();
    assert_eq!(env.eval::<i32>("return queueUpdateEvents").unwrap(), 2);
    env.fire_on_update(30.0).unwrap();
    assert_eq!(
        env.eval::<(bool, f64, f64)>("return C_Login.GetLogonQueueInfo()")
            .unwrap(),
        (true, 4.0, 90.0)
    );
    env.exec(
        r#"
        assert(select('#', C_Login.GetLogonQueueInfo()) == 3)
        local state, _, connection = C_Login.GetState()
        if type(state) == "table" then connection = state.wowConnectionState end
        assert(connection == LE_WOW_CONNECTION_STATE_NONE)
    "#,
    )
    .unwrap();
    for position in [1, 0, -1, i32::MIN] {
        update_logon_queue(
            &env,
            Some(LogonQueue {
                server_position: position,
                estimated_seconds: 90,
            }),
        )
        .unwrap();
        assert_eq!(
            env.eval::<(bool, i32, i32)>("return C_Login.GetLogonQueueInfo()")
                .unwrap(),
            (false, 0, 0)
        );
        assert_eq!(env.eval::<i32>("return queueUpdateEvents").unwrap(), 2);
    }
    update_logon_queue(&env, None).unwrap();
    env.exec(r#"C_Login.Login("offline", CreateFrame("EditBox"))"#)
        .unwrap();
    assert_eq!(
        env.eval::<(bool, f64, f64)>("return C_Login.GetLogonQueueInfo()")
            .unwrap(),
        (false, 0.0, 0.0)
    );
    let errors = env.state().borrow().lua_errors.clone();
    assert!(
        errors.is_empty(),
        "queue callbacks should succeed: {errors:#?}"
    );
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn login_connection_info_controls_character_creation_capacity() {
    use wow_ui_sim::c_api::c_login::ConnectionInfo;
    let env = common::lock_env(|| WowLuaEnv::new().unwrap());
    env.set_screen_mode(ScreenKind::Login);
    assert!(!env.eval::<bool>("return CanCreateCharacter()").unwrap());
    let fixture = env
        .state()
        .borrow()
        .bnet_friends
        .iter()
        .flat_map(|friend| &friend.game_accounts)
        .find(|account| account.client_program == "WoW")
        .unwrap()
        .clone();
    for (ready, limit, populated, expected) in [
        (false, 2, true, false),
        (true, 0, false, false),
        (true, -1, false, false),
        (true, 1, false, true),
        (true, 1, true, false),
        (true, 2, true, true),
    ] {
        let mut row = fixture.clone();
        if !populated {
            row.wow_account_guid.clear();
        }
        {
            let mut sim = env.state().borrow_mut();
            sim.glue_login.characters = vec![row.into()];
            sim.glue_login.connection_info = ConnectionInfo {
                ready,
                character_limit: limit,
            };
        }
        env.exec(r#"C_Login.Login("offline", CreateFrame("EditBox"))"#)
            .unwrap();
        assert!(
            !env.eval::<bool>("return CanCreateCharacter()").unwrap(),
            "connection info has not arrived"
        );
        for _ in 0..10 {
            env.fire_on_update(0.016).unwrap();
        }
        assert_eq!(
            env.eval::<bool>("return CanCreateCharacter()").unwrap(),
            expected
        );
        assert_eq!(
            env.eval::<i32>("return select('#', CanCreateCharacter())")
                .unwrap(),
            1
        );
    }
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn login_submit_empty_host_roster_reaches_character_create() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::Login);
        #[cfg(feature = "client-wowforever")]
        env.exec("SetCVar('hasSelectedExperiencePreset', '1')").unwrap();
        assert!(env.state().borrow().glue_login.characters.is_empty());
        wow_ui_sim::startup::run_extra_update_ticks(&env, 3);
        assert!(env.eval::<bool>(r#"
            return GlueParent.currentScreen == "login" and AccountLogin:IsShown()
                and (not CharacterCreateFrame or not CharacterCreateFrame:IsShown())
                and GetNumCharacters() == 0
        "#).unwrap(), "empty-roster boot must remain on login before credentials");
        env.state().borrow_mut().glue_login.connection_info =
            wow_ui_sim::c_api::c_login::ConnectionInfo { ready: true, character_limit: 1 };
        // Coordinator #124: observe the transition before the original synchronous
        // CharacterCreate OnShow. Do not replace or suppress any vendor callback.
        thread_local! {
            static OBSERVED_STATE: std::cell::RefCell<
                std::rc::Weak<std::cell::RefCell<wow_ui_sim::lua_api::state::SimState>>
            > = const { std::cell::RefCell::new(std::rc::Weak::new()) };
        }
        OBSERVED_STATE.with(|slot| *slot.borrow_mut() = std::rc::Rc::downgrade(env.state()));
        env.register_rilua_function("__login_test_error_count", |state| {
            let count = OBSERVED_STATE.with(|slot| {
                slot.borrow().upgrade().expect("live observed environment").borrow().lua_errors.len()
            });
            state.push(rilua::Val::Num(count as f64));
            Ok(1)
        }).unwrap();
        env.exec(r#"
            local owner = {}
            EventRegistry:RegisterCallback("GlueParent.ScreenChanged", function(_, screen)
                if screen ~= "charcreate" then return end
                local aurora, connected, connection = C_Login.GetState()
                if type(aurora) == "table" then
                    aurora, connected, connection = aurora.auroraState,
                        aurora.connectedToWoW, aurora.wowConnectionState
                end
                emptyRosterTransition = {
                    screen = screen, currentScreen = GlueParent.currentScreen,
                    aurora = aurora, connected = connected, connection = connection,
                    count = GetNumCharacters(), errors = __login_test_error_count(),
                }
            end, owner)
        "#).unwrap();
        enter_credentials_and_submit(&env, false);
        assert!(env.eval::<bool>(r#"
            local s = emptyRosterTransition
            return s and s.screen == "charcreate" and s.currentScreen == "charcreate"
                and s.aurora == LE_AURORA_STATE_NONE and s.connected
                and s.connection == LE_WOW_CONNECTION_STATE_NONE
                and s.count == 0 and s.errors == 0
        "#).unwrap(), "empty roster must reach an error-free authenticated charcreate transition");
        // Later setup belongs to main's R67. Retain diagnostics, but make no
        // assertion that character-creation setup has succeeded.
        let errors = env.state().borrow().lua_errors.clone();
        if !errors.is_empty() {
            eprintln!("post-transition CharacterCreate setup diagnostics (R67): {errors:#?}");
        }
    }
}

#[test]
#[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
fn glue_feature_status_uses_host_record_and_ordered_empty_events() {
    use wow_ui_sim::lua_api::globals::real::glue_feature_status::{
        GlueFeatureStatus, deliver_status,
    };
    let env = common::lock_env(|| WowLuaEnv::new().unwrap());
    env.set_screen_mode(ScreenKind::Login);
    env.exec(
        r#"
        assert(IsNameReservationOnly() == false)
        assert(select('#', IsNameReservationOnly()) == 1)
        featureEvents = {}
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('TIMERUNNING_SEASON_UPDATE')
        listener:RegisterEvent('AVAILABLE_GAME_MODES_UPDATED')
        listener:SetScript('OnEvent', function(_, event, ...)
            table.insert(featureEvents, {event, select('#', ...)})
        end)
    "#,
    )
    .unwrap();
    for value in [true, true, false] {
        deliver_status(
            &env,
            GlueFeatureStatus {
                name_reservation_only: value,
            },
        )
        .unwrap();
        assert_eq!(
            env.eval::<bool>("return IsNameReservationOnly()").unwrap(),
            value
        );
    }
    env.exec(
        r#"
        assert(#featureEvents == 6)
        for i = 1, 6, 2 do
            assert(featureEvents[i][1] == 'TIMERUNNING_SEASON_UPDATE')
            assert(featureEvents[i + 1][1] == 'AVAILABLE_GAME_MODES_UPDATED')
            assert(featureEvents[i][2] == 0 and featureEvents[i + 1][2] == 0)
        end
    "#,
    )
    .unwrap();
    deliver_status(
        &env,
        GlueFeatureStatus {
            name_reservation_only: true,
        },
    )
    .unwrap();
    env.set_screen_mode(ScreenKind::CharacterSelect);
    assert!(
        env.eval::<bool>("return IsNameReservationOnly()").unwrap(),
        "screen/connection reset must not replace feature-system status"
    );
    env.set_screen_mode(ScreenKind::Game);
    env.set_screen_mode(ScreenKind::Login);
    assert!(env.eval::<bool>("return IsNameReservationOnly()").unwrap());
    assert!(env.state().borrow().lua_errors.is_empty());
}

#[test]
#[cfg(feature = "client-ptr")]
fn glue_ptr_connection_fields_project_independent_host_inputs() {
    use wow_ui_sim::c_api::c_login::ptr_state::PtrConnectionState;
    let env = common::lock_env(|| WowLuaEnv::new().unwrap());
    env.set_screen_mode(ScreenKind::Login);
    for bits in 0..8 {
        let input = PtrConnectionState {
            connection_object_needs_connect: bits & 1 != 0,
            pending_connect: bits & 2 != 0,
            wow_queue: bits & 4 != 0,
            ..Default::default()
        };
        let expected = if bits & 3 != 0 {
            2
        } else if bits & 4 != 0 {
            3
        } else {
            1
        };
        env.state().borrow_mut().glue_login.ptr_connection = input;
        assert_eq!(
            env.eval::<i32>("return C_Login.GetState().wowConnectionState")
                .unwrap(),
            expected
        );
    }
    for bits in 0..8 {
        env.state().borrow_mut().glue_login.ptr_connection = PtrConnectionState {
            aurora_state: 5,
            connected_to_wow: bits & 1 != 0,
            realm_list_present: bits & 2 != 0,
            realm_list_available: bits & 4 != 0,
            ..Default::default()
        };
        assert_eq!(
            env.eval::<i32>("return C_Login.GetState().auroraState")
                .unwrap(),
            if bits & 1 != 0 { 1 } else { 5 }
        );
        assert_eq!(
            env.eval::<bool>("return C_Login.GetState().hasRealmList")
                .unwrap(),
            bits & 6 == 6
        );
    }
    for bits in 0..64 {
        let rule_gate = bits & 1 != 0;
        let rule_wait = bits & 2 != 0;
        let district_gate = bits & 4 != 0;
        let district_pending = bits & 8 != 0;
        let realm_wait = bits & 16 != 0;
        let keep_list = bits & 32 != 0;
        env.state().borrow_mut().glue_login.ptr_connection = PtrConnectionState {
            rule_sets_enabled: rule_gate,
            waiting_for_rule_sets: rule_wait,
            super_district_enabled: district_gate,
            super_district_choice_pending: district_pending,
            waiting_for_realm_list: realm_wait,
            keeping_character_list_on_realm_join: keep_list,
            ..Default::default()
        };
        let observed: (bool, bool, bool, bool) = env
            .eval(
                r#"
            local s = C_Login.GetState()
            return s.waitingForRuleSets, s.superDistrictChoicePending,
                s.waitingForRealmList, s.keepingCharacterListOnRealmJoin
        "#,
            )
            .unwrap();
        let district = district_gate && district_pending;
        assert_eq!(
            observed,
            (
                rule_gate && rule_wait,
                district,
                realm_wait && !district,
                keep_list
            )
        );
    }
    env.set_screen_mode(ScreenKind::Login);
    env.exec(
        r#"
        local s = C_Login.GetState()
        local count = 0
        for _ in pairs(s) do count = count + 1 end
        assert(count == 9 and select('#', C_Login.GetState()) == 1)
        assert(s.auroraState == 1 and not s.connectedToWoW and s.wowConnectionState == 1)
        assert(not s.hasRealmList and not s.waitingForRealmList and not s.waitingForRuleSets)
        assert(not s.superDistrictChoicePending and not s.keepingCharacterListOnRealmJoin)
        assert(s.hasSelectedExperiencePreset)
    "#,
    )
    .unwrap();
    assert!(env.state().borrow().lua_errors.is_empty());
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn glue_character_selection_uses_resolved_slots_and_native_events() {
    use wow_ui_sim::c_api::c_login::character_roster::CharacterSlot;
    let env = common::lock_env(|| WowLuaEnv::new().unwrap());
    env.set_screen_mode(ScreenKind::Login);
    env.exec(
        r#"
        selectionEvents = {}
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('UPDATE_SELECTED_CHARACTER')
        listener:SetScript('OnEvent', function(_, event, ...)
            table.insert(selectionEvents, {select('#', ...), ..., GetCharacterSelection()})
        end)
        selectionPassword = CreateFrame('EditBox')
        C_Login.Login('offline', selectionPassword)
        assert(GetCharacterSelection() == 0)
        assert(select('#', SelectCharacter(1)) == 0)
        assert(#selectionEvents == 0 and GetNumCharacters() == 0)
    "#,
    )
    .unwrap();
    let fixture = env
        .state()
        .borrow()
        .bnet_friends
        .iter()
        .flat_map(|friend| &friend.game_accounts)
        .find(|account| account.client_program == "WoW")
        .unwrap()
        .clone();
    let mut second = fixture.clone();
    second.wow_account_guid = "host-character-two".into();
    env.state().borrow_mut().glue_login.characters = vec![
        fixture.into(),
        second.into(),
        CharacterSlot::default(),
        CharacterSlot {
            character_id: "host-unresolved".into(),
            record: None,
        },
    ];
    env.exec(
        r#"
        assert(GetNumCharacters() == 4)
        assert(GetCharacterSelection() == 0)
        assert(select('#', SelectCharacter(2.9)) == 0)
        assert(GetCharacterSelection() == 2)
        SelectCharacter(0.5)
        assert(GetCharacterSelection() == 1 and #selectionEvents == 2)
        assert(GetCharacterSelection() == 1)
        SelectCharacter(-9)
        SelectCharacter(99)
        assert(#selectionEvents == 2)
        SelectCharacter(2)
        SelectCharacter(-9)
        assert(GetCharacterSelection() == 1 and #selectionEvents == 4)
        SelectCharacter(2)
        SelectCharacter(3) -- Empty ID: no search and no change.
        SelectCharacter(4) -- Unresolved nonzero ID: no search and no change.
        assert(GetCharacterSelection() == 2 and #selectionEvents == 5)
        SelectCharacter(99)
        assert(GetCharacterSelection() == 1 and #selectionEvents == 6)
        for i, expected in ipairs({2, 1, 2, 1, 2, 1}) do
            assert(selectionEvents[i][1] == 1)
            assert(selectionEvents[i][2] == expected and selectionEvents[i][3] == expected)
        end
        assert(#selectionEvents == 6 and GetCharacterSelection() == 1)
    "#,
    )
    .unwrap();
    assert!(env.state().borrow().lua_errors.is_empty());
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn glue_character_list_resets_selection_and_resolves_only_host_candidate() {
    use wow_ui_sim::c_api::c_login::character_roster::{CharacterSlot, resolve_saved_candidate};
    let env = common::lock_env(|| WowLuaEnv::new().unwrap());
    env.set_screen_mode(ScreenKind::Login);
    let fixture = env
        .state()
        .borrow()
        .bnet_friends
        .iter()
        .flat_map(|friend| &friend.game_accounts)
        .find(|account| account.client_program == "WoW")
        .unwrap()
        .clone();
    let valid = CharacterSlot::from(fixture.clone());
    let alternatives = vec![valid.clone(), CharacterSlot::default(), valid.clone()];
    assert_eq!(resolve_saved_candidate(&alternatives, Some(2)), Some(2));
    assert_eq!(resolve_saved_candidate(&alternatives, Some(1)), Some(2));
    assert_eq!(resolve_saved_candidate(&alternatives, Some(99)), Some(0));
    let mut mismatched = valid;
    mismatched.character_id = "different-record-id".into();
    assert!(mismatched.resolved_record().is_none());
    let slots = vec![
        CharacterSlot::default(),
        fixture.into(),
        CharacterSlot {
            character_id: "unresolved".into(),
            record: None,
        },
    ];
    assert_eq!(resolve_saved_candidate(&[], None), None);
    for candidate in [None, Some(-1), Some(0), Some(1), Some(2), Some(99)] {
        assert_eq!(resolve_saved_candidate(&slots, candidate), Some(1));
    }
    let unresolved = vec![CharacterSlot::default(), CharacterSlot::default()];
    assert_eq!(resolve_saved_candidate(&unresolved, Some(1)), Some(0));
    {
        let mut sim = env.state().borrow_mut();
        sim.glue_login.characters = slots;
        sim.glue_login.saved_character_index = Some(2);
        sim.glue_login.connection_info = wow_ui_sim::c_api::c_login::ConnectionInfo {
            ready: true,
            character_limit: 2,
        };
    }
    env.exec(
        r#"
        local password = CreateFrame('EditBox')
        listSelection = {}
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('CHARACTER_LIST_UPDATE')
        listener:SetScript('OnEvent', function(_, event, ...)
            table.insert(listSelection, {select('#', ...), ..., GetCharacterSelection()})
        end)
        C_Login.Login('offline', password)
        SelectCharacter(2)
        assert(GetCharacterSelection() == 2)
    "#,
    )
    .unwrap();
    wow_ui_sim::startup::run_extra_update_ticks(&env, 3);
    env.exec(
        r#"
        assert(#listSelection == 1)
        assert(listSelection[1][1] == 1 and listSelection[1][2] == 3)
        assert(listSelection[1][3] == 0 and GetCharacterSelection() == 0)
        assert(GetCharacterGUID(3) == 'unresolved')
        assert(not CanCreateCharacter()) -- Nonzero unresolved IDs also consume capacity.
    "#,
    )
    .unwrap();
    let sim = env.state().borrow();
    assert_eq!(sim.glue_login.saved_character_index, Some(2));
    assert_eq!(sim.glue_login.resolved_saved_character_index, Some(1));
    assert!(sim.lua_errors.is_empty());
}

#[test]
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn glue_login_host_roster_does_not_borrow_social_accounts_before_submission() {
    use wow_ui_sim::c_api::c_login::character_roster::CharacterSlot;
    let env = common::lock_env(|| WowLuaEnv::new().unwrap());
    let direct_count = env.eval::<i32>("return GetNumCharacters()").unwrap();
    assert!(
        direct_count > 0,
        "direct-screen fixture must be nonempty for this contrast"
    );
    let fixture = env
        .state()
        .borrow()
        .bnet_friends
        .iter()
        .flat_map(|friend| &friend.game_accounts)
        .find(|account| account.client_program == "WoW")
        .unwrap()
        .clone();
    let guid = fixture.wow_account_guid.clone();
    env.set_screen_mode(ScreenKind::Login);
    env.exec(r#"
        assert(GetNumCharacters() == 0 and GetCharacterSelection() == 0)
        preloginSelectionEvents = 0
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('UPDATE_SELECTED_CHARACTER')
        listener:SetScript('OnEvent', function() preloginSelectionEvents = preloginSelectionEvents + 1 end)
    "#).unwrap();
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    env.exec(
        "SelectCharacter(1); assert(GetCharacterSelection() == 0 and preloginSelectionEvents == 0)",
    )
    .unwrap();
    let host_count = direct_count + 2;
    let mut slots = vec![CharacterSlot::default(); host_count as usize];
    slots[host_count as usize - 1] = fixture.into();
    env.state().borrow_mut().glue_login.characters = slots;
    assert_eq!(
        env.eval::<i32>("return GetNumCharacters()").unwrap(),
        host_count
    );
    assert_eq!(
        env.eval::<String>(&format!("return GetCharacterGUID({host_count})"))
            .unwrap(),
        guid
    );
    for screen in [
        ScreenKind::CharacterSelect,
        ScreenKind::CharacterCreate,
        ScreenKind::Game,
    ] {
        env.set_screen_mode(screen);
        assert_eq!(
            env.eval::<i32>("return GetNumCharacters()").unwrap(),
            direct_count
        );
    }
    env.set_screen_mode(ScreenKind::Login);
    assert_eq!(
        env.eval::<i32>("return GetNumCharacters()").unwrap(),
        host_count
    );
    env.state().borrow_mut().glue_login.characters.clear();
    assert_eq!(env.eval::<i32>("return GetNumCharacters()").unwrap(), 0);
    assert!(env.state().borrow().lua_errors.is_empty());
}

#[test]
#[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
fn glue_experience_preset_reads_real_cvar_numeric_prefix() {
    let env = common::lock_env(|| WowLuaEnv::new().unwrap());
    env.set_screen_mode(ScreenKind::Login);
    let default =
        if wow_ui_sim::client_profile::ACTIVE == wow_ui_sim::client_profile::ClientProfile::Ptr {
            "1"
        } else {
            "0"
        };
    assert_eq!(
        env.eval::<String>("return GetCVarDefault('hasSelectedExperiencePreset')")
            .unwrap(),
        default
    );
    assert_eq!(
        env.eval::<bool>("return C_Login.GetState().hasSelectedExperiencePreset")
            .unwrap(),
        default == "1"
    );
    env.exec(
        r#"
        SetCVar('hasSelectedExperiencePreset', '0')
        presetLoginEvents = 0
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('CVAR_UPDATE')
        listener:RegisterEvent('LOGIN_STATE_CHANGED')
        listener:SetScript('OnEvent', function(_, event, ...)
            if event == 'LOGIN_STATE_CHANGED' then
                presetLoginEvents = presetLoginEvents + 1
            else
                local name, value = ...
                if name == 'hasSelectedExperiencePreset' then
                    assert(select('#', ...) == 2)
                    presetObservedValue = value
                    presetObservedState = C_Login.GetState().hasSelectedExperiencePreset
                end
            end
        end)
    "#,
    )
    .unwrap();
    for (value, expected) in [
        ("1", true),
        ("0", false),
        ("true", false),
        ("false", false),
        ("junk", false),
        ("1junk", true),
        ("0x10", true),
        ("0x0junk", false),
        ("-1", true),
        ("-0", false),
        (" 8", true),
        ("08", true),
        ("8junk", true),
        ("+0x10", false),
        ("-0x10", false),
        (" 0x10", false),
        ("+ 1", false),
    ] {
        env.exec(&format!(
            "SetCVar('hasSelectedExperiencePreset', {value:?})"
        ))
        .unwrap();
        assert_eq!(
            env.eval::<String>("return GetCVar('hasSelectedExperiencePreset')")
                .unwrap(),
            value
        );
        assert_eq!(
            env.eval::<bool>("return C_Login.GetState().hasSelectedExperiencePreset")
                .unwrap(),
            expected
        );
        assert_eq!(
            env.eval::<String>("return presetObservedValue").unwrap(),
            value
        );
        assert_eq!(
            env.eval::<bool>("return presetObservedState").unwrap(),
            expected
        );
    }
    assert_eq!(
        env.eval::<i32>("return presetLoginEvents").unwrap(),
        0,
        "generic CVar writes must not synthesize a login-state event"
    );
    assert!(env.state().borrow().lua_errors.is_empty());
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn glue_character_timerunning_season_uses_requested_record_without_active_fallback() {
    use wow_ui_sim::c_api::c_login::character_roster::CharacterSlot;
    let env = common::lock_env(|| WowLuaEnv::new().unwrap());
    env.set_screen_mode(ScreenKind::Login);
    let fixture = env
        .state()
        .borrow()
        .bnet_friends
        .iter()
        .flat_map(|friend| &friend.game_accounts)
        .find(|account| account.client_program == "WoW")
        .unwrap()
        .clone();
    let mut slots = Vec::new();
    for (guid, season) in [
        ("host-one", Some(7)),
        ("host-two", Some(12)),
        ("host-zero", Some(0)),
        ("host-default", None),
        // Opaque host identity tests numeric-to-string conversion, not native GUID grammar.
        ("123", Some(13)),
    ] {
        let mut account = fixture.clone();
        account.wow_account_guid = guid.into();
        let mut slot = CharacterSlot::from(account);
        slot.record.as_mut().unwrap().timerunning_season_id = season;
        slots.push(slot);
    }
    slots.push(CharacterSlot {
        character_id: "host-unresolved".into(),
        record: None,
    });
    {
        let mut sim = env.state().borrow_mut();
        sim.glue_login.characters = slots;
        sim.timerunning_season_id = Some(99);
        // Forever keeps the active season apart from the season of the player.
        sim.active_timerunning_season_id = 99;
    }
    env.exec(r#"
        SelectCharacter(1)
        assert(GetCharacterTimerunningSeasonID('host-one') == 7)
        assert(GetCharacterTimerunningSeasonID('host-two', 'ignored') == 12)
        assert(select('#', GetCharacterTimerunningSeasonID('host-two')) == 1)
        for _, guid in ipairs({'host-zero', 'host-default', 'host-unresolved', 'unknown'}) do
            assert(GetCharacterTimerunningSeasonID(guid) == nil)
            assert(select('#', GetCharacterTimerunningSeasonID(guid)) == 1)
        end
        assert(GetCharacterTimerunningSeasonID(1) == nil) -- GUID conversion, not slot index.
        assert(GetCharacterTimerunningSeasonID(123) == 13)
        assert(GetActiveTimerunningSeasonID() == 99)
        local function bad(...)
            local ok, message = pcall(GetCharacterTimerunningSeasonID, ...)
            assert(not ok and message:find('Usage: local timerunningSeasonID = GetCharacterTimerunningSeasonID(guid)', 1, true))
        end
        bad(); bad(nil); bad(false); bad({})
    "#).unwrap();
    env.set_screen_mode(ScreenKind::Game);
    assert!(env.state().borrow().lua_errors.is_empty());
}

/// A Login screen with the characters `plain` (no season), `season-3` and `future` (season 3,
/// a timestamp of the year 2100).
#[cfg(modern_retail_api)]
fn env_with_timerunning_characters() -> common::LockedEnv {
    use wow_ui_sim::c_api::c_login::character_roster::CharacterSlot;
    let env = common::lock_env(|| WowLuaEnv::new().unwrap());
    env.set_screen_mode(ScreenKind::Login);
    let fixture = env.state().borrow().bnet_friends[0].game_accounts[0].clone();
    let rows = [
        ("plain", None, 0),
        ("season-3", Some(3), 0),
        ("future", Some(3), 4_102_444_800),
    ];
    let slots = rows.map(|(guid, season_id, timestamp)| {
        let mut account = fixture.clone();
        account.wow_account_guid = guid.into();
        let mut slot = CharacterSlot::from(account);
        let record = slot.record.as_mut().unwrap();
        record.timerunning_season_id = season_id;
        record.timerunning_timestamp = timestamp;
        slot
    });
    env.state().borrow_mut().glue_login.characters = slots.into();
    env
}

/// VERIFIED (Retail, PTR and Forever, answer 285 part 3): the five conditions.
#[test]
#[cfg(modern_retail_api)]
fn timerunning_conversion_needs_the_settings_the_season_and_the_delay() {
    use wow_ui_sim::lua_api::globals::real::glue_state::TimerunningConversionSettings;
    let env = env_with_timerunning_characters();
    let allowed = |guid: &str| -> bool {
        env.eval(&format!(
            "return IsCharacterTimerunningConversionAllowed('{guid}')"
        ))
        .unwrap()
    };
    assert!(!allowed("season-3"), "the setting is off at first");
    let settings = |change: fn(&mut TimerunningConversionSettings)| {
        change(&mut env.state().borrow_mut().glue_state.timerunning_conversion);
    };
    settings(|server| server.enabled = true);
    assert!(allowed("season-3"));
    assert!(!allowed("plain"), "no season");
    assert!(!allowed("future"), "timestamp after the clock");
    assert!(!allowed("unknown"), "not in the list");
    settings(|server| server.max_season_id = 2);
    assert!(!allowed("season-3"), "season above the maximum");
    settings(|server| server.max_season_id = 3);
    assert!(allowed("season-3"), "season at the maximum");
    settings(|server| server.delay_seconds = 4_102_444_800);
    assert!(!allowed("season-3"), "the delay is not over");
}

#[test]
#[cfg(modern_retail_api)]
fn timerunning_conversion_needs_a_guid_and_a_glue_screen() {
    let env = env_with_timerunning_characters();
    env.exec(
        r#"
        local usage = 'Usage: local characterTimerunningConversionAllowed = '
            .. 'IsCharacterTimerunningConversionAllowed(guid)'
        local function fails(...)
            local ok, message = pcall(IsCharacterTimerunningConversionAllowed, ...)
            assert(not ok and message:find(usage, 1, true), tostring(message))
        end
        fails()
        fails(nil)
        fails(true)
        fails({})
        assert(IsCharacterTimerunningConversionAllowed(12) == false)
        "#,
    )
    .unwrap();
    env.set_screen_mode(ScreenKind::Game);
    env.exec("assert(IsCharacterTimerunningConversionAllowed == nil)")
        .unwrap();
}

#[test]
#[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
fn glue_experience_preset_setter_orders_native_cvar_and_login_events() {
    let env = common::lock_env(|| WowLuaEnv::new().unwrap());
    env.set_screen_mode(ScreenKind::Login);
    env.exec(r#"
        SetCVar('hasSelectedExperiencePreset', '0')
        presetEvents = {}
        local f = CreateFrame('Frame')
        for _, event in ipairs({'CVAR_UPDATE', 'LOGIN_STATE_CHANGED', 'GAME_RULES_CHANGED'}) do f:RegisterEvent(event) end
        f:SetScript('OnEvent', function(_, event, ...)
            table.insert(presetEvents, event)
            assert(C_Login.GetState().hasSelectedExperiencePreset)
            if event == 'CVAR_UPDATE' then
                assert(select('#', ...) == 2)
                local name, value = ...
                assert(name == 'hasSelectedExperiencePreset' and value == '1')
            else assert(select('#', ...) == 0) end
        end)
        local presets = Enum.ForeverExperiencePreset
        assert(presets.Classic == 0)
        -- GameRulesDocumentation.lua: Forever has Enhanced, PTR has Modern.
        assert((presets.Enhanced or presets.Modern) == 1 and not (presets.Enhanced and presets.Modern))
        assert(select('#', C_GameRules.SetForeverExperiencePresetPreLogin(257)) == 0)
        assert(table.concat(presetEvents, ',') == 'CVAR_UPDATE,LOGIN_STATE_CHANGED')
        presetEvents = {}
        C_GameRules.SetForeverExperiencePresetPreLogin(1)
        assert(table.concat(presetEvents, ',') == 'LOGIN_STATE_CHANGED')
    "#).unwrap();
    assert!(env.state().borrow().game_rules.experience_preset_changed);
    assert_eq!(
        env.state().borrow().game_rules.classic_experience_chosen,
        Some(false)
    );
    for (input, classic) in [
        ("256", true),
        ("0.9", true),
        ("1.9", false),
        ("'257'", false),
        ("true", true),
        ("'junk'", true),
    ] {
        env.exec(&format!("presetEvents = {{}}; C_GameRules.SetForeverExperiencePresetPreLogin({input}); assert(table.concat(presetEvents, ',') == 'LOGIN_STATE_CHANGED')")).unwrap();
        assert_eq!(
            env.state().borrow().game_rules.classic_experience_chosen,
            Some(classic)
        );
    }
    env.exec(r#"
        for _, input in ipairs({2, 255, 258, 2147483648, -2147483649}) do
            presetEvents = {}
            assert(not pcall(C_GameRules.SetForeverExperiencePresetPreLogin, input))
            assert(#presetEvents == 0)
        end
        local ok, message = pcall(C_GameRules.SetForeverExperiencePresetPreLogin)
        assert(not ok and message:find('Usage: C_GameRules.SetForeverExperiencePresetPreLogin(preset)', 1, true))
    "#).unwrap();
    assert_eq!(
        env.state().borrow().game_rules.classic_experience_chosen,
        Some(true)
    );
    assert!(env.state().borrow().lua_errors.is_empty());
    env.set_screen_mode(ScreenKind::Game);
    assert!(
        env.eval::<bool>(
            "return type(C_GameRules.SetForeverExperiencePresetPreLogin) == 'function'"
        )
        .unwrap()
    );
}

#[test]
#[cfg(feature = "client-ptr")]
fn glue_preset_login_notification_survives_synchronous_cvar_handler_error() {
    let env = common::lock_env(|| WowLuaEnv::new().unwrap());
    env.set_screen_mode(ScreenKind::Login);
    env.exec(
        r#"
        SetCVar('hasSelectedExperiencePreset', '0')
        -- ConsoleDocumentation.lua (PTR) declares CVAR_UPDATE without CallbackEvent.
        local callback = C_FunctionContainers.CreateCallback(function() end)
        assert(not pcall(RegisterEventCallback, 'CVAR_UPDATE', callback))
        local failing = CreateFrame('Frame')
        failing:RegisterEvent('CVAR_UPDATE')
        failing:SetScript('OnEvent', function() error('preset handler probe') end)
        loginNotified = 0
        local frame = CreateFrame('Frame')
        frame:RegisterEvent('LOGIN_STATE_CHANGED')
        frame:SetScript('OnEvent', function() loginNotified = loginNotified + 1 end)
        C_GameRules.SetForeverExperiencePresetPreLogin(1)
        assert(loginNotified == 1)
        assert(GetCVar('hasSelectedExperiencePreset') == '1')
    "#,
    )
    .unwrap();
    let errors = env.state().borrow().lua_errors.clone();
    assert!(
        !errors.is_empty()
            && errors
                .iter()
                .all(|error| error.to_string().contains("preset handler probe")),
        "only the failing handler reports: {errors:?}"
    );
}

#[test]
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn glue_login_settling_does_not_force_direct_character_select_refresh() {
    let env = common::lock_env(|| WowLuaEnv::new().unwrap());
    env.set_screen_mode(ScreenKind::Login);
    env.exec(
        r#"
        forcedSelectLoads, forcedSelectShows, forcedListRequests = 0, 0, 0
        CharacterSelect = {
            OnLoad = function() forcedSelectLoads = forcedSelectLoads + 1 end,
            OnShow = function() forcedSelectShows = forcedSelectShows + 1 end,
        }
        CharacterSelectListUtil = {
            GetCharacterListUpdate = function() forcedListRequests = forcedListRequests + 1 end,
        }
    "#,
    )
    .unwrap();
    settle_headless_startup(&env);
    let observed: (i32, i32, i32) = env
        .eval("return forcedSelectLoads, forcedSelectShows, forcedListRequests")
        .unwrap();
    assert_eq!(observed, (0, 0, 0));
    assert!(env.state().borrow().lua_errors.is_empty());
}

#[cfg(feature = "client-retail")]
#[test]
fn glue_retail_chat_source_preserves_r62_verified_asset_facts() {
    let ui = blizzard_ui_dir();
    let xml =
        std::fs::read_to_string(ui.join("Blizzard_ChatFrameBase/Mainline/FloatingChatFrame.xml"))
            .unwrap();
    let declaration = xml
        .lines()
        .find(|line| line.contains("name=\"ChatFrame1\""))
        .unwrap();
    assert!(declaration.contains("hidden=\"true\""));
    let chat =
        std::fs::read_to_string(ui.join("Blizzard_ChatFrameBase/Mainline/FloatingChatFrame.lua"))
            .unwrap();
    assert!(chat.contains("frame:SetShown(AllowChatFramesToShow(frame))"));
    let parent =
        std::fs::read_to_string(ui.join("Blizzard_GlueParent/Mainline/GlueParent.lua")).unwrap();
    let login = parent
        .lines()
        .find(|line| line.contains("[\"login\"]"))
        .unwrap();
    assert!(login.contains("AccountLogin") && !login.contains("allowChat"));
    let policy = parent
        .split("function AllowChatFramesToShow(chatFrame)")
        .nth(1)
        .unwrap()
        .split("\nend")
        .next()
        .unwrap();
    assert!(policy.contains("if chatFrame and info and info.allowChat then"));
    assert!(policy.contains("return false;"));
    // Static source facts do not establish the live winner or visible pixels.
}

const RETAIL_DISCONNECT_CONSUMER_SETUP: &str = r##"
assert(C_AddOns.IsAddOnLoaded("Blizzard_GlueXML"))
local source = debug.getinfo(CharacterSelectFrameMixin.OnShow, "S").source
assert(source:find("Blizzard_GlueXML/Mainline/CharacterSelect.lua", 1, true), source)
disconnectEvents = {}
disconnectListener = CreateFrame("Frame")
for _, event in ipairs({"AUTO_REALM_SWAP", "LAUNCHER_LOGIN_STATUS_CHANGED", "LOGIN_STATE_CHANGED", "CHARACTER_LIST_UPDATE"}) do
    disconnectListener:RegisterEvent(event)
end
disconnectListener:SetScript("OnEvent", function(_, event, ...)
    local entry = event .. ":" .. select("#", ...)
    if event == "AUTO_REALM_SWAP" then entry = entry .. ":" .. tostring(...) end
    table.insert(disconnectEvents, entry)
end)
"##;

const RETAIL_PENDING_CONSUMER_SETUP: &str = r##"
assert(C_AddOns.IsAddOnLoaded("Blizzard_GlueXML"))
local source = debug.getinfo(CharacterSelect_OnVASCharacterQueueStatusUpdate, "S").source
assert(source:find("Blizzard_GlueXML/Mainline/CharacterSelect.lua", 1, true), source)
queueUpdateGuids = {}
hooksecurefunc(CharacterSelectCharacterFrame, "UpdateCharacterMatchingGUID", function(_, guid)
    table.insert(queueUpdateGuids, guid)
end)
retrievingCount, retrievingArgumentCount = 0, -1
retrievingListener = CreateFrame("Frame")
retrievingListener:RegisterEvent("CHARACTER_LIST_RETRIEVING")
retrievingListener:SetScript("OnEvent", function(_, _, ...)
    assert(select("#", ...) == 0)
    retrievingCount = retrievingCount + 1
    retrievingArgumentCount = select("#", ...)
end)
"##;

#[cfg(feature = "client-retail")]
fn prepare_retail_disconnect_consumer(env: &WowLuaEnv) {
    env.exec(RETAIL_DISCONNECT_CONSUMER_SETUP)
        .expect("selected Retail disconnect consumer setup");
    env.state()
        .borrow_mut()
        .glue_login
        .seed_login_cancellation_recorded_for_host(false);
}

#[cfg(feature = "client-retail")]
fn seed_retail_disconnect_inputs(env: &WowLuaEnv) {
    env.state()
        .borrow_mut()
        .glue_login
        .seed_login_cancellation_recorded_for_host(false);
    env.state().borrow_mut().store_glue.disconnect_on_logout = true;
}

#[cfg(feature = "client-retail")]
fn retail_login_state(env: &WowLuaEnv) -> (i32, bool, i32, bool, bool) {
    env.eval("return C_Login.GetState()")
        .expect("C_Login.GetState should be readable")
}

#[cfg(feature = "client-retail")]
fn submit_retail_login_for_ticks(env: &WowLuaEnv, ticks: usize) {
    env.exec("C_Login.Login('state-fixture', CreateFrame('EditBox'))")
        .expect("Retail host login fixture should submit");
    wow_ui_sim::startup::run_extra_update_ticks(env, ticks);
}

#[cfg(feature = "client-retail")]
fn seed_two_retail_roster_records(env: &WowLuaEnv) -> (String, String) {
    let accounts: Vec<_> = env
        .state()
        .borrow()
        .bnet_friends
        .iter()
        .flat_map(|friend| &friend.game_accounts)
        .filter(|account| account.client_program == "WoW")
        .take(2)
        .cloned()
        .collect();
    assert_eq!(
        accounts.len(),
        2,
        "two backed WoW account rows are required"
    );
    let guids = (
        accounts[0].wow_account_guid.clone(),
        accounts[1].wow_account_guid.clone(),
    );
    assert_ne!(guids.0, guids.1, "backed roster GUIDs must be distinct");
    env.state().borrow_mut().glue_login.characters = accounts.into_iter().map(Into::into).collect();
    seed_retail_waiting_vas_records(env, [&guids.0, &guids.1]);
    guids
}

#[cfg(feature = "client-retail")]
fn seed_retail_waiting_vas_records(env: &WowLuaEnv, guids: [&str; 2]) {
    use wow_ui_sim::c_api::store_glue_model::VasPurchaseRecord;

    // The row uses queue state so this test does not depend on the unmodeled VAS lock helper.
    let state: i32 = env
        .eval("return Enum.VasPurchaseProgress.WaitingOnQueue")
        .expect("Retail WaitingOnQueue state should be available");
    let mut sim = env.state().borrow_mut();
    for guid in guids {
        sim.store_glue.purchase_states.insert(
            guid.to_owned(),
            VasPurchaseRecord {
                product_id: 0,
                state,
                errors: Vec::new(),
            },
        );
    }
}

#[cfg(feature = "client-retail")]
fn call_retail_queue_consumer(env: &WowLuaEnv, guid: &str, minutes: i32) {
    let code = format!("CharacterSelect_OnVASCharacterQueueStatusUpdate({guid:?}, {minutes})");
    env.exec(&code)
        .expect("original Retail queue-status consumer should succeed");
}

#[cfg(feature = "client-retail")]
fn retail_queue_time(env: &WowLuaEnv, guid: &str) -> Option<i32> {
    let code = format!("return CharacterSelectUtil.GetVASQueueTime({guid:?})");
    env.eval(&code)
        .expect("Retail queue time should be readable")
}

#[cfg(feature = "client-retail")]
fn reset_retail_queue_update_trace(env: &WowLuaEnv) {
    env.exec("queueUpdateGuids = {}").unwrap();
}

#[cfg(feature = "client-retail")]
fn retail_queue_update_trace(env: &WowLuaEnv) -> String {
    env.eval("return table.concat(queueUpdateGuids, ',')")
        .expect("queue update trace should be readable")
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_disconnect_public_state_clears_without_login_submission() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);
        prepare_retail_disconnect_consumer(&env);
        seed_retail_disconnect_inputs(&env);
        let before = retail_login_state(&env);
        assert_eq!(before, (1, true, 1, false, false));
        let result = env.exec("CharacterSelectFrameMixin.OnShow(CharacterSelect)");
        assert!(result.is_ok(), "original OnShow must succeed: {result:?}");
        assert_eq!(retail_login_state(&env), (1, false, 1, false, false));
    }
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_character_select_disconnect_consumer_publishes_ordered_events() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);
        prepare_retail_disconnect_consumer(&env);
        env.state().borrow_mut().store_glue.disconnect_on_logout = false;
        let no_disconnect = env.exec("CharacterSelectFrameMixin.OnShow(CharacterSelect)");
        env.exec("C_Login.Login('disconnect-probe', CreateFrame('EditBox'))").unwrap();
        wow_ui_sim::startup::run_extra_update_ticks(&env, 2);
        env.state().borrow_mut().glue_login.realm_list_available = true;
        assert_eq!(retail_login_state(&env), (1, true, 1, true, false));
        env.exec("disconnectEvents = {}").unwrap();
        seed_retail_disconnect_inputs(&env);
        let active = env.exec("CharacterSelectFrameMixin.OnShow(CharacterSelect)");
        let disconnect_on_logout: bool = env.eval("return C_StoreGlue.GetDisconnectOnLogout()").unwrap();
        assert!(!disconnect_on_logout, "original OnShow consumes the one-shot logout selector");
        let repeated = env.exec("CharacterSelectFrameMixin.OnShow(CharacterSelect)");
        wow_ui_sim::startup::run_extra_update_ticks(&env, 2);
        assert!(no_disconnect.is_ok(), "false selector must skip DisconnectFromServer: {no_disconnect:?}");
        assert!(active.is_ok(), "active consumer call must succeed: {active:?}");
        assert!(repeated.is_ok(), "disconnected consumer call must succeed: {repeated:?}");
        let events: String = env.eval("return table.concat(disconnectEvents, ',')").unwrap();
        assert_eq!(events, "AUTO_REALM_SWAP:1:false,LAUNCHER_LOGIN_STATUS_CHANGED:0,LOGIN_STATE_CHANGED:0");
        let returns: i32 = env.eval("return select('#', C_Login.DisconnectFromServer())").unwrap();
        assert_eq!(returns, 0);
        assert_eq!(retail_login_state(&env), (1, false, 1, false, false));
        env.set_screen_mode(ScreenKind::Game);
        let absent: bool = env.eval("return C_Login.DisconnectFromServer == nil").unwrap();
        assert!(absent, "DisconnectFromServer must be absent outside Glue");
    }
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_disconnect_consumer_clears_pending_connection() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);
        prepare_retail_disconnect_consumer(&env);
        seed_retail_disconnect_inputs(&env);
        submit_retail_login_for_ticks(&env, 1);
        assert_eq!(retail_login_state(&env), (4, false, 1, false, false));
        let result = env.exec("CharacterSelectFrameMixin.OnShow(CharacterSelect)");
        assert!(result.is_ok(), "pending disconnect consumer should succeed: {result:?}");
        assert_eq!(retail_login_state(&env), (1, false, 1, false, false));
    }
}

#[cfg(feature = "client-retail")]
fn exercise_retail_queue_while_pending(env: &WowLuaEnv, guid: &str, absent_guid: &str) {
    assert!(
        env.eval::<bool>("return IsCharacterListUpdatePending()")
            .unwrap()
    );
    assert_eq!(retail_queue_time(env, guid), None);
    assert_eq!(retail_queue_time(env, absent_guid), None);
    reset_retail_queue_update_trace(env);
    call_retail_queue_consumer(env, guid, 3);
    call_retail_queue_consumer(env, absent_guid, 4);
    assert_eq!(retail_queue_update_trace(env), "");
    assert_eq!(retail_queue_time(env, guid), Some(3));
    assert_eq!(retail_queue_time(env, absent_guid), Some(4));
}

#[cfg(feature = "client-retail")]
fn exercise_retail_queue_after_full_list(env: &WowLuaEnv, guid: &str) {
    wow_ui_sim::startup::run_extra_update_ticks(env, 1);
    assert!(
        !env.eval::<bool>("return IsCharacterListUpdatePending()")
            .unwrap()
    );
    reset_retail_queue_update_trace(env);
    call_retail_queue_consumer(env, guid, 5);
    assert_eq!(retail_queue_update_trace(env), guid);
    assert_eq!(retail_queue_time(env, guid), Some(5));
}

#[cfg(feature = "client-retail")]
fn exercise_retail_queue_for_second_nonzero(env: &WowLuaEnv, guid: &str) {
    // R88aa verifies the nonzero predicate; state 2 is a host seed, not a native writer.
    env.state()
        .borrow_mut()
        .glue_login
        .seed_character_list_completion_state_for_host(2);
    assert!(
        !env.eval::<bool>("return IsCharacterListUpdatePending()")
            .unwrap()
    );
    reset_retail_queue_update_trace(env);
    call_retail_queue_consumer(env, guid, 6);
    assert_eq!(retail_queue_update_trace(env), guid);
    assert_eq!(retail_queue_time(env, guid), Some(6));
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_character_select_pending_consumer_observes_list_completion() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);
        env.exec(RETAIL_PENDING_CONSUMER_SETUP).expect("selected Retail pending consumer setup");
        let (first_guid, second_guid) = seed_two_retail_roster_records(&env);
        let absent_guid = "Player-9-00000099";
        submit_retail_login_for_ticks(&env, 2);
        assert_eq!(env.eval::<i32>("return GetNumCharacters()").unwrap(), 2);
        let roster_guids: (String, String) = env.eval("return GetCharacterGUID(1), GetCharacterGUID(2)").unwrap();
        assert_eq!(roster_guids, (first_guid.clone(), second_guid.clone()));
        assert_ne!(absent_guid, first_guid);
        assert_ne!(absent_guid, second_guid);
        exercise_retail_queue_while_pending(&env, &first_guid, absent_guid);
        exercise_retail_queue_after_full_list(&env, &second_guid);
        exercise_retail_queue_for_second_nonzero(&env, &first_guid);
        let retrieved: (i32, i32) = env.eval("return retrievingCount, retrievingArgumentCount").unwrap();
        assert_eq!(retrieved, (1, 0));
        assert_eq!(env.eval::<i32>("return select('#', IsCharacterListUpdatePending())").unwrap(), 1);
        env.set_screen_mode(ScreenKind::Game);
        assert!(env.eval::<bool>("return IsCharacterListUpdatePending == nil and C_Login.DisconnectFromServer == nil").unwrap());
    }
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_character_select_pending_consumer_handles_empty_roster() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);
        env.exec(RETAIL_PENDING_CONSUMER_SETUP).expect("selected Retail pending consumer setup");
        env.state().borrow_mut().glue_login.characters.clear();
        submit_retail_login_for_ticks(&env, 2);
        assert_eq!(env.eval::<i32>("return GetNumCharacters()").unwrap(), 0);
        assert!(env.eval::<bool>("return IsCharacterListUpdatePending()").unwrap());
        let absent_guid = "Player-9-empty-roster";
        assert_eq!(retail_queue_time(&env, absent_guid), None);
        call_retail_queue_consumer(&env, absent_guid, 2);
        assert_eq!(retail_queue_update_trace(&env), "");
        wow_ui_sim::startup::run_extra_update_ticks(&env, 1);
        reset_retail_queue_update_trace(&env);
        call_retail_queue_consumer(&env, absent_guid, 7);
        assert_eq!(retail_queue_update_trace(&env), absent_guid);
        assert_eq!(retail_queue_time(&env, absent_guid), Some(7));
        assert!(!env.eval::<bool>("return IsCharacterListUpdatePending()").unwrap());
    }
}
