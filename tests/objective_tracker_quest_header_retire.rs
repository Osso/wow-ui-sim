//! Shipped quest-header ownership after retiring the temporary workaround.
//!
//! Shipped Blizzard Lua owns the header: `PlayAddAnimation` is
//! `self.AddAnim:Restart()` (`Blizzard_ObjectiveTrackerModule.lua:779-781`),
//! called by `EndLayout` on the first display of a module (:201-217).
//! These selectors drive a normal Game startup with seeded watched quests;
//! nothing assigns layout state or starts the animation by hand.
#![cfg(all(
    any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ),
    feature = "gui",
    feature = "optional-tests"
))]

use wow_ui_sim::loader::{discover_blizzard_addons_for_screen, load_addon};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::paths::default_blizzard_ui_addons_path;
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::startup::{fire_startup_events_for_screen, settle_startup_animation_groups};

fn blizzard_ui_dir() -> std::path::PathBuf {
    default_blizzard_ui_addons_path().expect("Blizzard UI cache should be synced")
}

/// Load the full Game addon set and fire startup events, without settling
/// animation groups. The shipped manager attaches the quest module during
/// `Init` (after `VARIABLES_LOADED` and `PLAYER_ENTERING_WORLD`); the first
/// layout then starts `AddAnim` through `EndLayout`.
fn game_startup_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.set_screen_size(1024.0, 768.0);
    env.set_screen_mode(ScreenKind::Game);
    env.state().borrow_mut().addon_base_paths = vec![blizzard_ui_dir()];
    crate::common::load_profile_framexml(&env);
    let addons = discover_blizzard_addons_for_screen(&blizzard_ui_dir(), ScreenKind::Game);
    for (name, toc_path) in &addons {
        load_addon(&env.loader_env(), toc_path)
            .unwrap_or_else(|err| panic!("Failed to load Blizzard addon {name}: {err}"));
    }
    env.apply_post_load_workarounds();
    fire_startup_events_for_screen(&env, ScreenKind::Game);
    env
}

fn tick(env: &WowLuaEnv) {
    wow_ui_sim::startup::fire_one_on_update_tick(env);
}

fn tick_and_settle(env: &WowLuaEnv) {
    tick(env);
    settle_startup_animation_groups(env);
}

fn tick_frames(env: &WowLuaEnv) {
    wow_ui_sim::startup::run_extra_update_ticks(env, 3);
}

struct HeaderSurface {
    attached: bool,
    module_visible: bool,
    header_visible: bool,
    text_visible: bool,
    text: String,
    text_alpha: f64,
    text_r: f64,
    text_g: f64,
    text_b: f64,
    text_color_a: f64,
    background_alpha: f64,
    shine_alpha: f64,
    glow_alpha: f64,
    minimize_alpha: f64,
    add_anim_playing: bool,
    block_count: i32,
}

type SurfaceValues = (
    bool,
    bool,
    bool,
    bool,
    String,
    f64,
    f64,
    f64,
    f64,
    f64,
    f64,
    f64,
    f64,
    f64,
    bool,
    i32,
);

fn surface_lua() -> &'static str {
    r#"
            local m = QuestObjectiveTracker
            if not m or not m.Header or not m.Header.Text then return false, false, false, false, "", -1, 0, 0, 0, 0, -1, -1, -1, -1, false, 0 end
            local h = m.Header
            local text_region = h.Text
            local attached = m.parentContainer ~= nil and m.parentContainer == ObjectiveTrackerFrame
            local count = 0
            if m.usedBlocks then for _, blocks in pairs(m.usedBlocks) do if type(blocks) == "table" then for _ in pairs(blocks) do count = count + 1 end end end end
            local r, g, b, a = text_region:GetTextColor()
            return attached, m:IsVisible(), h:IsVisible(), text_region:IsVisible(), text_region:GetText() or "", text_region:GetAlpha() or -1, r or 0, g or 0, b or 0, a or 0, h.Background:GetAlpha() or -1, h.Shine:GetAlpha() or -1, h.Glow:GetAlpha() or -1, h.MinimizeButton:GetAlpha() or -1, h.AddAnim:IsPlaying(), count
    "#
}

fn eval_surface_values(env: &WowLuaEnv) -> SurfaceValues {
    env.eval(surface_lua()).expect("eval quest header surface")
}

fn surface_from_values(v: SurfaceValues) -> HeaderSurface {
    HeaderSurface {
        attached: v.0,
        module_visible: v.1,
        header_visible: v.2,
        text_visible: v.3,
        text: v.4,
        text_alpha: v.5,
        text_r: v.6,
        text_g: v.7,
        text_b: v.8,
        text_color_a: v.9,
        background_alpha: v.10,
        shine_alpha: v.11,
        glow_alpha: v.12,
        minimize_alpha: v.13,
        add_anim_playing: v.14,
        block_count: v.15,
    }
}

fn read_surface(env: &WowLuaEnv) -> HeaderSurface {
    surface_from_values(eval_surface_values(env))
}

fn assert_header_visible(surface: &HeaderSurface) {
    assert!(surface.module_visible, "quest module must be visible");
    assert!(surface.header_visible, "quest header must be visible");
    assert!(surface.text_visible, "quest header text must be visible");
}

fn assert_settled_text(surface: &HeaderSurface) {
    assert_eq!(
        surface.text, "Quests",
        "header text from TRACKER_HEADER_QUESTS"
    );
    assert!(
        surface.text_alpha > 0.0,
        "header text alpha must be readable"
    );
    assert!(
        surface.text_color_a > 0.0,
        "header text color alpha must be readable"
    );
    assert!(
        surface.text_r > 0.2 || surface.text_g > 0.2 || surface.text_b > 0.2,
        "header text color must not be black (r={}, g={}, b={})",
        surface.text_r,
        surface.text_g,
        surface.text_b
    );
}

fn assert_alpha(actual: f64, expected: f64, name: &str) {
    assert!(
        (actual - expected).abs() <= 0.001,
        "{name} alpha must settle to {expected} (got {actual})"
    );
}

#[test]
fn quest_header_settles_visible_after_normal_startup() {
    let env = game_startup_env();
    tick(&env);
    let before = read_surface(&env);
    assert!(
        before.attached,
        "quest module must attach to ObjectiveTrackerFrame"
    );
    assert!(
        before.block_count > 0,
        "seeded watched quest must produce a quest block"
    );
    assert!(
        before.add_anim_playing,
        "shipped layout must start AddAnim (stopped -> playing)"
    );
    settle_startup_animation_groups(&env);
    let after = read_surface(&env);
    assert!(
        !after.add_anim_playing,
        "AddAnim must finish after the startup settle"
    );
    assert_header_visible(&after);
    assert_settled_text(&after);
    assert_alpha(after.background_alpha, 1.0, "Background");
    assert_alpha(after.minimize_alpha, 1.0, "MinimizeButton");
    assert_alpha(after.shine_alpha, 0.0, "Shine");
    assert_alpha(after.glow_alpha, 0.0, "Glow");
}

/// Collapse through the shipped minimize button: `OnToggle` calls the
/// module's `ToggleCollapsed`, which hides the contents frame and marks the
/// attached module dirty so the container relayouts.
#[test]
fn collapsed_quest_module_hides_contents_after_layout() {
    let env = game_startup_env();
    tick_and_settle(&env);
    env.exec(
        "QuestObjectiveTracker.Header.MinimizeButton:GetScript('OnClick')(QuestObjectiveTracker.Header.MinimizeButton)",
    )
    .unwrap();
    tick_frames(&env);
    let (collapsed, contents_shown, module_shown, header_shown): (bool, bool, bool, bool) = env
        .eval(
            r#"
            local m = QuestObjectiveTracker
            return m:IsCollapsed(),
                m.ContentsFrame:IsShown(),
                m:IsVisible(),
                m.Header:IsVisible()
            "#,
        )
        .unwrap();
    assert!(
        collapsed,
        "module must report collapsed after minimize click"
    );
    assert!(!contents_shown, "contents frame must hide when collapsed");
    assert!(module_shown, "collapsed module header row stays visible");
    assert!(header_shown, "collapsed header stays visible");
}

fn remove_all_quest_watches(env: &WowLuaEnv) {
    env.exec(
        r#"
        assert(C_QuestLog.GetNumQuestWatches() > 0, "seeded startup must watch a quest")
        for i = C_QuestLog.GetNumQuestWatches(), 1, -1 do
            local quest_id = C_QuestLog.GetQuestIDForQuestWatchIndex(i)
            assert(C_QuestLog.RemoveQuestWatch(quest_id))
        end
        "#,
    )
    .unwrap();
}

/// Empty layout through real inputs: removing every quest watch makes the
/// module non-displayable, so `EndLayout` hides the whole module.
#[test]
fn empty_quest_module_hides_after_layout() {
    let env = game_startup_env();
    tick_and_settle(&env);
    remove_all_quest_watches(&env);
    tick_frames(&env);
    let (watched, module_shown, header_shown, displayable): (i32, bool, bool, bool) = env
        .eval(
            r#"
            local m = QuestObjectiveTracker
            return C_QuestLog.GetNumQuestWatches(),
                m:IsVisible(),
                m.Header:IsVisible(),
                m:IsDisplayable()
            "#,
        )
        .unwrap();
    assert_eq!(watched, 0, "all quest watches removed");
    assert!(!displayable, "empty module must not be displayable");
    assert!(
        !module_shown,
        "empty module must not be visible after layout"
    );
    assert!(
        !header_shown,
        "empty module header row must not be visible with the module"
    );
}
