//! Original quest-header animation on modern profiles (retire-workarounds-101).
//!
//! Shipped Blizzard Lua owns the header: `PlayAddAnimation` is
//! `self.AddAnim:Restart()` (`Blizzard_ObjectiveTrackerModule.lua:779-781`).
//! The retired workaround stopped that animation and forced terminal alphas.
//! These selectors drive the real XML-created header through its normal
//! opener (`PlayAddAnimation`, as `EndLayout` calls it) and the post-event hook.
#![cfg(all(
    any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ),
    feature = "gui",
    feature = "optional-tests"
))]

use wow_ui_sim::loader::find_toc_file;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::toc::TocFile;

fn tracker_env() -> WowLuaEnv {
    let cache = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path().unwrap();
    assert_selected_files(&cache);
    let (env, loaded) = crate::common::blizzard_addon_harness::build_blizzard_addon_closure_env(
        &cache,
        &["Blizzard_ObjectiveTracker"],
        &[],
    );
    assert!(
        loaded
            .iter()
            .any(|name| name == "Blizzard_ObjectiveTracker")
    );
    env.exec(HEADER_IDENTITY_LUA).unwrap();
    env
}

fn assert_selected_files(cache: &std::path::Path) {
    let toc_path = find_toc_file(&cache.join("Blizzard_ObjectiveTracker")).unwrap();
    assert_eq!(
        toc_path.file_name().unwrap(),
        "Blizzard_ObjectiveTracker.toc"
    );
    let toc = TocFile::from_file(&toc_path).unwrap();
    assert!(toc.allows_screen(ScreenKind::Game));
    for selected in [
        "Blizzard_ObjectiveTrackerModule.lua",
        "Blizzard_ObjectiveTrackerModule.xml",
        "Blizzard_QuestObjectiveTracker.lua",
        "Blizzard_QuestObjectiveTracker.xml",
    ] {
        assert!(toc.files.iter().any(|file| file == selected), "{selected}");
    }
}

const HEADER_IDENTITY_LUA: &str = r#"
local header = QuestObjectiveTracker.Header
assert(header and header:GetParent() == QuestObjectiveTracker)
assert(header.PlayAddAnimation == ObjectiveTrackerModuleHeaderMixin.PlayAddAnimation)
local info = debug.getinfo(header.PlayAddAnimation, 'S')
assert(info.source:gsub('\\', '/'):find('Blizzard_ObjectiveTrackerModule.lua', 1, true))
print('original header consumer: ' .. info.source .. ':' .. info.linedefined)
assert(header.AddAnim and header.Background and header.Glow and header.Shine)
assert(header.Text and header.Text:GetText() == TRACKER_HEADER_QUESTS)
"#;

fn populate_module(env: &WowLuaEnv) {
    env.exec(
        r#"
        QuestObjectiveTracker.state = ObjectiveTrackerModuleState.ShownFully
        QuestObjectiveTracker.contentsHeight = 80
        QuestObjectiveTracker:SetCollapsed(false)
        assert(QuestObjectiveTracker:GetContentsHeight() == 80)
        assert(not QuestObjectiveTracker:IsCollapsed())
        "#,
    )
    .unwrap();
}

fn play_and_apply(env: &WowLuaEnv) -> bool {
    env.exec(
        "QuestObjectiveTracker.Header:PlayAddAnimation(); \
         assert(QuestObjectiveTracker.Header.AddAnim:IsPlaying(), 'Restart starts XML AddAnim')",
    )
    .unwrap();
    env.apply_post_event_workarounds();
    env.eval("return QuestObjectiveTracker.Header.AddAnim:IsPlaying()")
        .unwrap()
}

#[test]
fn original_header_animation_survives_post_event_on_modern_profiles() {
    let env = tracker_env();
    populate_module(&env);
    for _ in 0..2 {
        assert!(
            play_and_apply(&env),
            "post-event workaround must not Stop the original XML AddAnim"
        );
    }
}

#[test]
fn collapsed_header_animation_survives_post_event_on_modern_profiles() {
    let env = tracker_env();
    populate_module(&env);
    env.exec("QuestObjectiveTracker:SetCollapsed(true)")
        .unwrap();
    assert!(
        play_and_apply(&env),
        "collapsed module (native isCollapsed) must not have its AddAnim stopped"
    );
}

#[test]
fn settled_header_surface_after_animation_clock_preservation() {
    let env = tracker_env();
    populate_module(&env);
    // Q6: normal opener only. Direct EndLayout needs a container
    // (parentContainer), which the addon-closure fixture does not create;
    // shipped EndLayout reaches PlayAddAnimation the same way (Module.lua:211).
    env.exec("QuestObjectiveTracker.Header:PlayAddAnimation()")
        .unwrap();
    wow_ui_sim::startup::settle_startup_animation_groups(&env);
    let (text, bg, shine, glow, minimize) = read_settled_surface(&env);
    assert_eq!(text, "Quests", "header text from TRACKER_HEADER_QUESTS");
    assert_alpha(bg, 1.0, "Background");
    assert_alpha(shine, 0.0, "Shine");
    assert_alpha(glow, 0.0, "Glow");
    assert_alpha(minimize, 1.0, "MinimizeButton");
}

fn read_settled_surface(env: &WowLuaEnv) -> (String, f64, f64, f64, f64) {
    env.eval(
        r#"
        local h = QuestObjectiveTracker.Header
        return h.Text:GetText() or "",
            h.Background:GetAlpha() or -1,
            h.Shine:GetAlpha() or -1,
            h.Glow:GetAlpha() or -1,
            h.MinimizeButton:GetAlpha() or -1
        "#,
    )
    .unwrap()
}

fn assert_alpha(actual: f64, expected: f64, name: &str) {
    assert!(
        (actual - expected).abs() <= 0.001,
        "{name} alpha must settle to {expected} (got {actual})"
    );
}
