use super::*;
use crate::iced_app::app::AppInit;
use crate::iced_app::update_helpers::build_hit_grid;
use iced::Size;
use std::cell::RefCell;
use std::rc::Rc;
use tokio::sync::mpsc;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::render::{GlyphAtlas, WowFontSystem};
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::texture::TextureManager;

pub(super) fn build_test_app(screen_kind: ScreenKind) -> App {
    let env = Rc::new(RefCell::new(
        WowLuaEnv::new().expect("Failed to create Lua environment"),
    ));
    env.borrow().set_screen_mode(screen_kind);
    env.borrow().set_screen_size(800.0, 600.0);

    let texture_manager = Rc::new(RefCell::new(TextureManager::new()));
    let font_system = Rc::new(RefCell::new(WowFontSystem::new()));
    let glyph_atlas = Rc::new(RefCell::new(GlyphAtlas::new()));
    let (_cmd_tx, cmd_rx) = mpsc::channel(1);
    let (_lua_tx, lua_rx) = std::sync::mpsc::channel();

    let app = App::build_app(AppInit {
        env: Rc::clone(&env),
        log_messages: Vec::new(),
        texture_manager,
        font_system,
        glyph_atlas,
        cmd_rx,
        lua_rx,
        debug_borders: false,
        debug_anchors: false,
        saved_vars: None,
        config: wow_ui_sim::config::SimConfig::default(),
    });
    app.screen_size.set(Size::new(800.0, 600.0));
    app
}

pub(super) fn rebuild_hittable_cache(app: &App) {
    let env = app.env.borrow();
    let mut state = env.state().borrow_mut();
    state.ensure_layout_rects();
    let grid = build_hit_grid(&mut state, 800.0, 600.0);
    *app.cached_hittable.borrow_mut() = Some(grid);
}

const PASS_THROUGH_SETUP_LUA: &str = r#"
    PassThroughParent = CreateFrame("Button", "PassThroughParent", UIParent)
    PassThroughParent:SetSize(100, 100)
    PassThroughParent:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 100, -100)
    PassThroughParent:EnableMouse(true)
    PassThroughParent:RegisterForClicks("LeftButtonUp", "RightButtonUp")
    PassThroughParent:SetScript("OnClick", function(_, button)
        if button == "LeftButton" then
            __pass_parent_left = (__pass_parent_left or 0) + 1
        elseif button == "RightButton" then
            __pass_parent_right = (__pass_parent_right or 0) + 1
        end
    end)

    PassThroughChild = CreateFrame("Button", "PassThroughChild", PassThroughParent)
    PassThroughChild:SetAllPoints(PassThroughParent)
    PassThroughChild:EnableMouse(true)
    PassThroughChild:RegisterForClicks("LeftButtonUp", "RightButtonUp")
    PassThroughChild:SetScript("OnClick", function(_, button)
        if button == "LeftButton" then
            __pass_child_left = (__pass_child_left or 0) + 1
        elseif button == "RightButton" then
            __pass_child_right = (__pass_child_right or 0) + 1
        end
    end)

    PassThroughChild:SetPassThroughButtons("RightButton")

    __pass_parent_left = 0
    __pass_parent_right = 0
    __pass_child_left = 0
    __pass_child_right = 0
"#;

pub(super) fn setup_pass_through_test_frames(app: &App) {
    app.env
        .borrow()
        .exec(PASS_THROUGH_SETUP_LUA)
        .expect("pass-through frame setup should succeed");
}

pub(super) fn read_pass_through_counters(app: &App) -> (f64, f64, f64, f64) {
    app.env
        .borrow()
        .eval(
            "return __pass_parent_left, __pass_parent_right, __pass_child_left, __pass_child_right",
        )
        .expect("pass-through counters should be readable")
}

pub(super) fn clear_pass_through_buttons(app: &App) {
    let env = app.env.borrow();
    env.exec(
        r#"
        PassThroughChild:SetPassThroughButtons()
        __pass_parent_right = 0
        __pass_child_right = 0
        "#,
    )
    .expect("clearing pass-through buttons should succeed");
}

/// Load a Blizzard addon and the addons it depends on from the UI cache.
#[cfg(not(feature = "client-wrath"))]
pub(super) fn load_blizzard_addon_closure(app: &App, addon: &str) {
    let ui = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path().expect("Blizzard UI cache");
    let env = app.env.borrow();
    env.state().borrow_mut().addon_base_paths = vec![ui.clone()];
    let addons = wow_ui_sim::loader::discover_blizzard_addon_closure_with_overrides_and_tocs(
        &env.toc_cache(),
        &ui,
        ScreenKind::Game,
        &[addon],
        &[],
    );
    for (name, toc) in addons {
        let already_loaded = env
            .state()
            .borrow()
            .addons
            .iter()
            .any(|loaded| loaded.folder_name == name);
        if !already_loaded {
            wow_ui_sim::loader::load_addon(&env.loader_env(), &toc)
                .unwrap_or_else(|error| panic!("{name} should load: {error}"));
        }
    }
}

fn is_addon_loaded(env: &WowLuaEnv, name: &str) -> bool {
    env.state().borrow().addons.iter().any(|addon| {
        addon.folder_name == name && addon.is_loaded_in_environment(addon.use_secure_env)
    })
}

/// Load the whole game UI of the client and settle its startup.
pub(super) fn load_blizzard_game_ui_for_mouse_test(app: &App) {
    use wow_ui_sim::loader::{
        discover_all_blizzard_addons, discover_blizzard_addons_for_screen, load_addon,
        load_startup_addon_without_event, register_load_with_addons,
    };

    let env = app.env.borrow();
    env.set_screen_mode(ScreenKind::Game);
    let addons_dir = wow_ui_sim::client_profile::blizzard_ui_addons_dir();
    // Classic `Blizzard_UIParentPanelManager` is only a `LoadWith` follower of UIParent.
    register_load_with_addons(
        &env.loader_env(),
        &discover_all_blizzard_addons(&addons_dir),
    );

    if let Some(framexml_toc) = wow_ui_sim::client_profile::blizzard_ui_framexml_toc() {
        load_addon(&env.loader_env(), &framexml_toc).expect("FrameXML should load");
    }

    env.state().borrow_mut().addon_base_paths = vec![addons_dir.clone()];
    let addons = discover_blizzard_addons_for_screen(&addons_dir, ScreenKind::Game);
    for (name, toc_path) in addons {
        if is_addon_loaded(&env, &name) {
            continue;
        }
        load_startup_addon_without_event(&env.loader_env(), &toc_path)
            .unwrap_or_else(|err| panic!("{name} should load: {err}"));
        if name == "Blizzard_EnvironmentCleanup" {
            env.restore_post_cleanup_globals();
        }
    }

    env.apply_post_load_workarounds();
    wow_ui_sim::startup::settle_headless_startup(&env);
}
