//! Shipped quest-header ownership after retiring the temporary workaround.
//!
//! Shipped Blizzard Lua owns the header: `PlayAddAnimation` is
//! `self.AddAnim:Restart()` (`Blizzard_ObjectiveTrackerModule.lua:779-781`),
//! called by `EndLayout` on the first display of a module (:201-217).
//! These selectors drive a normal Game startup with seeded watched quests;
//! nothing assigns layout state or starts the animation by hand. The startup
//! selector observes the shipped group stopped with progress 0 before the
//! startup events, playing after the first layout tick, and finished
//! (progress 1) after the startup settle.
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

/// Load the full Game addon set without firing startup events or settling
/// animation groups. The shipped manager attaches the quest module during
/// `Init` (after `VARIABLES_LOADED` and `PLAYER_ENTERING_WORLD`); the first
/// layout then starts `AddAnim` through `EndLayout`.
fn loaded_game_env() -> WowLuaEnv {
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
    crate::common::load_startup_bootstraps(&env);
    env.apply_post_load_workarounds();
    env
}

fn fire_game_startup(env: &WowLuaEnv) {
    fire_startup_events_for_screen(env, ScreenKind::Game);
}

fn game_startup_env() -> WowLuaEnv {
    let env = loaded_game_env();
    fire_game_startup(&env);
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

#[derive(Debug)]
struct HeaderSurface {
    attached: bool,
    module_visible: bool,
    header_visible: bool,
    header_alpha: f64,
    text_visible: bool,
    text: String,
    text_alpha: f64,
    header_effective_alpha: f64,
    text_r: f64,
    text_g: f64,
    text_b: f64,
    text_color_a: f64,
    background_alpha: f64,
    shine_alpha: f64,
    glow_alpha: f64,
    minimize_alpha: f64,
    add_anim_playing: bool,
    add_anim_done: bool,
    add_anim_progress: f64,
    block_visible_count: i32,
}

type SurfaceValues = (
    bool,
    bool,
    bool,
    f64,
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
    f64,
    bool,
    bool,
    f64,
    i32,
);

fn surface_lua() -> &'static str {
    r#"
            local m = QuestObjectiveTracker
            assert(m, "QuestObjectiveTracker XML group must exist before startup events")
            assert(m.Header, "QuestObjectiveTracker.Header XML group must exist")
            local h = m.Header
            assert(h.Text, "QuestObjectiveTracker.Header.Text must exist")
            assert(h.AddAnim, "QuestObjectiveTracker.Header.AddAnim group must exist")
            local text_region = h.Text
            local attached = m.parentContainer ~= nil and m.parentContainer == ObjectiveTrackerFrame
            local visible_blocks = 0
            if m.usedBlocks then for _, blocks in pairs(m.usedBlocks) do if type(blocks) == "table" then for _, block in pairs(blocks) do if block.IsVisible and block:IsVisible() then visible_blocks = visible_blocks + 1 end end end end end
            local r, g, b, a = text_region:GetTextColor()
            return attached, m:IsVisible(), h:IsVisible(), h:GetAlpha(), text_region:IsVisible(), text_region:GetText(), text_region:GetAlpha(), h:GetEffectiveAlpha(), r, g, b, a, h.Background:GetAlpha(), h.Shine:GetAlpha(), h.Glow:GetAlpha(), h.MinimizeButton:GetAlpha(), h.AddAnim:IsPlaying(), h.AddAnim:IsDone(), h.AddAnim:GetProgress(), visible_blocks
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
        header_alpha: v.3,
        text_visible: v.4,
        text: v.5,
        text_alpha: v.6,
        header_effective_alpha: v.7,
        text_r: v.8,
        text_g: v.9,
        text_b: v.10,
        text_color_a: v.11,
        background_alpha: v.12,
        shine_alpha: v.13,
        glow_alpha: v.14,
        minimize_alpha: v.15,
        add_anim_playing: v.16,
        add_anim_done: v.17,
        add_anim_progress: v.18,
        block_visible_count: v.19,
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

fn assert_effective_alpha(surface: &HeaderSurface) {
    assert!(
        surface.header_effective_alpha > 0.0,
        "header effective alpha must be readable (effective {}, header alpha {}, text alpha {})",
        surface.header_effective_alpha,
        surface.header_alpha,
        surface.text_alpha
    );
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
    assert_effective_alpha(surface);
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

fn assert_initial_add_anim(surface: &HeaderSurface) {
    // The shipped manager attaches the module in `Init`, which runs after
    // both `PLAYER_ENTERING_WORLD` and `VARIABLES_LOADED`
    // (`Blizzard_ObjectiveTrackerManager.lua:190-216,230`). Before the
    // startup events the module is therefore not attached yet, but its XML
    // `AddAnim` group already exists and must be stopped at progress 0.
    assert!(
        !surface.add_anim_playing,
        "AddAnim must be stopped before the startup events"
    );
    assert!(
        !surface.add_anim_done,
        "AddAnim must not be done before the startup events"
    );
    assert_eq!(
        surface.add_anim_progress, 0.0,
        "AddAnim progress must be 0 before the startup events"
    );
}

fn assert_alpha_differs(actual: f64, endpoint: f64, name: &str) {
    assert!(
        (actual - endpoint).abs() > 0.001,
        "{name} alpha must be mid-animation, not endpoint {endpoint} (got {actual})"
    );
}

fn assert_playing_header_alphas(surface: &HeaderSurface) {
    assert_alpha_differs(surface.background_alpha, 1.0, "Background");
    assert_alpha_differs(surface.minimize_alpha, 1.0, "MinimizeButton");
    // An Alpha animation writes nothing in its start delay (0.2 s for Shine).
    assert_alpha(surface.shine_alpha, 0.0, "Shine");
    assert_alpha_differs(surface.glow_alpha, 0.0, "Glow");
}

fn assert_playing_add_anim(surface: &HeaderSurface) {
    assert!(
        surface.add_anim_playing,
        "shipped layout must start AddAnim"
    );
    assert!(
        surface.attached,
        "quest module must attach to ObjectiveTrackerFrame after startup events"
    );
    assert!(
        surface.block_visible_count > 0,
        "seeded watched quest must produce a visible quest block"
    );
}

fn assert_finished_add_anim(surface: &HeaderSurface) {
    assert!(
        !surface.add_anim_playing,
        "AddAnim must finish after the startup settle"
    );
    assert!(
        surface.add_anim_done,
        "AddAnim must be done after the settle"
    );
    assert_eq!(
        surface.add_anim_progress, 1.0,
        "finished AddAnim progress must be 1 (a stopped group keeps 0)"
    );
    assert!(
        surface.block_visible_count > 0,
        "settled quest block must stay visible"
    );
}

#[test]
fn quest_header_settles_visible_after_normal_startup() {
    let env = loaded_game_env();
    assert_initial_add_anim(&read_surface(&env));
    fire_game_startup(&env);
    tick(&env);
    let playing = read_surface(&env);
    assert_playing_add_anim(&playing);
    assert_playing_header_alphas(&playing);
    settle_startup_animation_groups(&env);
    let after = read_surface(&env);
    assert_finished_add_anim(&after);
    assert_header_visible(&after);
    assert_settled_text(&after);
    assert_alpha(after.header_alpha, 1.0, "Header");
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
