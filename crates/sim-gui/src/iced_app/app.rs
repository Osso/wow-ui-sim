//! App struct definition and core initialization.

use iced::{Point, Size, Task, window};
#[cfg(test)]
use rilua::LuaApiMut;
use rustc_hash::{FxHashMap, FxHashSet};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use tokio::sync::mpsc;
use tokio::sync::oneshot;

use crate::render::{GlyphAtlas, WowFontSystem};
use debug_server::ScreenshotData;
#[cfg(target_os = "linux")]
use iced_layout_inspector::server as debug_server;
#[cfg(not(target_os = "linux"))]
use wow_ui_sim::inspector_server_stub as debug_server;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::globals::spellbook_data::{SkillLineData, player_catalogue};
use wow_ui_sim::lua_server;
use wow_ui_sim::saved_variables::SavedVariablesManager;
use wow_ui_sim::texture::TextureManager;
use wow_ui_sim::widget::{Frame, WidgetType};

use super::Message;
use super::state::{InspectorState, SecondaryButton};

/// Active cooldown widgets and, in Unix mode, the elapsed step that was drawn.
type ActiveCooldownSteps = FxHashMap<u64, Option<u64>>;

type RenderResources = (
    Rc<RefCell<TextureManager>>,
    Rc<RefCell<WowFontSystem>>,
    Rc<RefCell<GlyphAtlas>>,
);

struct AppInitialSelections {
    xp_level: String,
    party_size: String,
    class: String,
    race: String,
    rot_level: String,
    movement: wow_ui_sim::config::MovementConfig,
}

/// One frame at 60 Hz: the fastest tick rate, matching a 60 FPS client frame.
const FRAME_INTERVAL: std::time::Duration = std::time::Duration::from_micros(16_667);
const GUI_STARTUP_ON_UPDATE_TICKS: usize = 16;
const GUI_STARTUP_TIMER_PASSES: usize = 10;

struct GuiStartupProgress {
    timer_passes_remaining: usize,
    on_update_ticks_remaining: usize,
}

impl GuiStartupProgress {
    fn new() -> Self {
        Self {
            timer_passes_remaining: GUI_STARTUP_TIMER_PASSES,
            on_update_ticks_remaining: GUI_STARTUP_ON_UPDATE_TICKS,
        }
    }

    /// Preserve the settling budget, but never consume two timer snapshots in one turn.
    fn advance(&mut self, env: &WowLuaEnv) -> bool {
        if self.timer_passes_remaining == 0 {
            wow_ui_sim::startup::fire_one_on_update_tick(env);
            if env.state().borrow().simulator_exit_requested {
                return false;
            }
            self.on_update_ticks_remaining -= 1;
            self.timer_passes_remaining = GUI_STARTUP_TIMER_PASSES;
        }
        self.timer_passes_remaining -= 1;
        match env.process_timers() {
            Ok(0) => self.timer_passes_remaining = 0,
            Ok(_) => {}
            Err(error) => {
                wow_ui_sim::logging::eprintln_elapsed(&format!(
                    "[GUI startup timers] error: {error}"
                ));
                self.timer_passes_remaining = 0;
            }
        }
        self.timer_passes_remaining == 0 && self.on_update_ticks_remaining == 0
    }
}

/// Debug visualization options.
#[derive(Default, Clone)]
pub struct DebugOptions {
    pub borders: bool,
    pub anchors: bool,
}

pub(super) type UiCompletion = Rc<RefCell<Option<Result<(), String>>>>;

// Thread-local storage for init params
thread_local! {
    pub static INIT_ENV: RefCell<Option<WowLuaEnv>> = const { RefCell::new(None) };
    pub static INIT_DEBUG: RefCell<Option<DebugOptions>> = const { RefCell::new(None) };
    pub static INIT_SAVED_VARS: RefCell<Option<SavedVariablesManager>> = const { RefCell::new(None) };
    pub static INIT_EXEC_LUA: RefCell<Option<(String, bool)>> = const { RefCell::new(None) };
    pub(super) static INIT_COMPLETION: RefCell<Option<UiCompletion>> = const { RefCell::new(None) };
}

/// Fire the standard WoW startup events.
pub fn fire_startup_events(env: &Rc<RefCell<WowLuaEnv>>) {
    let env = env.borrow();
    let screen = env.state().borrow().screen_kind;
    wow_ui_sim::logging::println_elapsed("[Startup] beginning startup event dispatch");
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, screen);
    wow_ui_sim::logging::println_elapsed("[Startup] startup event dispatch complete");
}

/// Application state.
pub struct App {
    pub(super) completion: UiCompletion,
    pub(crate) env: Rc<RefCell<WowLuaEnv>>,
    pub(crate) log_messages: Vec<String>,
    pub(crate) command_input: String,
    pub(crate) texture_manager: Rc<RefCell<TextureManager>>,
    pub(crate) font_system: Rc<RefCell<WowFontSystem>>,
    pub(crate) glyph_atlas: Rc<RefCell<GlyphAtlas>>,
    pub(crate) hovered_frame: Option<u64>,
    /// The hyperlink under the pointer.
    pub(crate) hovered_link: Option<super::hyperlink_input::PointedLink>,
    /// The link each button went down on: left, then the secondary buttons.
    pub(crate) pressed_links:
        [Option<super::hyperlink_input::ClickKey>; SecondaryButton::COUNT + 1],
    pub(crate) html_layout: std::cell::RefCell<super::hyperlink_input::LastHtmlLayout>,
    /// Something drawn changed since the last test of the link under the pointer.
    pub(crate) links_stale: std::cell::Cell<bool>,
    pub(crate) pressed_frame: Option<u64>,
    pub(crate) mouse_down_frame: Option<u64>,
    /// The frame and the place each secondary button went down on.
    pub(crate) secondary_presses: [Option<(u64, Point)>; SecondaryButton::COUNT],
    /// The left button went down on no frame and on no link, and is still down.
    pub(crate) left_press_on_world: bool,
    pub(super) last_button_click: Option<(u64, iced::advanced::mouse::Click)>,
    /// Position where mouse button was pressed (for drag threshold detection).
    pub(crate) mouse_down_pos: Option<Point>,
    pub(super) slider_thumb_grab_offset: Option<f32>,
    /// True once drag threshold is exceeded for the current press.
    pub(crate) drag_button: Option<&'static str>,
    pub(crate) scroll_offset: f32,
    /// Canvas size in game layout coordinates.
    pub(crate) screen_size: std::cell::Cell<Size>,
    fixed_display_size: Option<Size>,
    pub(super) simulator_controls_visible: bool,
    /// True after startup events, deferred settling and cleanup have completed.
    pub(crate) gui_startup_complete: std::cell::Cell<bool>,
    /// Essential startup callbacks have returned; settling may still be pending.
    pub(super) gui_initialization_complete: std::cell::Cell<bool>,
    /// First real draw bounds; recording them must not execute Lua.
    first_canvas_size: std::cell::Cell<Option<Size>>,
    pub(super) initial_window_size_pending: bool,
    gui_startup_progress: Option<GuiStartupProgress>,
    pub(crate) debug_rx: Option<mpsc::Receiver<debug_server::Command>>,
    pub(crate) pending_screenshot: Option<oneshot::Sender<Result<ScreenshotData, String>>>,
    pub(crate) lua_rx: Option<std::sync::mpsc::Receiver<lua_server::LuaCommand>>,
    /// Draw red debug borders around all frames when true.
    pub(crate) debug_borders: bool,
    /// Draw green anchor points on all frames when true.
    pub(crate) debug_anchors: bool,
    /// Cached merged quad batch (all strata combined), used by draw().
    pub(crate) cached_quads: RefCell<Option<(Size, std::sync::Arc<crate::render::QuadBatch>)>>,
    /// Per-strata cached quad batches. Index = FrameStrata::as_index().
    pub(crate) cached_strata_quads: RefCell<
        [Option<std::sync::Arc<crate::render::QuadBatch>>; wow_ui_sim::widget::FrameStrata::COUNT],
    >,
    /// Per-strata per-frame quad snapshots for incremental strata rebuild.
    pub(crate) cached_frame_snapshots: RefCell<
        [Option<std::collections::HashMap<u64, crate::render::FrameQuadSnapshot>>;
            wow_ui_sim::widget::FrameStrata::COUNT],
    >,
    /// Dirty frame IDs from the last timer tick. `None` means full rebuild needed.
    pub(crate) pending_dirty_ids: RefCell<Option<rustc_hash::FxHashSet<u64>>>,
    /// Cooldown widgets that were visually active on the previous timer tick.
    pub(crate) previous_active_cooldowns: RefCell<ActiveCooldownSteps>,
    /// Spatial grid for fast hit testing (rebuilt when layout changes).
    pub(crate) cached_hittable: RefCell<Option<super::hit_grid::HitGrid>>,
    /// Per-strata dirty bitmask — bit `i` means strata index `i` needs re-emit.
    pub(crate) strata_dirty: std::cell::Cell<u16>,
    /// True when texture loading was capped and more textures are pending.
    pub(crate) textures_pending: std::cell::Cell<bool>,
    pub(crate) system_pointer: super::system_pointer::SystemPointer,
    /// Persistent queue of normalized pending texture paths (draw/tick shared).
    pub(crate) pending_texture_path_queue: RefCell<VecDeque<String>>,
    /// Membership set for `pending_texture_path_queue`.
    pub(crate) pending_texture_path_set: RefCell<FxHashSet<String>>,
    /// Per-strata pending requests keyed by normalized texture path.
    pub(crate) strata_pending_texture_requests: RefCell<
        [FxHashMap<String, Vec<crate::render::TextureRequest>>;
            wow_ui_sim::widget::FrameStrata::COUNT],
    >,
    /// Aggregated pending requests keyed by normalized texture path.
    pub(crate) pending_texture_requests_by_path:
        RefCell<FxHashMap<String, Vec<crate::render::TextureRequest>>>,
    /// Paths known-ready in GPU atlas from prior successful request handles.
    pub(crate) ready_texture_path_cache: RefCell<FxHashSet<String>>,
    /// Strata rebuilt or reset since an idle-tick texture warmup last found all
    /// their requests CPU-cached. CPU texture caches never evict, so only these
    /// strata can hold paths that still need a warmup check.
    pub(crate) texture_warmup_unsettled_strata: std::cell::Cell<u16>,
    /// Most recent main-thread phase that can block event handling.
    pub(crate) main_thread_phase: RefCell<(&'static str, std::time::Instant)>,
    /// Count of stale timer ticks dropped since the last key log.
    pub(crate) dropped_stale_timer_ticks: std::cell::Cell<u32>,
    /// When the last non-dropped timer tick was processed. Guarantees tick
    /// forward progress: under sustained main-thread saturation every tick
    /// arrives stale, and dropping all of them starves OnUpdate / C_Timer
    /// processing entirely.
    pub(crate) last_timer_tick_processed: std::cell::Cell<std::time::Instant>,
    /// Oldest age among dropped stale timer ticks since the last key log.
    pub(crate) oldest_dropped_timer_tick_age: std::cell::Cell<std::time::Duration>,
    /// FPS counter: frame count since last update (interior mutability for draw()).
    pub(crate) frame_count: std::cell::Cell<u32>,
    /// Total draw time accumulated since the last metrics refresh.
    pub(crate) draw_time_accum_ms: std::cell::Cell<f32>,
    /// Total timer tick time accumulated since the last metrics refresh.
    pub(crate) tick_time_accum_ms: std::cell::Cell<f32>,
    /// Count of timer ticks accumulated since the last metrics refresh.
    pub(crate) tick_count: std::cell::Cell<u32>,
    /// FPS counter: last FPS calculation time.
    pub(crate) fps_last_time: std::time::Instant,
    /// Current FPS value.
    pub(crate) fps: f32,
    /// Main-thread CPU time at `fps_last_time`, when the platform reports it.
    pub(crate) fps_last_main_thread_cpu: Option<std::time::Duration>,
    /// Title-bar frame metrics from the last one-second sample window.
    pub(crate) display_metrics: super::update::DisplayMetrics,
    /// Current mouse position in canvas coordinates.
    pub(crate) mouse_position: Option<Point>,
    /// Currently inspected frame ID.
    pub(crate) inspected_frame: Option<u64>,
    /// Whether the inspector panel is visible.
    pub(crate) inspector_visible: bool,
    /// Position of the inspector panel.
    pub(crate) inspector_position: Point,
    /// Inspector panel state (editable fields).
    pub(crate) inspector_state: InspectorState,
    /// Whether the frames panel is collapsed.
    pub(crate) frames_panel_collapsed: bool,
    /// Last time OnUpdate handlers were fired (for elapsed calculation).
    pub(crate) last_on_update_time: std::time::Instant,
    /// SavedVariables manager for persisting addon data on exit.
    pub(crate) saved_vars: Option<SavedVariablesManager>,
    /// Lua code to execute after first frame (from --exec-lua). Bool is
    /// `true` when `--exec-lua-secure` was passed (run under secureenv).
    pub(crate) pending_exec_lua: Option<(String, bool)>,
    /// Currently selected XP bar level label.
    pub(crate) selected_xp_level: String,
    /// Currently selected party size label.
    pub(crate) selected_party_size: String,
    /// Last time party health was ticked (random walk every 2 seconds).
    pub(crate) last_party_health_tick: std::time::Instant,
    /// Currently selected player class name (for picker display).
    pub(crate) selected_class: String,
    /// Currently selected player race name (for picker display).
    pub(crate) selected_race: String,
    /// Currently selected rot damage level label.
    pub(crate) selected_rot_level: String,
    /// Whether the options modal is visible.
    pub(crate) options_modal_visible: bool,
    /// Movement state toggles (mirrors SimState.movement for UI display).
    pub(crate) movement: wow_ui_sim::config::MovementConfig,
}

pub(crate) struct AppInit {
    pub(crate) env: Rc<RefCell<WowLuaEnv>>,
    pub(crate) log_messages: Vec<String>,
    pub(crate) texture_manager: Rc<RefCell<TextureManager>>,
    pub(crate) font_system: Rc<RefCell<WowFontSystem>>,
    pub(crate) glyph_atlas: Rc<RefCell<GlyphAtlas>>,
    pub(crate) cmd_rx: mpsc::Receiver<debug_server::Command>,
    pub(crate) lua_rx: std::sync::mpsc::Receiver<lua_server::LuaCommand>,
    pub(crate) debug_borders: bool,
    pub(crate) debug_anchors: bool,
    pub(crate) saved_vars: Option<SavedVariablesManager>,
    pub(crate) config: wow_ui_sim::config::SimConfig,
}

impl AppInitialSelections {
    fn from_state_and_config(
        state: &wow_ui_sim::lua_api::SimState,
        config: &wow_ui_sim::config::SimConfig,
    ) -> Self {
        use wow_ui_sim::lua_api::state::{CLASS_LABELS, RACE_DATA};
        Self {
            xp_level: config.xp_level.clone(),
            party_size: config.party_size.to_string(),
            class: CLASS_LABELS
                .get((state.player.class_index - 1).max(0) as usize)
                .unwrap_or(&CLASS_LABELS[0])
                .to_string(),
            race: RACE_DATA
                .get(state.player.race_index)
                .unwrap_or(&RACE_DATA[0])
                .0
                .to_string(),
            rot_level: config.rot_damage_level.clone(),
            movement: config.movement.clone(),
        }
    }
}

macro_rules! app_from_initial_state {
    ($init:ident, $selections:ident, $now:ident, $initial_screen_size:ident) => {
        App {
            completion: UiCompletion::default(),
            env: $init.env,
            log_messages: $init.log_messages,
            command_input: String::new(),
            texture_manager: $init.texture_manager,
            font_system: $init.font_system,
            glyph_atlas: $init.glyph_atlas,
            hovered_frame: None,
            hovered_link: None,
            pressed_links: [None; SecondaryButton::COUNT + 1],
            html_layout: Default::default(),
            links_stale: std::cell::Cell::new(false),
            pressed_frame: None,
            mouse_down_frame: None,
            secondary_presses: [None; SecondaryButton::COUNT],
            left_press_on_world: false,
            last_button_click: None,
            mouse_down_pos: None,
            slider_thumb_grab_offset: None,
            drag_button: None,
            scroll_offset: 0.0,
            screen_size: std::cell::Cell::new($initial_screen_size),
            fixed_display_size: None,
            simulator_controls_visible: false,
            gui_startup_complete: std::cell::Cell::new(false),
            gui_initialization_complete: std::cell::Cell::new(false),
            first_canvas_size: std::cell::Cell::new(None),
            initial_window_size_pending: false,
            gui_startup_progress: None,
            debug_rx: Some($init.cmd_rx),
            pending_screenshot: None,
            lua_rx: Some($init.lua_rx),
            debug_borders: $init.debug_borders,
            debug_anchors: $init.debug_anchors,
            cached_quads: RefCell::new(None),
            cached_strata_quads: RefCell::new(std::array::from_fn(|_| None)),
            cached_frame_snapshots: RefCell::new(std::array::from_fn(|_| None)),
            pending_dirty_ids: RefCell::new(None),
            previous_active_cooldowns: RefCell::new(FxHashMap::default()),
            cached_hittable: RefCell::new(None),
            strata_dirty: std::cell::Cell::new(
                (1u16 << wow_ui_sim::widget::FrameStrata::COUNT) - 1,
            ),
            textures_pending: std::cell::Cell::new(false),
            system_pointer: super::system_pointer::SystemPointer::new(),
            pending_texture_path_queue: RefCell::new(VecDeque::new()),
            pending_texture_path_set: RefCell::new(FxHashSet::default()),
            strata_pending_texture_requests: RefCell::new(std::array::from_fn(|_| {
                FxHashMap::default()
            })),
            pending_texture_requests_by_path: RefCell::new(FxHashMap::default()),
            ready_texture_path_cache: RefCell::new(FxHashSet::default()),
            texture_warmup_unsettled_strata: std::cell::Cell::new(ALL_STRATA_MASK),
            main_thread_phase: RefCell::new(("boot", $now)),
            dropped_stale_timer_ticks: std::cell::Cell::new(0),
            last_timer_tick_processed: std::cell::Cell::new($now),
            oldest_dropped_timer_tick_age: std::cell::Cell::new(std::time::Duration::ZERO),
            frame_count: std::cell::Cell::new(0),
            draw_time_accum_ms: std::cell::Cell::new(0.0),
            tick_time_accum_ms: std::cell::Cell::new(0.0),
            tick_count: std::cell::Cell::new(0),
            fps_last_time: $now,
            fps: 0.0,
            fps_last_main_thread_cpu: super::cpu_time::thread_cpu_time(),
            display_metrics: super::update::DisplayMetrics::default(),
            mouse_position: None,
            inspected_frame: None,
            inspector_visible: false,
            inspector_position: Point::new(100.0, 100.0),
            inspector_state: InspectorState::default(),
            frames_panel_collapsed: true,
            last_on_update_time: $now,
            saved_vars: $init.saved_vars,
            pending_exec_lua: INIT_EXEC_LUA.with(|cell| cell.borrow_mut().take()),
            selected_xp_level: $selections.xp_level,
            selected_party_size: $selections.party_size,
            last_party_health_tick: $now,
            selected_class: $selections.class,
            selected_race: $selections.race,
            selected_rot_level: $selections.rot_level,
            options_modal_visible: false,
            movement: $selections.movement,
        }
    };
}

impl App {
    pub fn title(state: &Self) -> String {
        if state.has_fixed_display_size() {
            "WoW UI Simulator | Ctrl+Shift+F11 for controls".to_string()
        } else {
            "WoW UI Simulator".to_string()
        }
    }

    pub fn boot() -> (Self, Task<Message>) {
        Self::boot_with_window_size(None)
    }

    pub(super) fn boot_with_window_size(window_size: Option<(u32, u32)>) -> (Self, Task<Message>) {
        let (env_rc, saved_vars) = Self::take_init_params();
        let session_wtf_path = env_rc.borrow().state().borrow().session_wtf_path.clone();
        let config = wow_ui_sim::config::SimConfig::load_from_session_wtf(&session_wtf_path);
        Self::apply_config_to_state(&env_rc, &config);

        let log_messages = Vec::new();

        let raster_scale = window_size.map_or(1.0, |(_, height)| {
            height as f32 / wow_ui_sim::lua_api::UI_REFERENCE_HEIGHT
        });
        let (texture_manager, font_system, glyph_atlas) =
            Self::init_rendering(&env_rc, raster_scale);
        let (cmd_rx, lua_rx) = Self::init_servers();
        let (debug_borders, debug_anchors) = Self::resolve_debug_flags();

        let mut app = Self::build_app(AppInit {
            env: env_rc,
            log_messages,
            texture_manager,
            font_system,
            glyph_atlas,
            cmd_rx,
            lua_rx,
            debug_borders,
            debug_anchors,
            saved_vars,
            config,
        });
        if let Some(completion) = INIT_COMPLETION.with(|cell| cell.borrow_mut().take()) {
            app.completion = completion;
        }

        let window_scale = window::oldest()
            .and_then(window::scale_factor)
            .map(Message::WindowScale);
        let Some((width, height)) = window_size else {
            return (app, window_scale);
        };
        app.fixed_display_size = Some(Size::new(width as f32, height as f32));
        app.initial_window_size_pending = true;

        // Iced runs boot tasks after opening the window. Its actual monitor DPI
        // is then available, and the window can be sized before making it visible.
        let resize = window::oldest()
            .and_then(move |id| {
                window::scale_factor(id).then(move |scale| {
                    let logical_size = Size::new(width as f32 / scale, height as f32 / scale);
                    window::resize(id, logical_size)
                        .chain(window::set_mode(id, window::Mode::Windowed))
                })
            })
            .chain(Task::done(Message::InitialWindowSized));
        (app, Task::batch([window_scale, resize]))
    }

    /// Construct the App struct from initialized components.
    pub(crate) fn build_app(init: AppInit) -> Self {
        {
            let env = init.env.borrow();
            env.set_screenshot_host();
            let mut state = env.state().borrow_mut();
            state.addon_base_paths = init.texture_manager.borrow().source_roots().to_vec();
            state.texture_manager = init.texture_manager.clone();
        }
        let now = std::time::Instant::now();
        let selections = {
            let env = init.env.borrow();
            let state = env.state().borrow();
            AppInitialSelections::from_state_and_config(&state, &init.config)
        };
        let initial_screen_size = current_env_screen_size(&init.env);
        app_from_initial_state!(init, selections, now, initial_screen_size)
    }

    pub(super) fn service_pending_reload(&mut self) {
        if self.exit_requested() {
            return;
        }
        let result = self
            .env
            .borrow_mut()
            .service_ui_transition(&mut self.saved_vars);
        match result {
            Ok(false) => return,
            Ok(true) => self.reset_reloaded_ui(),
            Err(error) => {
                let message = format!("UI transition failed: {error}");
                wow_ui_sim::logging::eprintln_elapsed(&message);
                self.log_messages.push(message);
                if !self.env.borrow().is_ui_environment_usable() {
                    self.reset_reloaded_ui();
                }
                return;
            }
        }
        self.log_messages
            .push("UI environment rebuilt.".to_string());
    }

    fn reset_reloaded_ui(&mut self) {
        self.env.borrow().set_screenshot_host();
        self.clear_frame_input();
        self.clear_render_caches();
        self.clear_pending_textures();
        self.gui_startup_complete.set(false);
        self.gui_initialization_complete.set(false);
        self.gui_startup_progress = None;
        self.first_canvas_size.set(Some(self.screen_size.get()));
        self.last_on_update_time = std::time::Instant::now();
        self.mark_all_strata_dirty();
    }

    fn clear_frame_input(&mut self) {
        self.hovered_frame = None;
        self.hovered_link = None;
        self.pressed_links = [None; SecondaryButton::COUNT + 1];
        self.pressed_frame = None;
        self.mouse_down_frame = None;
        self.secondary_presses = [None; SecondaryButton::COUNT];
        self.left_press_on_world = false;
        self.last_button_click = None;
        self.mouse_down_pos = None;
        self.slider_thumb_grab_offset = None;
        self.drag_button = None;
        self.mouse_position = None;
        self.inspected_frame = None;
        self.inspector_visible = false;
        self.inspector_state = InspectorState::default();
    }

    fn clear_render_caches(&mut self) {
        *self.cached_quads.borrow_mut() = None;
        *self.cached_strata_quads.borrow_mut() = std::array::from_fn(|_| None);
        *self.cached_frame_snapshots.borrow_mut() = std::array::from_fn(|_| None);
        *self.pending_dirty_ids.borrow_mut() = None;
        self.previous_active_cooldowns.borrow_mut().clear();
        *self.cached_hittable.borrow_mut() = None;
    }

    fn clear_pending_textures(&mut self) {
        self.pending_texture_path_queue.borrow_mut().clear();
        self.pending_texture_path_set.borrow_mut().clear();
        *self.strata_pending_texture_requests.borrow_mut() =
            std::array::from_fn(|_| FxHashMap::default());
        self.pending_texture_requests_by_path.borrow_mut().clear();
        self.ready_texture_path_cache.borrow_mut().clear();
        self.texture_warmup_unsettled_strata.set(ALL_STRATA_MASK);
        self.textures_pending.set(false);
    }

    /// Apply GUI preferences without replacing the player resolved at startup.
    fn apply_config_to_state(
        env_rc: &Rc<RefCell<WowLuaEnv>>,
        config: &wow_ui_sim::config::SimConfig,
    ) {
        use wow_ui_sim::lua_api::state::ROT_DAMAGE_LEVELS;
        let env = env_rc.borrow();
        let mut state = env.state().borrow_mut();
        state.rot_damage_level = ROT_DAMAGE_LEVELS
            .iter()
            .position(|(l, _)| *l == config.rot_damage_level)
            .unwrap_or(0);
        state.player.movement = wow_ui_sim::lua_api::state::MovementState {
            moving: config.movement.moving,
            manual_moving: config.movement.moving,
            mounted: config.movement.mounted,
            flying: config.movement.flying,
            falling: config.movement.falling,
            swimming: config.movement.swimming,
            ..Default::default()
        };
        wow_ui_sim::startup::resize_party_state(&mut state, usize::from(config.party_size.min(4)));
    }

    pub(super) fn fixed_display_size(&self) -> Option<Size> {
        self.fixed_display_size
    }

    pub(super) fn has_fixed_display_size(&self) -> bool {
        self.fixed_display_size.is_some()
    }

    pub(super) fn fixed_canvas_size(&self) -> Option<Size> {
        self.fixed_display_size.map(|_| self.screen_size.get())
    }

    /// Record draw bounds only. Startup and resize callbacks run on the update path.
    pub(crate) fn record_canvas_size(&self, size: Size) {
        if !self.has_fixed_display_size() {
            self.screen_size.set(size);
        }
        if !self.initial_window_size_pending && self.first_canvas_size.get().is_none() {
            self.first_canvas_size.set(Some(size));
        }
    }

    pub(super) fn advance_gui_startup(&mut self) {
        if self.gui_startup_progress.is_none() {
            let Some(size) = self.first_canvas_size.get() else {
                return;
            };
            self.begin_gui_startup(size);
            if self.exit_requested() || !self.env.borrow().is_ui_environment_usable() {
                return;
            }
            self.gui_startup_progress = Some(GuiStartupProgress::new());
        }
        let finished = {
            let progress = self.gui_startup_progress.as_mut().unwrap();
            let env = self.env.borrow();
            progress.advance(&env)
        };
        if finished && !self.exit_requested() {
            self.finish_gui_startup();
            self.gui_startup_progress = None;
        }
    }

    fn begin_gui_startup(&self, size: Size) {
        if let Some(display) = self.fixed_display_size {
            self.env
                .borrow()
                .set_display_size(display.width, display.height)
                .expect("initial window dimensions must have been validated");
            self.screen_size.set(current_env_screen_size(&self.env));
        } else {
            self.env.borrow().set_screen_size(size.width, size.height);
        }
        let first_error = self.env.borrow().state().borrow().lua_error_records.len();
        fire_startup_events(&self.env);
        let env = self.env.borrow();
        env.record_addon_initialization_errors_since(first_error);
        self.gui_initialization_complete.set(true);
        if self.exit_requested() || !env.is_ui_environment_usable() {
            return;
        }
        wow_ui_sim::startup::settle_startup_animation_groups(&env);
    }

    fn finish_gui_startup(&mut self) {
        {
            let env = self.env.borrow();
            let mut state = env.state().borrow_mut();
            state.widgets.rebuild_anchor_index();
            state.initialize_render_state();
            state.ensure_layout_rects();
        }
        self.preload_visible_textures();
        self.preload_initial_texture_requests();
        self.last_on_update_time = std::time::Instant::now();
        self.gui_startup_complete.set(true);
    }

    fn take_init_params() -> (Rc<RefCell<WowLuaEnv>>, Option<SavedVariablesManager>) {
        let env = INIT_ENV
            .with(|cell| cell.borrow_mut().take())
            .expect("WowLuaEnv not initialized");
        let saved_vars = INIT_SAVED_VARS.with(|cell| cell.borrow_mut().take());
        (Rc::new(RefCell::new(env)), saved_vars)
    }

    /// Create texture manager, font system, and glyph atlas.
    fn init_rendering(env_rc: &Rc<RefCell<WowLuaEnv>>, raster_scale: f32) -> RenderResources {
        let texture_manager = {
            let env = env_rc.borrow();
            env.state().borrow().texture_manager()
        };
        let mut tex_mgr = texture_manager.borrow_mut();
        if Self::eager_startup_texture_preloads_enabled() {
            let class_index = env_rc.borrow().state().borrow().player.class_index;
            let class_name = wow_ui_sim::lua_api::state::CLASS_LABELS
                .get((class_index - 1).max(0) as usize)
                .copied()
                .unwrap_or("Warrior");
            let is_glue_screen = {
                let env = env_rc.borrow();
                env.state().borrow().screen_kind.is_glue()
            };
            tex_mgr.preload_talent_textures(class_index);
            tex_mgr.preload_talent_panel_textures(class_name);
            if !is_glue_screen {
                let env = env_rc.borrow();
                let book = player_catalogue(&env.state().borrow());
                Self::preload_non_glue_textures(&mut tex_mgr, book);
            }
        }
        drop(tex_mgr);
        let font_system = Rc::new(RefCell::new(WowFontSystem::new()));
        env_rc.borrow().set_font_system(Rc::clone(&font_system));
        let glyph_atlas = Rc::new(RefCell::new(GlyphAtlas::with_raster_scale(raster_scale)));
        (texture_manager, font_system, glyph_atlas)
    }

    fn preload_non_glue_textures(tex_mgr: &mut TextureManager, book: &[SkillLineData]) {
        tex_mgr.preload_game_hud_textures();
        tex_mgr.preload_playerspells_runtime_textures();
        tex_mgr.preload_spellbook_icons(book);
    }

    fn eager_startup_texture_preloads_enabled() -> bool {
        std::env::var_os("WOW_SIM_EAGER_STARTUP_TEXTURES").is_some()
    }

    /// Start debug server and Lua REPL server.
    fn init_servers() -> (
        mpsc::Receiver<debug_server::Command>,
        std::sync::mpsc::Receiver<lua_server::LuaCommand>,
    ) {
        let (cmd_rx, _guard) = debug_server::init();
        #[cfg(target_os = "linux")]
        std::mem::forget(_guard);
        #[cfg(not(target_os = "linux"))]
        let _ = _guard;

        let lua_rx = lua_server::init();
        (cmd_rx, lua_rx)
    }

    /// Resolve debug border/anchor flags from CLI and env vars.
    fn resolve_debug_flags() -> (bool, bool) {
        let init_debug = INIT_DEBUG
            .with(|cell| cell.borrow_mut().take())
            .unwrap_or_default();
        let debug_elements = std::env::var("WOW_SIM_DEBUG_ELEMENTS").is_ok();
        let debug_borders =
            init_debug.borders || debug_elements || std::env::var("WOW_SIM_DEBUG_BORDERS").is_ok();
        let debug_anchors =
            init_debug.anchors || debug_elements || std::env::var("WOW_SIM_DEBUG_ANCHORS").is_ok();

        if debug_borders || debug_anchors {
            eprintln!(
                "[wow-sim] Debug mode: borders={} anchors={}",
                debug_borders, debug_anchors
            );
        }
        (debug_borders, debug_anchors)
    }

    pub(crate) fn set_main_thread_phase(&self, phase: &'static str) {
        wow_ui_sim::logging::set_blocking_phase(phase);
        *self.main_thread_phase.borrow_mut() = (phase, std::time::Instant::now());
    }
}

fn current_env_screen_size(env: &Rc<RefCell<WowLuaEnv>>) -> Size {
    let env = env.borrow();
    let state = env.state().borrow();
    Size::new(state.screen_width, state.screen_height)
}

pub(crate) const ALL_STRATA_MASK: u16 = (1 << wow_ui_sim::widget::FrameStrata::COUNT) - 1;

impl App {
    /// Mark specific strata as dirty (need quad re-emit + GPU re-upload).
    pub(crate) fn mark_strata_dirty(&self, mask: u16) {
        self.strata_dirty.set(self.strata_dirty.get() | mask);
        if mask != 0 {
            self.links_stale.set(true);
        }
    }

    /// Mark ALL strata as dirty (full rebuild).
    /// Also clears per-frame snapshot caches so the next rebuild is non-incremental.
    pub(crate) fn mark_all_strata_dirty(&self) {
        self.strata_dirty.set(ALL_STRATA_MASK);
        self.links_stale.set(true);
        *self.cached_frame_snapshots.borrow_mut() = std::array::from_fn(|_| None);
        *self.pending_dirty_ids.borrow_mut() = None;
    }

    pub(crate) fn mark_active_cooldown_widgets_dirty(&self) {
        let env = self.env.borrow();
        let state = env.state().borrow();
        let active = active_cooldown_steps(&state);
        let mut previous = self.previous_active_cooldowns.borrow_mut();
        for id in active.keys().chain(previous.keys()) {
            let same_step = matches!(
                (active.get(id), previous.get(id)),
                (Some(Some(step)), Some(Some(drawn))) if step == drawn
            );
            if !same_step {
                state.widgets.mark_visual_dirty(*id);
            }
        }
        *previous = active;
    }

    /// Determine how often the timer subscription should tick.
    ///
    /// Returns `Some(interval)` when periodic work is needed (animations,
    /// casting, pending C_Timers, edit box events, rot damage), or `None` when fully idle
    /// (only user input triggers redraws).
    ///
    /// OnUpdate handlers cause a 1-second tick when any frames have them
    /// registered (e.g., buff duration countdown text).
    pub(crate) fn compute_tick_interval(&self) -> Option<std::time::Duration> {
        if self.first_canvas_size.get().is_some() && !self.gui_startup_complete.get() {
            return Some(FRAME_INTERVAL);
        }
        let env = self.env.borrow();
        // A timer due within the smallest bucket already asks for the
        // fastest tick, and no fast-tick condition can ask for more; skip
        // the animation and cooldown scans. Blizzard's SmoothStatusBar keeps
        // a 0-interval ticker pending for the whole session.
        let timer_delay = env.next_timer_delay();
        let timer_wants_frame_rate =
            timer_delay.is_some_and(|delay| stable_timer_interval(delay) == FRAME_INTERVAL);
        if timer_wants_frame_rate && fast_tick_interval() == FRAME_INTERVAL {
            return Some(FRAME_INTERVAL);
        }
        let state = env.state().borrow();

        // Fast tick: playing visual animations, active cast, or dirty quads.
        let animation_wake = next_animation_wake(&state);
        let has_animations = animation_wake == Some(std::time::Duration::ZERO);
        let has_casting = state.casting.is_some();
        let has_cooldowns = has_active_cooldowns(&state);
        let is_glue_screen = state.screen_kind.is_glue();
        if has_animations
            || has_casting
            || has_cooldowns
            || state.widgets.has_editbox_event()
            || self.strata_dirty.get() != 0
            || self.textures_pending.get()
        {
            return Some(fast_tick_interval());
        }
        drop(state);

        // Timer tick: wake up when next C_Timer fires or an unseen animation
        // reaches a loop/finish boundary (at most one tick per 60 Hz frame)
        let wake_delay = [timer_delay, animation_wake].into_iter().flatten().min();
        if let Some(delay) = wake_delay {
            return Some(stable_timer_interval(delay));
        }
        drop(env);

        // Slow heartbeat: rot damage needs 2s ticks
        if self.selected_rot_level != "Off" {
            return Some(std::time::Duration::from_secs(2));
        }

        // Glue screens rely on interactive OnUpdate handlers for character
        // rotation and similar motion even when nothing else is animating.
        if is_glue_screen {
            return Some(std::time::Duration::from_millis(33));
        }

        // Idle heartbeat: fire OnUpdate handlers at 1s intervals even when
        // nothing else is active (e.g., buff duration countdown text).
        Some(std::time::Duration::from_secs(1))
    }
}

/// Quantize a pending-timer delay into one of a few fixed tick intervals.
///
/// iced keys `time::every` subscription identity by the interval value, and
/// the subscription set is re-evaluated after every `update()`. Returning the
/// raw remaining time produces a different interval on each update, which
/// tears down and recreates the tick stream — resetting its first-fire delay
/// — every time any message arrives. Under continuous input (mouse movement,
/// IPC commands) the stream is recreated before it ever fires and timer
/// ticks starve completely: pending `C_Timer.After` chains stall, the
/// FPS display freezes at its last value, and anything waiting on a timer
/// (e.g. CoreBehaviorProbe's blocker cleanup) never runs. Fixed buckets keep
/// the interval — and therefore the subscription — stable while a timer's
/// remaining time shrinks; the stream is recreated at most once per bucket
/// boundary, and each bucket interval is at most the remaining time, so
/// timers still fire within one tick of their deadline.
pub(crate) fn stable_timer_interval(delay: std::time::Duration) -> std::time::Duration {
    const BUCKETS_MS: &[u64] = &[1000, 250, 50];
    let delay_ms = delay.as_millis().min(u128::from(u64::MAX)) as u64;
    BUCKETS_MS
        .iter()
        .copied()
        .find(|&bucket| delay_ms >= bucket)
        .map_or(FRAME_INTERVAL, std::time::Duration::from_millis)
}

fn fast_tick_interval() -> std::time::Duration {
    static FAST_TICK: std::sync::OnceLock<std::time::Duration> = std::sync::OnceLock::new();
    *FAST_TICK.get_or_init(|| {
        std::env::var("WOW_SIM_TICK_MS")
            .ok()
            .as_deref()
            .and_then(parse_fast_tick_ms)
            .map_or(FRAME_INTERVAL, std::time::Duration::from_millis)
    })
}

fn parse_fast_tick_ms(value: &str) -> Option<u64> {
    let tick_ms = value.trim().parse::<u64>().ok()?;
    (tick_ms > 0).then_some(tick_ms)
}

/// Delay until a playing animation next needs a tick: zero when one is
/// visible or has an OnUpdate handler, otherwise the nearest script, loop or
/// finish of unseen ones (timer-only groups or ones under a hidden or
/// transparent parent). A paused group that does not move only runs its own
/// OnUpdate handler.
fn next_animation_wake(state: &wow_ui_sim::lua_api::SimState) -> Option<std::time::Duration> {
    let mut groups_with_on_update: Option<rustc_hash::FxHashSet<u64>> = None;
    state
        .active_animation_groups
        .iter()
        .filter_map(|&group_id| Some((group_id, state.animation_groups.get(&group_id)?)))
        .filter(|(_, g)| g.is_active() && g.has_visual_effects())
        .filter_map(|(group_id, g)| {
            if g.paused && !g.advances() {
                return has_own_on_update(state, g).then_some(std::time::Duration::ZERO);
            }
            let draws_nothing = g.is_timer_only()
                || !state.widgets.is_ancestor_visible(g.owner_frame_id)
                || is_hidden_by_parent_alpha(&state.widgets, g);
            let is_unseen = draws_nothing
                && !groups_with_on_update
                    .get_or_insert_with(|| animation_groups_with_on_update(state))
                    .contains(&group_id);
            if is_unseen {
                g.time_to_next_script()
            } else {
                Some(std::time::Duration::ZERO)
            }
        })
        .min()
}

fn has_own_on_update(
    state: &wow_ui_sim::lua_api::SimState,
    group: &wow_ui_sim::lua_api::animation::AnimGroupState,
) -> bool {
    group
        .frame_id
        .is_some_and(|frame_id| state.on_update_animations.contains(&frame_id))
}

/// Groups whose own frame or one of whose animations has an OnUpdate
/// handler: those run every tick, so the group needs frame-rate ticks even
/// when nothing it animates can show.
fn animation_groups_with_on_update(
    state: &wow_ui_sim::lua_api::SimState,
) -> rustc_hash::FxHashSet<u64> {
    state
        .on_update_animations
        .iter()
        .filter_map(|frame_id| {
            state
                .anim_frame_to_group
                .get(frame_id)
                .copied()
                .or_else(|| state.anim_frame_to_anim.get(frame_id).map(|&(id, _)| id))
        })
        .collect()
}

/// True when nothing the group animates can show: the owner's parent has
/// effective alpha 0 and no animated frame escapes it via ignoreParentAlpha.
fn is_hidden_by_parent_alpha(
    widgets: &wow_ui_sim::widget::WidgetRegistry,
    group: &wow_ui_sim::lua_api::animation::AnimGroupState,
) -> bool {
    let targets_owner_only = group.animations.iter().all(|animation| {
        matches!(
            animation.target,
            wow_ui_sim::lua_api::animation::AnimationTarget::Owner
        )
    });
    let Some(owner) = widgets.get(group.owner_frame_id) else {
        return false;
    };
    let parent_alpha = owner
        .parent_id
        .and_then(|parent_id| widgets.get(parent_id))
        .map(|parent| parent.effective_alpha);
    let parent_is_transparent = parent_alpha.is_some_and(|alpha| alpha <= 0.0);
    targets_owner_only && parent_is_transparent && !subtree_ignores_parent_alpha(widgets, owner)
}

fn subtree_ignores_parent_alpha(
    widgets: &wow_ui_sim::widget::WidgetRegistry,
    frame: &wow_ui_sim::widget::Frame,
) -> bool {
    frame.ignore_parent_alpha
        || frame
            .children
            .iter()
            .filter_map(|&child_id| widgets.get(child_id))
            .any(|child| subtree_ignores_parent_alpha(widgets, child))
}

/// Check if any GCD, spell, or visible Cooldown widgets are still active.
fn has_active_cooldowns(state: &wow_ui_sim::lua_api::SimState) -> bool {
    let now = state.clock_elapsed().as_secs_f64();
    if let Some((start, dur)) = state.gcd {
        if now < start + dur {
            return true;
        }
    }
    if state
        .spell_cooldowns
        .values()
        .any(|cd| now < cd.start + cd.duration)
    {
        return true;
    }
    has_active_cooldown_widget(state, now)
}

pub(super) fn active_cooldown_widget_ids(state: &wow_ui_sim::lua_api::SimState) -> Vec<u64> {
    let now = state.clock_elapsed().as_secs_f64();
    state
        .widgets
        .cooldown_ids()
        .filter(|&id| is_visible_active_cooldown_widget(state, id, now))
        .collect()
}

/// Whether a cooldown needs the fast tick. Unix mode moves once per second,
/// so the idle heartbeat is enough for it.
fn has_active_cooldown_widget(state: &wow_ui_sim::lua_api::SimState, now: f64) -> bool {
    state.widgets.cooldown_ids().any(|id| {
        is_visible_active_cooldown_widget(state, id, now)
            && !state.widgets.get(id).is_some_and(|f| f.cooldown_unix)
    })
}

fn active_cooldown_steps(state: &wow_ui_sim::lua_api::SimState) -> ActiveCooldownSteps {
    let now = state.clock_elapsed().as_secs_f64();
    let step = |id| {
        let frame = state.widgets.get(id).filter(|f| f.cooldown_unix)?;
        Some(frame.cooldown_elapsed_since_start(now).to_bits())
    };
    let ids = active_cooldown_widget_ids(state).into_iter();
    ids.map(|id| (id, step(id))).collect()
}

fn is_visible_active_cooldown_widget(
    state: &wow_ui_sim::lua_api::SimState,
    id: u64,
    now: f64,
) -> bool {
    state
        .widgets
        .get(id)
        .is_some_and(|frame| is_active_cooldown_widget(frame, now))
        && state.widgets.is_ancestor_visible(id)
}

fn is_active_cooldown_widget(frame: &Frame, now: f64) -> bool {
    // A bling ends with a hide, so it needs the next update soon.
    if frame.cooldown_bling_end.is_some() {
        return true;
    }
    matches!(frame.widget_type, WidgetType::Cooldown)
        && !frame.cooldown_paused
        && frame.cooldown_duration > 0.0
        && frame.cooldown_elapsed_since_start(now) < frame.cooldown_duration
}

impl App {
    pub(super) fn is_finishing(&self) -> bool {
        self.completion.borrow().is_some()
    }

    pub(super) fn exit_requested(&self) -> bool {
        self.is_finishing() || self.env.borrow().state().borrow().simulator_exit_requested
    }

    pub(super) fn complete_session(&mut self) {
        if self.is_finishing() {
            return;
        }
        if !self.gui_initialization_complete.get()
            && self.env.borrow().is_ui_environment_usable()
            && self
                .saved_vars
                .as_ref()
                .is_some_and(|manager| !manager.registered_addons().is_empty())
        {
            // The Edit Mode state does not depend on the addon startup.
            self.env.borrow().save_edit_mode_changes();
            self.record_completion(Err(
                "UI closed before startup initialization completed".into()
            ));
            return;
        }
        let result = self
            .env
            .borrow_mut()
            .finalize_session(&mut self.saved_vars)
            .map_err(|error| error.to_string());
        self.record_completion(result);
    }

    fn record_completion(&mut self, result: Result<(), String>) {
        match &result {
            Ok(()) => {
                wow_ui_sim::logging::eprintln_elapsed("[wow-sim] Session finalization succeeded")
            }
            Err(error) => wow_ui_sim::logging::eprintln_elapsed(&format!(
                "[wow-sim] Session finalization failed: {error}"
            )),
        }
        *self.completion.borrow_mut() = Some(result);
    }
}

#[cfg(test)]
#[path = "app_tests.rs"]
mod app_tests;

#[cfg(test)]
#[path = "app_session_tests.rs"]
mod app_session_tests;

#[cfg(test)]
#[path = "app_startup_proof_tests.rs"]
mod app_startup_proof_tests;
