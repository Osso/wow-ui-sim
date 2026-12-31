use super::*;
use crate::iced_app::app::AppInit;
use crate::iced_app::render;
use iced::Size;
use iced_runtime::Action;
use iced_runtime::futures::futures::StreamExt;
use iced_runtime::window::Action as WindowAction;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;
use tempfile::tempdir;
use tokio::sync::mpsc;
use wow_ui_sim::lua_api::state::CursorInfo;
use wow_ui_sim::render::{FrameQuadSnapshot, QuadBatch, TextureRequest};
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::texture::TextureManager;

const ALL_STRATA_DIRTY: u16 = 0x3ff;

fn build_test_app(screen_kind: ScreenKind) -> App {
    build_test_app_with_texture_manager(screen_kind, TextureManager::new())
}

fn build_test_app_with_texture_manager(
    screen_kind: ScreenKind,
    texture_manager: TextureManager,
) -> App {
    let env = Rc::new(RefCell::new(
        WowLuaEnv::new().expect("Failed to create Lua environment"),
    ));
    env.borrow().set_screen_mode(screen_kind);

    let texture_manager = Rc::new(RefCell::new(texture_manager));
    let font_system = Rc::new(RefCell::new(wow_ui_sim::render::WowFontSystem::new()));
    let glyph_atlas = Rc::new(RefCell::new(wow_ui_sim::render::GlyphAtlas::new()));
    let (_cmd_tx, cmd_rx) = mpsc::channel(1);
    let (_lua_tx, lua_rx) = std::sync::mpsc::channel();

    let app = App::build_app(AppInit {
        env,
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
    app.gui_startup_complete.set(true);
    app
}

fn build_test_app_with_addon_textures(screen_kind: ScreenKind, addons_path: &Path) -> App {
    build_test_app_with_texture_manager(
        screen_kind,
        TextureManager::new().with_addons_path(addons_path),
    )
}

fn addon_texture_path(name: &str) -> String {
    format!("Interface/AddOns/TestAddon/{name}")
}

fn write_addon_test_texture(addons_path: &Path, name: &str) {
    let texture_path = addons_path.join("TestAddon").join(format!("{name}.png"));
    if let Some(parent) = texture_path.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    let image = image::RgbaImage::from_pixel(4, 4, image::Rgba([0x44, 0x88, 0xcc, 0xff]));
    image.save(texture_path).unwrap();
}

#[test]
fn format_tick_stage_log_includes_nested_on_update_breakdown() {
    let log = format_tick_stage_log(
        &TickStageTimings {
            total: Duration::from_millis(100),
            exec_lua: Duration::from_millis(1),
            timers: Duration::from_millis(2),
            layout: Duration::from_millis(30),
            on_update: wow_ui_sim::lua_api::OnUpdateStageTimings {
                total: Duration::from_millis(40),
                dispatch_handlers: Duration::from_millis(10),
                animation_groups: Duration::from_millis(11),
                on_post_update: Duration::from_millis(12),
                finalize_metrics: Duration::from_millis(3),
                gc_step: Duration::from_millis(4),
            },
            party_health: Duration::from_millis(5),
            casting: Duration::from_millis(6),
            console: Duration::from_millis(7),
            mark_dirty: Duration::from_millis(8),
            preload: Duration::from_millis(9),
        },
        0x3,
        Some(4),
        true,
        42,
    );

    assert!(log.contains("total=100.000ms"));
    assert!(log.contains("layout=30.000"));
    assert!(log.contains("on_update=40.000"));
    assert!(log.contains("handlers=10.000"));
    assert!(log.contains("anim=11.000"));
    assert!(log.contains("post=12.000"));
    assert!(log.contains("metrics=3.000"));
    assert!(log.contains("gc=4.000"));
    assert!(log.contains("preload=9.000"));
    assert!(log.contains("dirty=0x3"));
    assert!(log.contains("ids=Some(4)"));
    assert!(log.contains("pending=true"));
    assert!(log.contains("ready=42"));
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
const GUI_HEARTBEAT_FIXTURE: &str = r#"
local hidden = CreateFrame('Frame', 'GuiHeartbeatHidden', UIParent)
hidden:SetSize(100, 100)
hidden:SetPoint('TOPLEFT', UIParent, 'TOPLEFT', 100, -100)
assert(hidden:GetRect())
hidden:Hide()
local visible = CreateFrame('Frame', 'GuiHeartbeatVisible', UIParent)
visible:SetSize(100, 100)
visible:SetPoint('TOPLEFT', UIParent, 'TOPLEFT', 300, -100)
assert(visible:GetRect())
local probe = CreateFrame('Frame', 'GuiHeartbeatProbe', UIParent)
probe:SetSize(10, 10)
probe:SetPoint('TOPLEFT', UIParent, 'TOPLEFT', 0, 0)
GuiHeartbeatTicks = 0
probe:SetScript('OnUpdate', function()
    GuiHeartbeatTicks = GuiHeartbeatTicks + 1
    GuiHeartbeatHiddenValid = GuiHeartbeatHidden:IsRectValid()
    GuiHeartbeatVisibleValid = GuiHeartbeatVisible:IsRectValid()
end)
C_Timer.After(0, function()
    GuiHeartbeatHidden:SetWidth(200)
    GuiHeartbeatVisible:SetWidth(200)
end)
"#;

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn run_gui_tick(fixture: &str) -> App {
    let mut app = build_test_app(ScreenKind::Game);
    app.screen_size.set(Size::new(1024.0, 768.0));
    app.selected_rot_level = "Off".to_string();
    app.strata_dirty.set(0);
    {
        let env = app.env.borrow();
        env.set_screen_size(1024.0, 768.0);
        env.exec(fixture).unwrap();
        env.state().borrow_mut().ensure_layout_rects();
    }
    app.last_on_update_time = std::time::Instant::now() - std::time::Duration::from_millis(50);
    let _ = app.collect_tick_dirty();
    app
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn gui_tick_heartbeat_filters_hidden_frame_with_visible_control() {
    let app = run_gui_tick(GUI_HEARTBEAT_FIXTURE);
    let env = app.env.borrow();
    let ticks: f64 = env.eval("return GuiHeartbeatTicks").unwrap();
    let hidden_valid: bool = env.eval("return GuiHeartbeatHiddenValid").unwrap();
    let visible_valid: bool = env.eval("return GuiHeartbeatVisibleValid").unwrap();
    assert!(ticks > 0.0, "GUI tick must dispatch OnUpdate");
    assert!(
        !hidden_valid,
        "GUI timer tick must not validate a hidden dirty frame"
    );
    assert!(
        visible_valid,
        "GUI timer tick must validate a visible dirty control frame"
    );
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
const GUI_BOUNDS_FIXTURE: &str = r#"
local hidden = CreateFrame('Frame', 'GuiBoundsHiddenTarget', UIParent)
hidden:SetSize(100, 20)
hidden:SetPoint('LEFT', UIParent, 'LEFT', 50, -200)
local dependent = CreateFrame('Frame', 'GuiBoundsHiddenDependent', UIParent)
dependent:SetSize(30, 20)
dependent:SetPoint('LEFT', hidden, 'RIGHT', 0, 0)
local unrelated = CreateFrame('Frame', 'GuiBoundsHiddenUnrelated', UIParent)
unrelated:SetSize(40, 20)
unrelated:SetPoint('TOPLEFT', UIParent, 'TOPLEFT', 600, -200)
assert(hidden:GetRect() and dependent:GetRect() and unrelated:GetRect())
GuiBoundsInitialLeft = dependent:GetBoundsRect()
assert(GuiBoundsInitialLeft == 150, 'initial dependent left must be 150')
hidden:Hide()
dependent:Hide()
unrelated:Hide()
local probe = CreateFrame('Frame', 'GuiBoundsProbe', UIParent)
probe:SetSize(10, 10)
probe:SetPoint('TOPLEFT', UIParent, 'TOPLEFT', 0, 0)
GuiBoundsTicks = 0
probe:SetScript('OnUpdate', function()
    GuiBoundsTicks = GuiBoundsTicks + 1
    GuiBoundsObservedLeft = dependent:GetBoundsRect()
    GuiBoundsDependentValid = dependent:IsRectValid()
    GuiBoundsUnrelatedValid = unrelated:IsRectValid()
end)
C_Timer.After(0, function()
    hidden:SetWidth(200)
    unrelated:SetWidth(80)
end)
"#;

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn gui_tick_bounds_query_resolves_hidden_anchor_dependency() {
    let app = run_gui_tick(GUI_BOUNDS_FIXTURE);
    let env = app.env.borrow();
    let ticks: f64 = env.eval("return GuiBoundsTicks").unwrap();
    let left: f64 = env.eval("return GuiBoundsObservedLeft").unwrap();
    let dependent_valid: bool = env.eval("return GuiBoundsDependentValid").unwrap();
    let unrelated_valid: bool = env.eval("return GuiBoundsUnrelatedValid").unwrap();
    assert!(ticks > 0.0, "GUI tick must dispatch OnUpdate probe");
    assert!(
        (left - 250.0).abs() < 0.01,
        "GetBoundsRect must resolve hidden anchor chain: left={left}"
    );
    assert!(dependent_valid, "queried dependent must resolve");
    assert!(!unrelated_valid, "unrelated hidden frame must stay invalid");
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
const GUI_BOUNDS_REQUEUE_FIXTURE: &str = r#"
local hidden = CreateFrame('Frame', 'GuiBoundsRequeueHidden', UIParent)
hidden:SetSize(100, 20)
hidden:SetPoint('LEFT', UIParent, 'LEFT', 50, -200)
local dependent = CreateFrame('Frame', 'GuiBoundsRequeueDependent', UIParent)
dependent:SetSize(30, 20)
dependent:SetPoint('LEFT', hidden, 'RIGHT', 0, 0)
assert(hidden:GetRect() and dependent:GetRect())
GuiBoundsRequeueInitial = dependent:GetBoundsRect()
assert(GuiBoundsRequeueInitial == 150, 'initial dependent left must be 150')
hidden:Hide()
dependent:Hide()
GuiBoundsRequeueUnrelated = nil
if GuiBoundsRequeueWithUnrelated then
    local unrelated = CreateFrame('Frame', 'GuiBoundsRequeueUnrelated', UIParent)
    unrelated:SetSize(40, 20)
    unrelated:SetPoint('TOPLEFT', UIParent, 'TOPLEFT', 600, -200)
    assert(unrelated:GetRect())
    unrelated:Hide()
    GuiBoundsRequeueUnrelated = unrelated
end
local probe = CreateFrame('Frame', 'GuiBoundsRequeueProbe', UIParent)
probe:SetSize(10, 10)
probe:SetPoint('TOPLEFT', UIParent, 'TOPLEFT', 0, 0)
GuiBoundsRequeueTicks = 0
probe:SetScript('OnUpdate', function()
    GuiBoundsRequeueTicks = GuiBoundsRequeueTicks + 1
    hidden:SetHeight(40)
    GuiBoundsRequeueLeft = dependent:GetBoundsRect()
    GuiBoundsRequeueDependentValid = dependent:IsRectValid()
    GuiBoundsRequeueUnrelatedValid = GuiBoundsRequeueUnrelated and GuiBoundsRequeueUnrelated:IsRectValid()
end)
C_Timer.After(0, function()
    hidden:SetWidth(200)
    if GuiBoundsRequeueUnrelated then GuiBoundsRequeueUnrelated:SetWidth(80) end
end)
"#;

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn run_gui_bounds_requeue(with_unrelated: bool) -> App {
    let fixture =
        format!("GuiBoundsRequeueWithUnrelated = {with_unrelated}\n{GUI_BOUNDS_REQUEUE_FIXTURE}");
    run_gui_tick(&fixture)
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn assert_gui_bounds_requeue(app: &App, with_unrelated: bool) {
    let env = app.env.borrow();
    let ticks: f64 = env.eval("return GuiBoundsRequeueTicks").unwrap();
    let left: f64 = env.eval("return GuiBoundsRequeueLeft").unwrap();
    let dep_valid: bool = env.eval("return GuiBoundsRequeueDependentValid").unwrap();
    assert!(ticks > 0.0, "GUI tick must dispatch OnUpdate probe");
    assert!(
        (left - 250.0).abs() < 0.01,
        "GetBoundsRect must resolve the deferred anchor chain after requeue: left={left}"
    );
    assert!(dep_valid, "queried dependent must resolve");
    if with_unrelated {
        let unrelated_valid: bool = env.eval("return GuiBoundsRequeueUnrelatedValid").unwrap();
        assert!(!unrelated_valid, "unrelated hidden frame must stay invalid");
    }
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn gui_tick_bounds_query_resolves_requeued_deferred_root() {
    let app = run_gui_bounds_requeue(false);
    assert_gui_bounds_requeue(&app, false);
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn gui_tick_bounds_query_resolves_requeued_deferred_root_with_unrelated_control() {
    let app = run_gui_bounds_requeue(true);
    assert_gui_bounds_requeue(&app, true);
}

#[cfg(feature = "retail-12-1-0")]
const GUI_RESIZE_BOUNDS_FIXTURE: &str = r#"
local hiddenParent = CreateFrame('Frame', 'GuiResizeBoundsParent', UIParent)
hiddenParent:SetSize(100, 100)
hiddenParent:SetPoint('TOPLEFT', UIParent, 'TOPLEFT', 100, -200)
local child = CreateFrame('Frame', 'GuiResizeBoundsChild', hiddenParent)
child:SetSize(100, 50)
child:SetPoint('TOPLEFT', UIParent, 'TOPLEFT', 30, -300)
local box = CreateFrame('Frame', 'GuiResizeBoundsBox', UIParent)
box:SetSize(100, 100)
box:SetPoint('TOPLEFT', UIParent, 'TOPLEFT', 400, -200)
local dependent = CreateFrame('Frame', 'GuiResizeBoundsDependent', box)
dependent:SetSize(30, 20)
dependent:SetAllPoints(child)
assert(hiddenParent:GetRect() and child:GetRect() and box:GetRect() and dependent:GetRect())
assert(box:GetWidth(true) == 100, 'initial box width must be 100')
hiddenParent:Hide()
box:Hide()
local probe = CreateFrame('Frame', 'GuiResizeBoundsProbe', UIParent)
probe:SetSize(10, 10)
probe:SetPoint('TOPLEFT', UIParent, 'TOPLEFT', 0, 0)
GuiResizeBoundsTicks = 0
probe:SetScript('OnUpdate', function()
    GuiResizeBoundsTicks = GuiResizeBoundsTicks + 1
    box:ResizeToBoundsRect()
    GuiResizeBoundsWidth = box:GetWidth(true)
end)
C_Timer.After(0, function()
    hiddenParent:SetScale(2)
end)
"#;

#[cfg(feature = "retail-12-1-0")]
#[test]
fn gui_tick_resize_to_bounds_rect_resolves_measured_descendants() {
    let app = run_gui_tick(GUI_RESIZE_BOUNDS_FIXTURE);
    let env = app.env.borrow();
    let ticks: f64 = env.eval("return GuiResizeBoundsTicks").unwrap();
    let width: f64 = env.eval("return GuiResizeBoundsWidth").unwrap();
    assert!(ticks > 0.0, "GUI tick must dispatch OnUpdate probe");
    assert!(
        (width - 200.0).abs() < 0.01,
        "ResizeToBoundsRect must resolve measured descendants: width={width}"
    );
}

#[test]
fn collect_tick_dirty_preserves_preexisting_dirty_ids() {
    let mut app = build_test_app(ScreenKind::Game);
    app.strata_dirty.set(0);
    app.selected_rot_level = "Off".to_string();
    app.screen_size.set(Size::new(1024.0, 768.0));
    *app.pending_dirty_ids.borrow_mut() = Some(FxHashSet::default());

    {
        let env = app.env.borrow();
        env.exec("TickDirtyFrame = CreateFrame('Frame', 'TickDirtyFrame', UIParent)")
            .unwrap();
    }

    let frame_id = {
        let env = app.env.borrow();
        let state = env.state().borrow();
        state.widgets.get_id_by_name("TickDirtyFrame").unwrap()
    };

    {
        let env = app.env.borrow();
        let state = env.state().borrow();
        let _ = state.widgets.take_render_dirty_with_ids();
        state.widgets.mark_visual_dirty(frame_id);
    }

    let (dirty_mask, _tick_timings) = app.collect_tick_dirty();
    let pending = app.pending_dirty_ids.borrow().clone().unwrap();

    assert_ne!(
        dirty_mask, 0,
        "pre-tick dirty should contribute to the mask"
    );
    assert!(
        pending.contains(&frame_id),
        "pre-tick dirty frame should survive collect_tick_dirty"
    );
}

/// The hit test of a resting pointer takes the marks of the layout pass in the tick
/// after a redraw. The region that moved only with its target must stay in the list.
#[test]
fn a_resting_pointer_keeps_the_redraw_marks_of_the_layout_pass() {
    let size = Size::new(1024.0, 768.0);
    let mut app = build_test_app(ScreenKind::Game);
    app.selected_rot_level = "Off".to_string();
    app.screen_size.set(size);
    app.mouse_position = Some(iced::Point::new(110.0, 110.0));
    let run = |app: &App, code: &str| app.env.borrow().exec(code).expect(code);
    run(
        &app,
        r#"
        MarkTarget = CreateFrame("Frame", "MarkTarget", UIParent)
        MarkTarget:SetSize(60, 30)
        MarkTarget:SetPoint("TOPLEFT", 100, -100)
        MarkFollower = CreateFrame("Frame", "MarkFollower", UIParent)
        MarkFollower:SetSize(60, 30)
        MarkFollower:SetPoint("LEFT", MarkTarget, "RIGHT")
        "#,
    );
    let (mask, _) = app.collect_tick_dirty();
    app.mark_strata_dirty(mask);
    app.get_or_rebuild_quads(size);

    run(&app, "MarkTarget:SetPoint('TOPLEFT', 140, -130)");
    app.collect_tick_dirty();

    let pending = app
        .pending_dirty_ids
        .borrow()
        .clone()
        .expect("a list of ids");
    for name in ["MarkTarget", "MarkFollower"] {
        let env = app.env.borrow();
        let id = env.state().borrow().widgets.get_id_by_name(name).unwrap();
        assert!(pending.contains(&id), "{name} must be drawn again");
    }
}

#[test]
fn invalidate_after_lua_mutation_keeps_incremental_dirty_ids() {
    let mut app = build_test_app(ScreenKind::Game);
    app.strata_dirty.set(0);
    *app.pending_dirty_ids.borrow_mut() = Some(FxHashSet::default());
    app.cached_frame_snapshots.borrow_mut()[0] =
        Some(HashMap::from([(1_u64, FrameQuadSnapshot::default())]));

    let frame_id = {
        let env = app.env.borrow();
        let state = env.state().borrow();
        state
            .widgets
            .get_id_by_name("UIParent")
            .expect("UIParent should exist")
    };

    {
        let env = app.env.borrow();
        let state = env.state().borrow();
        let _ = state.widgets.take_render_dirty_with_ids();
        state.widgets.mark_visual_dirty(frame_id);
    }

    app.invalidate_after_lua_mutation();

    let all_mask = (1u16 << wow_ui_sim::widget::FrameStrata::COUNT) - 1;
    assert_ne!(
        app.strata_dirty.get(),
        0,
        "dirty strata should be preserved"
    );
    assert_ne!(
        app.strata_dirty.get(),
        all_mask,
        "incremental invalidate should not force all strata dirty"
    );
    let pending = app.pending_dirty_ids.borrow();
    let ids = pending
        .as_ref()
        .expect("incremental invalidate should keep concrete dirty IDs");
    assert!(
        ids.contains(&frame_id),
        "pending dirty IDs should include the Lua-mutated frame"
    );
    assert!(
        app.cached_frame_snapshots.borrow()[0].is_some(),
        "incremental invalidate should not clear snapshot caches"
    );
}

#[test]
fn party_size_change_updates_group_state_and_selection() {
    let mut app = build_test_app(ScreenKind::Game);

    let _ = app.dispatch_simple_message(Message::PartySizeChanged("4".to_string()));

    assert_eq!(app.selected_party_size, "4");
    let env = app.env.borrow();
    let state = env.state().borrow();
    assert_eq!(state.party_members.len(), 4);
    assert!(
        state.party_group_active,
        "party size > 0 should mark the player as grouped"
    );
    assert_eq!(
        state.party_leader_index, None,
        "GUI party-size changes should default leadership to the local player like A_Admin.SetPartySize"
    );
}

#[test]
fn fast_timer_ticks_go_stale_quickly() {
    assert!(should_drop_stale_timer_tick(
        std::time::Duration::from_millis(150),
        std::time::Duration::from_millis(16),
    ));
}

#[test]
fn slow_timer_ticks_get_more_slack() {
    assert!(!should_drop_stale_timer_tick(
        std::time::Duration::from_millis(150),
        std::time::Duration::from_secs(1),
    ));
    assert!(should_drop_stale_timer_tick(
        std::time::Duration::from_secs(3),
        std::time::Duration::from_secs(1),
    ));
}

#[test]
fn queued_stale_timer_ticks_do_not_run_tick_work() {
    let mut app = build_test_app(ScreenKind::Game);
    app.screen_size.set(Size::new(1024.0, 768.0));
    app.textures_pending.set(true);
    app.selected_rot_level = "Off".to_string();
    let initial_on_update = app.last_on_update_time;
    let stale_captured_at = Instant::now() - std::time::Duration::from_secs(1);

    for _ in 0..8 {
        let _ = app.update(Message::ProcessTimers(stale_captured_at));
    }

    assert_eq!(app.dropped_stale_timer_ticks.get(), 8);
    assert!(
        app.oldest_dropped_timer_tick_age.get() >= std::time::Duration::from_secs(1),
        "stale tick age should track the queued backlog"
    );
    assert_eq!(
        app.last_on_update_time, initial_on_update,
        "stale timer ticks should not reach OnUpdate processing"
    );

    app.options_modal_visible = true;
    let _ = app.dispatch_simple_message(Message::KeyPress(
        "ESCAPE".to_string(),
        None,
        Instant::now(),
    ));

    assert!(
        !app.options_modal_visible,
        "escape should still be handled promptly"
    );
    assert_eq!(
        app.dropped_stale_timer_ticks.get(),
        0,
        "keypress log accounting should reset after reporting dropped ticks"
    );
    assert_eq!(
        app.oldest_dropped_timer_tick_age.get(),
        std::time::Duration::ZERO,
        "keypress log accounting should clear the recorded backlog age"
    );
}

#[test]
fn tick_warmup_keeps_draw_pending_when_it_decodes_visible_textures() {
    let temp_dir = tempdir().unwrap();
    let texture_path = addon_texture_path("tick-warmup");
    write_addon_test_texture(temp_dir.path(), "tick-warmup");

    let mut app = build_test_app_with_addon_textures(ScreenKind::Game, temp_dir.path());
    app.screen_size.set(Size::new(1024.0, 768.0));
    app.selected_rot_level = "Off".to_string();
    app.strata_dirty.set(0);
    app.textures_pending.set(false);

    {
        let env = app.env.borrow();
        env.exec(&format!(
            r#"
            local frame = CreateFrame("Frame", "TickWarmupFrame", UIParent)
            local texture = frame:CreateTexture(nil, "ARTWORK")
            texture:SetTexture("{texture_path}")
        "#,
        ))
        .unwrap();
        let _ = env.state().borrow().widgets.take_render_dirty_with_ids();
    }

    let task = app.handle_process_timers(Instant::now());
    let action = pollster::block_on(async {
        iced_runtime::task::into_stream(task)
            .expect("decode progress should request a redraw")
            .next()
            .await
            .expect("task should emit a redraw action")
    });

    assert_eq!(
        app.strata_dirty.get(),
        0,
        "warmup decode should not force a full strata rebuild by itself"
    );
    assert!(
        app.textures_pending.get(),
        "decoded textures should stay pending until draw uploads and resolves them"
    );
    assert!(
        app.texture_manager.borrow().get(&texture_path).is_some(),
        "tick-start warmup should decode the visible texture source"
    );
    assert!(
        matches!(action, Action::Window(WindowAction::RedrawAll)),
        "decode progress should request a redraw for the next draw pass"
    );
}

#[test]
fn process_timers_requests_redraw_when_strata_are_dirty() {
    let mut app = build_test_app(ScreenKind::Game);
    app.screen_size.set(Size::new(1024.0, 768.0));
    app.selected_rot_level = "Off".to_string();
    app.strata_dirty.set(1);

    let task = app.handle_process_timers(Instant::now());
    let action = pollster::block_on(async {
        iced_runtime::task::into_stream(task)
            .expect("redraw task should produce a runtime action")
            .next()
            .await
            .expect("task should emit a redraw action")
    });

    assert!(
        matches!(action, Action::Window(WindowAction::RedrawAll)),
        "dirty strata should still request a redraw"
    );
}

#[test]
fn canvas_event_requests_redraw_when_it_leaves_dirty_strata() {
    let mut app = build_test_app(ScreenKind::Game);
    app.strata_dirty.set(1);

    let task = app.handle_canvas_event(CanvasMessage::MouseLeave);
    let action = pollster::block_on(async {
        iced_runtime::task::into_stream(task)
            .expect("canvas event with dirty strata should request a redraw")
            .next()
            .await
            .expect("task should emit a redraw action")
    });

    assert!(
        matches!(action, Action::Window(WindowAction::RedrawAll)),
        "canvas event should request redraw when it leaves strata dirty"
    );
}

#[test]
fn mouse_move_ignores_pending_texture_redraw_when_nothing_visual_changed() {
    let mut app = build_test_app(ScreenKind::Game);
    app.strata_dirty.set(0);
    app.textures_pending.set(true);
    {
        let env = app.env.borrow();
        let _ = env.state().borrow().widgets.take_render_dirty_with_ids();
    }

    let task = app.handle_canvas_event(CanvasMessage::MouseMove(iced::Point::new(10.0, 10.0)));

    assert!(
        iced_runtime::task::into_stream(task).is_none(),
        "pending textures alone must not turn mouse movement into a redraw loop"
    );
}

#[test]
fn mouse_move_with_cursor_item_still_requests_redraw() {
    let mut app = build_test_app(ScreenKind::Game);
    app.strata_dirty.set(0);
    app.textures_pending.set(false);
    {
        let env = app.env.borrow();
        env.state().borrow_mut().cursor_item = Some(CursorInfo::Spell { spell_id: 123 });
        let _ = env.state().borrow().widgets.take_render_dirty_with_ids();
    }

    let task = app.handle_canvas_event(CanvasMessage::MouseMove(iced::Point::new(10.0, 10.0)));
    let action = pollster::block_on(async {
        iced_runtime::task::into_stream(task)
            .expect("cursor item movement should request a redraw")
            .next()
            .await
            .expect("task should emit a redraw action")
    });

    assert!(
        matches!(action, Action::Window(WindowAction::RedrawAll)),
        "cursor-carried overlay still needs to follow mouse movement"
    );
}

#[test]
fn tick_warmup_prefers_cached_render_crop_requests() {
    let temp_dir = tempdir().unwrap();
    let texture_path = addon_texture_path("tick-warmup-crop");
    write_addon_test_texture(temp_dir.path(), "tick-warmup-crop");

    let app = build_test_app_with_addon_textures(ScreenKind::Game, temp_dir.path());
    app.strata_dirty.set(0);
    app.textures_pending.set(false);

    let crop_path = format!("{texture_path}@crop:0.000000,0.500000,0.000000,0.500000");
    let mut batch = QuadBatch::new();
    batch
        .texture_requests
        .push(TextureRequest::new(&crop_path, 0, 4));
    app.cached_strata_quads.borrow_mut()[0] = Some(std::sync::Arc::new(batch));

    app.preload_visible_textures_with_budget(
        std::time::Duration::from_millis(50),
        crate::iced_app::app::ALL_STRATA_MASK,
    );

    let tex_mgr = app.texture_manager.borrow();
    assert!(
        tex_mgr.get_cached_crop_request(&crop_path).is_some(),
        "tick warmup should cache the current render crop request itself"
    );
    assert!(
        app.textures_pending.get(),
        "CPU-cached render requests must stay pending until the live draw uploads them"
    );
}

#[test]
fn tick_warmup_keeps_staged_but_unprepared_requests_pending() {
    let temp_dir = tempdir().unwrap();
    write_addon_test_texture(temp_dir.path(), "staged-not-prepared");

    let app = build_test_app_with_addon_textures(ScreenKind::Game, temp_dir.path());
    app.strata_dirty.set(0);
    app.textures_pending.set(false);

    let request_path = addon_texture_path("staged-not-prepared");
    let mut batch = QuadBatch::new();
    batch
        .texture_requests
        .push(TextureRequest::new(&request_path, 0, 4));
    batch.texture_requests[0].handle.mark_staged();
    app.cached_strata_quads.borrow_mut()[0] = Some(std::sync::Arc::new(batch));

    {
        let mut tex_mgr = app.texture_manager.borrow_mut();
        render::preload_texture_request_source(&mut tex_mgr, &request_path);
    }
    app.preload_visible_textures_with_budget(
        std::time::Duration::from_millis(50),
        crate::iced_app::app::ALL_STRATA_MASK,
    );

    assert!(
        app.textures_pending.get(),
        "draw-staged requests must stay pending until prepare uploads them into the atlas"
    );
}

#[test]
fn process_timers_requests_redraw_when_pending_is_newly_discovered() {
    let temp_dir = tempdir().unwrap();
    write_addon_test_texture(temp_dir.path(), "staged-discovered");

    let mut app = build_test_app_with_addon_textures(ScreenKind::Game, temp_dir.path());
    app.screen_size.set(Size::new(1024.0, 768.0));
    app.selected_rot_level = "Off".to_string();
    app.strata_dirty.set(0);
    app.textures_pending.set(false);

    let request_path = addon_texture_path("staged-discovered");
    let mut batch = QuadBatch::new();
    batch
        .texture_requests
        .push(TextureRequest::new(&request_path, 0, 4));
    batch.texture_requests[0].handle.mark_staged();
    app.cached_strata_quads.borrow_mut()[0] = Some(std::sync::Arc::new(batch));

    {
        let mut tex_mgr = app.texture_manager.borrow_mut();
        render::preload_texture_request_source(&mut tex_mgr, &request_path);
    }
    let task = app.update(Message::ProcessTimers(Instant::now()));
    let action = pollster::block_on(async {
        iced_runtime::task::into_stream(task)
            .expect("newly discovered pending draw work should request a redraw")
            .next()
            .await
            .expect("task should emit a redraw action")
    });

    assert!(
        app.textures_pending.get(),
        "staged-but-unprepared requests should become pending"
    );
    assert!(
        matches!(action, Action::Window(WindowAction::RedrawAll)),
        "first discovery of unresolved draw work should request a redraw"
    );
}

#[test]
fn process_timers_skips_redraw_when_pending_state_does_not_progress() {
    let mut app = build_test_app(ScreenKind::Game);
    app.screen_size.set(Size::new(1024.0, 768.0));
    app.selected_rot_level = "Off".to_string();
    app.strata_dirty.set(0);
    app.textures_pending.set(true);
    {
        let env = app.env.borrow();
        let _ = env.state().borrow().widgets.take_render_dirty_with_ids();
    }

    let task = app.handle_process_timers(Instant::now());

    assert!(
        iced_runtime::task::into_stream(task).is_none(),
        "pending state alone should not force redraws every tick"
    );
}

#[test]
fn process_timers_skips_visible_warmup_while_draw_work_is_pending() {
    let temp_dir = tempdir().unwrap();
    let texture_path = temp_dir.path().join("pending-skip-warmup.png");
    let image = image::RgbaImage::from_pixel(4, 4, image::Rgba([0x44, 0x88, 0xcc, 0xff]));
    image.save(&texture_path).unwrap();

    let mut app = build_test_app(ScreenKind::Game);
    app.screen_size.set(Size::new(1024.0, 768.0));
    app.selected_rot_level = "Off".to_string();
    app.strata_dirty.set(0);
    app.textures_pending.set(true);

    {
        let env = app.env.borrow();
        env.exec(
            r#"
            local frame = CreateFrame("Frame", "PendingSkipWarmupFrame", UIParent)
            local texture = frame:CreateTexture(nil, "ARTWORK")
            texture:SetTexture("pending-skip-warmup")
        "#,
        )
        .unwrap();
        let _ = env.state().borrow().widgets.take_render_dirty_with_ids();
    }

    let task = app.handle_process_timers(Instant::now());
    assert!(
        iced_runtime::task::into_stream(task).is_none(),
        "draw-owned pending state should not trigger another warmup decode pass"
    );
    assert!(
        app.texture_manager
            .borrow()
            .get("pending-skip-warmup")
            .is_none(),
        "visible warmup should be skipped while draw work is already pending"
    );
}

#[test]
fn process_timers_skips_visible_warmup_while_strata_are_dirty() {
    let temp_dir = tempdir().unwrap();
    let texture_path = temp_dir.path().join("dirty-skip-warmup.png");
    let image = image::RgbaImage::from_pixel(4, 4, image::Rgba([0xcc, 0x88, 0x44, 0xff]));
    image.save(&texture_path).unwrap();

    let mut app = build_test_app(ScreenKind::Game);
    app.screen_size.set(Size::new(1024.0, 768.0));
    app.selected_rot_level = "Off".to_string();
    app.strata_dirty.set(ALL_STRATA_DIRTY);
    app.textures_pending.set(false);

    {
        let env = app.env.borrow();
        env.exec(
            r#"
            local frame = CreateFrame("Frame", "DirtySkipWarmupFrame", UIParent)
            local texture = frame:CreateTexture(nil, "ARTWORK")
            texture:SetTexture("dirty-skip-warmup")
        "#,
        )
        .unwrap();
        let _ = env.state().borrow().widgets.take_render_dirty_with_ids();
    }

    let _task = app.handle_process_timers(Instant::now());
    assert!(
        app.texture_manager
            .borrow()
            .get("dirty-skip-warmup")
            .is_none(),
        "visible warmup should be skipped while strata need a render rebuild"
    );
}

#[test]
fn process_timers_treats_queued_preloads_as_background_work() {
    let temp_dir = tempdir().unwrap();
    let visible_texture = addon_texture_path("queued-visible");
    let queued_texture = addon_texture_path("queued-target");
    write_addon_test_texture(temp_dir.path(), "queued-visible");
    write_addon_test_texture(temp_dir.path(), "queued-target");

    let mut app = build_test_app_with_addon_textures(ScreenKind::Game, temp_dir.path());
    app.screen_size.set(Size::new(1024.0, 768.0));
    app.selected_rot_level = "Off".to_string();
    app.strata_dirty.set(0);
    app.textures_pending.set(false);

    {
        let env = app.env.borrow();
        env.exec(&format!(
            r#"
            local frame = CreateFrame("Frame", "QueuedPreloadVisibleFrame", UIParent)
            local texture = frame:CreateTexture(nil, "ARTWORK")
            texture:SetTexture("{visible_texture}")
        "#,
        ))
        .unwrap();
        env.state()
            .borrow_mut()
            .enqueue_texture_preloads([queued_texture.clone()]);
        let _ = env.state().borrow().widgets.take_render_dirty_with_ids();
    }

    let task = app.handle_process_timers(Instant::now());
    let action = pollster::block_on(async {
        iced_runtime::task::into_stream(task)
            .expect("visible warmup progress should request a redraw")
            .next()
            .await
            .expect("task should emit a redraw action")
    });
    assert!(
        matches!(action, Action::Window(WindowAction::RedrawAll)),
        "visible warmup progress should still request a redraw"
    );

    let tex_mgr = app.texture_manager.borrow();
    assert!(
        tex_mgr.get(&queued_texture).is_none(),
        "background queued preloads should not decode during the GUI timer tick"
    );
    assert!(
        tex_mgr.get(&visible_texture).is_some(),
        "visible texture warmup should still run when render work is otherwise idle"
    );
    drop(tex_mgr);
    assert!(
        app.env
            .borrow()
            .state()
            .borrow()
            .pending_texture_preloads
            .contains(&queued_texture),
        "background queued preloads should remain queued for explicit/background processing"
    );
}

#[test]
fn collect_tick_dirty_preserves_full_rebuild_sentinel() {
    let mut app = build_test_app(ScreenKind::Game);
    app.pending_dirty_ids.borrow_mut().take();
    app.mark_all_strata_dirty();

    {
        let env = app.env.borrow();
        let frame = env
            .state()
            .borrow()
            .widgets
            .get_id_by_name("UIParent")
            .expect("UIParent should exist");
        env.state().borrow().widgets.mark_visual_dirty(frame);
    }

    let _ = app.collect_tick_dirty();

    assert!(
        app.pending_dirty_ids.borrow().is_none(),
        "full rebuild sentinel must survive later per-frame dirty collection"
    );
}

fn metrics_window(main_thread_cpu: Option<std::time::Duration>) -> MetricsWindow {
    // 2s window: 8 draws, 120 ticks, 30ms ticking, 16ms drawing, 4ms prepare.
    MetricsWindow {
        elapsed: std::time::Duration::from_secs(2),
        frames: 8,
        ticks: 120,
        tick_total_ms: 30.0,
        draw_total_ms: 16.0,
        prepare_total_ms: 4.0,
        main_thread_cpu,
    }
}

#[test]
fn sample_display_metrics_averages_costs_per_event() {
    let metrics = sample_display_metrics(metrics_window(None));

    assert!((metrics.fps - 4.0).abs() < 0.001);
    assert!(
        (metrics.tick_ms - 0.25).abs() < 0.001,
        "per tick, not per draw"
    );
    assert!((metrics.ticks_per_sec - 60.0).abs() < 0.001);
    assert!((metrics.draw_ms - 2.0).abs() < 0.001);
    assert!((metrics.prepare_ms - 0.5).abs() < 0.001);
    assert_eq!(metrics.main_thread_busy_pct, None);
    assert_eq!(metrics.unmeasured_ms_per_sec, None);
}

#[test]
fn sample_display_metrics_splits_main_thread_cpu_into_measured_and_unmeasured() {
    // 450ms CPU over 2s: 22.5% busy; 450 - (30 + 16 + 4) = 400ms unmeasured -> 200ms/s.
    let metrics =
        sample_display_metrics(metrics_window(Some(std::time::Duration::from_millis(450))));

    let busy = metrics.main_thread_busy_pct.unwrap();
    let unmeasured = metrics.unmeasured_ms_per_sec.unwrap();
    assert!((busy - 22.5).abs() < 0.001, "busy {busy}");
    assert!(
        (unmeasured - 200.0).abs() < 0.001,
        "unmeasured {unmeasured}"
    );
}

// ── Tick interval stability ──────────────────────────────────────────────────

#[test]
fn stable_timer_interval_uses_fixed_buckets() {
    use crate::iced_app::app::stable_timer_interval;
    use std::time::Duration;
    // Anything due within the next bucket runs on the next 60 Hz frame.
    let frame = Duration::from_micros(16_667);
    assert_eq!(stable_timer_interval(Duration::from_millis(0)), frame);
    assert_eq!(stable_timer_interval(Duration::from_millis(40)), frame);
    assert_eq!(
        stable_timer_interval(Duration::from_millis(120)),
        Duration::from_millis(50)
    );
    assert_eq!(
        stable_timer_interval(Duration::from_millis(800)),
        Duration::from_millis(250)
    );
    assert_eq!(
        stable_timer_interval(Duration::from_secs(600)),
        Duration::from_millis(1000)
    );
}

#[test]
fn compute_tick_interval_is_stable_while_pending_timer_shrinks() {
    // iced keys the time::every subscription by the interval value and the
    // subscription set is rebuilt after every update. If this returns the raw
    // remaining time, every update recreates the tick stream (resetting its
    // first fire), and under continuous input ProcessTimers starves: pending
    // C_Timer chains stall and the FPS display freezes at its last value.
    let mut app = build_test_app(ScreenKind::Game);
    app.gui_startup_complete.set(true);
    app.strata_dirty.set(0);
    app.textures_pending.set(false);
    app.selected_rot_level = "Off".to_string();

    {
        let env = app.env.borrow();
        env.exec("C_Timer.After(0.8, function() end)").unwrap();
    }

    let first = app.compute_tick_interval();
    std::thread::sleep(std::time::Duration::from_millis(5));
    let second = app.compute_tick_interval();

    assert!(first.is_some(), "pending timer must schedule a tick");
    assert_eq!(
        first, second,
        "tick interval must stay identical across updates while a pending \
         timer's remaining time shrinks, or the iced subscription is torn \
         down and recreated before it can ever fire"
    );
}

#[test]
fn stale_timer_ticks_cannot_starve_processing_indefinitely() {
    // Under sustained main-thread saturation every tick arrives older than
    // the stale threshold. Dropping all of them starves OnUpdate / C_Timer
    // processing and freezes the FPS display at its last value. After
    // STALE_TICK_PROGRESS_BUDGET without a processed tick, a stale tick must
    // be processed anyway.
    let mut app = build_test_app(ScreenKind::Game);
    app.gui_startup_complete.set(true);
    app.strata_dirty.set(1); // fast 16ms interval -> 100ms stale threshold
    let stale = std::time::Instant::now() - std::time::Duration::from_secs(1);

    // Budget exceeded: stale tick is processed, not dropped.
    app.last_timer_tick_processed
        .set(std::time::Instant::now() - std::time::Duration::from_millis(300));
    let ticks_before = app.tick_count.get();
    let _ = app.handle_process_timers(stale);
    assert_eq!(
        app.tick_count.get(),
        ticks_before + 1,
        "stale tick must be force-processed after the progress budget"
    );
    assert_eq!(app.dropped_stale_timer_ticks.get(), 0);

    // Budget fresh (just processed): the next stale tick is dropped.
    let _ = app.handle_process_timers(stale);
    assert_eq!(
        app.tick_count.get(),
        ticks_before + 1,
        "stale tick within the budget must still be dropped"
    );
    assert_eq!(app.dropped_stale_timer_ticks.get(), 1);
}

#[test]
fn get_framerate_returns_the_measured_tick_rate() {
    let mut app = build_test_app(ScreenKind::Game);
    app.tick_count.set(60);
    app.frame_count.set(2);
    app.fps_last_time = std::time::Instant::now() - std::time::Duration::from_secs(2);

    app.update_fps_counter();

    let fps: f64 = app.env.borrow().eval("return GetFramerate()").unwrap();
    assert!((29.0..=30.0).contains(&fps), "60 ticks in 2 s: {fps}");
}

#[cfg(unix)]
#[test]
fn thread_cpu_time_advances_with_busy_work() {
    use crate::iced_app::cpu_time::thread_cpu_time;

    const WORK_ITERATIONS: usize = 1_000_000;
    const MULTIPLIER: u64 = 6364136223846793005;

    let before = thread_cpu_time().expect("unix reports thread CPU time");
    let mut accumulator = 0u64;
    for _ in 0..WORK_ITERATIONS {
        accumulator = std::hint::black_box(accumulator.wrapping_mul(MULTIPLIER).wrapping_add(1));
    }
    let after = thread_cpu_time().expect("unix reports thread CPU time after busy work");
    assert!(
        after > before,
        "busy work should advance thread CPU time: {before:?} -> {after:?}"
    );
}
