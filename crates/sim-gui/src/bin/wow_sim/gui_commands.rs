use super::CommandDispatch;
use super::Commands;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use wow_ui_sim::font::WowFontSystem;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::saved_variables::SavedVariablesManager;
use wow_ui_sim::startup::{
    apply_delay_with_tick, apply_ui_scale, run_extra_update_ticks, settle_headless_startup,
};

pub(super) fn run_gui(dispatch: CommandDispatch) -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(feature = "casc")]
    wow_ui_sim::asset_resolver_config::prepare_gui_casc_resolution_cache()?;
    let debug_options = dispatch.debug_options();
    sim_gui::iced_app::run_iced_ui_with_window_size(
        dispatch.env,
        debug_options,
        dispatch.saved_vars,
        dispatch.exec_lua,
        dispatch.exec_lua_secure,
        dispatch.window_size,
    )
}

pub(super) fn dispatch_headless_click_probe(
    dispatch: CommandDispatch,
) -> Result<(), Box<dyn std::error::Error>> {
    let Some(Commands::HeadlessClickProbe {
        panel,
        width,
        height,
    }) = dispatch.command
    else {
        unreachable!("dispatch_headless_click_probe only fires for Commands::HeadlessClickProbe");
    };
    let plan = headless_click_probe_plan(&panel)?;
    settle_headless_startup(&dispatch.env);
    sim_gui::iced_app::run_headless_named_click_probe(
        dispatch.env,
        dispatch.saved_vars,
        iced::Size::new(width as f32, height as f32),
        plan.setup_lua,
        plan.clicks,
        plan.verify_lua,
    )
    .map_err(Box::<dyn std::error::Error>::from)
}

struct HeadlessClickProbePlan<'a> {
    setup_lua: &'a str,
    clicks: &'a [sim_gui::iced_app::NamedClick<'a>],
    verify_lua: Option<&'a str>,
}

fn headless_click_probe_plan(
    panel: &str,
) -> Result<HeadlessClickProbePlan<'static>, Box<dyn std::error::Error>> {
    match panel {
        "achievements" => Ok(achievements_click_probe_plan()),
        "talents" => Ok(talents_click_probe_plan()),
        "mounts" => Ok(mounts_click_probe_plan()),
        "micromenu" => Ok(micromenu_click_probe_plan()),
        _ => Err(format!("unknown headless click probe panel: {panel}").into()),
    }
}

pub(super) fn dispatch_screenshot(mut dispatch: CommandDispatch) {
    let Some(Commands::Screenshot {
        output,
        width,
        height,
        filter,
        crop,
        png,
        dump_tree,
        quality,
        ui_scale,
    }) = dispatch.command
    else {
        unreachable!("dispatch_screenshot only fires for Commands::Screenshot");
    };
    run_screenshot(
        &mut dispatch.env,
        &mut dispatch.saved_vars,
        &dispatch.font_system,
        ScreenshotCommand {
            output,
            width,
            height,
            filter,
            crop,
            png,
            delay: dispatch.delay,
            exec_lua: dispatch.exec_lua.as_deref(),
            exec_lua_secure: dispatch.exec_lua_secure,
            dump_tree,
            quality,
            ui_scale,
        },
    );
}

pub(super) fn dispatch_dump_texture(dispatch: CommandDispatch) {
    let Some(Commands::DumpTexture {
        output,
        filter,
        frame_filter,
    }) = dispatch.command
    else {
        unreachable!("dispatch_dump_texture only fires for Commands::DumpTexture");
    };
    run_dump_texture(
        &dispatch.env,
        &dispatch.font_system,
        output,
        filter,
        frame_filter,
    );
}

fn achievements_click_probe_plan() -> HeadlessClickProbePlan<'static> {
    HeadlessClickProbePlan {
        setup_lua: r#"
            ToggleAchievementFrame()
            if not AchievementFrame or not AchievementFrame:IsShown() then
                error("AchievementFrame did not open")
            end
        "#,
        clicks: &[
            sim_gui::iced_app::NamedClick {
                frame_name: "AchievementFrameTab2",
            },
            sim_gui::iced_app::NamedClick {
                frame_name: "AchievementFrameTab1",
            },
        ],
        verify_lua: None,
    }
}

fn mounts_click_probe_plan() -> HeadlessClickProbePlan<'static> {
    HeadlessClickProbePlan {
        setup_lua: r#"
            C_AddOns.LoadAddOn("Blizzard_Collections")
            ToggleCollectionsJournal(1)
            if not MountJournal or not MountJournal:IsShown() then
                error("MountJournal did not open")
            end
            local row = MountJournal.ScrollBox:GetFrames()[2]
            if not row or not row.mountID then
                error("mount list row 2 missing or has no mountID")
            end
            __mount_probe_target_id = row.mountID
            if MountJournal.selectedMountID == __mount_probe_target_id then
                error("mount list row 2 is already selected; probe needs a selection change")
            end
            __mount_probe_log = {}
            for _, script in ipairs({ "OnMouseDown", "OnMouseUp", "OnClick" }) do
                row:HookScript(script, function(_, button)
                    table.insert(__mount_probe_log, script .. ":" .. tostring(button))
                end)
            end
        "#,
        clicks: &[sim_gui::iced_app::NamedClick {
            frame_name: "MountJournal.ScrollBox.ScrollTarget.#2",
        }],
        verify_lua: Some(
            r#"
            if MountJournal.selectedMountID ~= __mount_probe_target_id then
                error(string.format(
                    "mount selection did not switch: selected=%s want=%s row_scripts=[%s]",
                    tostring(MountJournal.selectedMountID),
                    tostring(__mount_probe_target_id),
                    table.concat(__mount_probe_log, ",")
                ))
            end
        "#,
        ),
    }
}

fn micromenu_click_probe_plan() -> HeadlessClickProbePlan<'static> {
    HeadlessClickProbePlan {
        setup_lua: r#"
            if not LFDMicroButton or not LFDMicroButton:IsShown() then
                error("LFDMicroButton missing or hidden")
            end
            print(string.format(
                "[micromenu-probe] LFD rect l=%s r=%s level=%d  Collections l=%s  Guild l=%s",
                tostring(LFDMicroButton:GetLeft()),
                tostring(LFDMicroButton:GetRight()),
                LFDMicroButton:GetFrameLevel(),
                tostring(CollectionsMicroButton and CollectionsMicroButton:GetLeft()),
                tostring(GuildMicroButton and GuildMicroButton:GetLeft())
            ))
            if PVEFrame and PVEFrame:IsShown() then
                error("PVEFrame already open; probe needs it closed")
            end
            local function rectOf(frame)
                if not frame then return "nil" end
                return string.format("(%s,%s %sx%s)",
                    tostring(frame:GetLeft()), tostring(frame:GetTop()),
                    tostring(frame:GetWidth()), tostring(frame:GetHeight()))
            end
            __micro_rects = function()
                return string.format(
                    "LFD=%s MicroMenu=%s Container=%s",
                    rectOf(LFDMicroButton), rectOf(MicroMenu), rectOf(MicroMenuContainer))
            end
            __micro_before = __micro_rects()
        "#,
        clicks: &[sim_gui::iced_app::NamedClick {
            frame_name: "LFDMicroButton",
        }],
        verify_lua: Some(
            r#"
            if not PVEFrame or not PVEFrame:IsShown() then
                error(string.format(
                    "LFDMicroButton click did not open PVEFrame; before=[%s] after=[%s]",
                    tostring(__micro_before), __micro_rects()
                ))
            end
        "#,
        ),
    }
}

fn talents_click_probe_plan() -> HeadlessClickProbePlan<'static> {
    HeadlessClickProbePlan {
        setup_lua: r#"
            ToggleTalentFrame()
            if not PlayerTalentFrame or not PlayerTalentFrame:IsShown() then
                error("PlayerTalentFrame did not open")
            end
        "#,
        clicks: &[
            sim_gui::iced_app::NamedClick {
                frame_name: "PlayerTalentFrameTab2",
            },
            sim_gui::iced_app::NamedClick {
                frame_name: "PlayerTalentFrameTab3",
            },
            sim_gui::iced_app::NamedClick {
                frame_name: "PlayerTalentFrameTab1",
            },
        ],
        verify_lua: None,
    }
}

pub(super) struct ScreenshotCommand<'a> {
    pub(super) output: PathBuf,
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) filter: Option<String>,
    pub(super) crop: Option<String>,
    pub(super) png: bool,
    pub(super) delay: Option<u64>,
    pub(super) exec_lua: Option<&'a str>,
    pub(super) exec_lua_secure: bool,
    pub(super) dump_tree: Option<Option<String>>,
    pub(super) quality: f32,
    pub(super) ui_scale: f32,
}

pub(super) fn run_screenshot(
    env: &mut WowLuaEnv,
    saved_vars: &mut Option<SavedVariablesManager>,
    font_system: &Rc<RefCell<WowFontSystem>>,
    command: ScreenshotCommand<'_>,
) {
    prepare_screenshot_env(env, saved_vars, &command);
    let (batch, glyph_atlas) = build_screenshot_batch(
        env,
        font_system,
        command.width,
        command.height,
        command.filter.as_deref(),
    );
    if let Some(dump_filter) = &command.dump_tree {
        dump_screenshot_tree(env, dump_filter.as_deref(), command.width, command.height);
    }
    log_screenshot_batch(&batch);

    let img = render_command_frame(env, &batch, &glyph_atlas, &command);
    let output = save_screenshot(&img, &command.output, command.png, command.quality);
    eprintln!(
        "Saved {}x{} screenshot to {}",
        img.width(),
        img.height(),
        output.display()
    );
}

/// Render the picture of the command and crop it. Ends the process if the render fails.
fn render_command_frame(
    env: &WowLuaEnv,
    batch: &sim_gui::render::QuadBatch,
    glyph_atlas: &sim_gui::render::GlyphAtlas,
    command: &ScreenshotCommand<'_>,
) -> image::RgbaImage {
    let frame = render_screenshot_image(env, batch, glyph_atlas, command.width, command.height);
    finish_game_screenshot(env, &frame);
    let img = frame.unwrap_or_else(|error| {
        eprintln!("Failed to render screenshot: {error}");
        std::process::exit(1);
    });
    apply_optional_crop(img, command.crop.as_deref())
}

/// A script or addon that called `Screenshot()` gets the frame that the command renders.
fn finish_game_screenshot(env: &WowLuaEnv, frame: &Result<image::RgbaImage, String>) {
    let Some(request) = env.take_screenshot_request() else {
        return;
    };
    env.complete_screenshot(request, frame.as_ref().map_err(Clone::clone));
    if let Err(error) = env.process_timers() {
        eprintln!("Failed to deliver the Screenshot() result: {error}");
    }
}

fn prepare_screenshot_env(
    env: &mut WowLuaEnv,
    saved_vars: &mut Option<SavedVariablesManager>,
    command: &ScreenshotCommand<'_>,
) {
    settle_headless_startup(env);
    env.service_headless_ui_transition(saved_vars)
        .expect("screenshot startup UI transition failed");
    env.set_screenshot_host();
    apply_ui_scale(env, command.ui_scale);
    env.set_screen_size(command.width as f32, command.height as f32);
    wow_ui_sim::debug_helpers::debug_show_game_menu(env);
    apply_delay_with_tick(env, command.delay);
    env.service_headless_ui_transition(saved_vars)
        .expect("screenshot delay UI transition failed");
    run_screenshot_exec_lua(env, command);
    env.service_headless_ui_transition(saved_vars)
        .expect("screenshot script UI transition failed");
    run_extra_update_ticks(env, 3);
    env.service_headless_ui_transition(saved_vars)
        .expect("screenshot timer UI transition failed");
}

fn run_screenshot_exec_lua(env: &WowLuaEnv, command: &ScreenshotCommand<'_>) {
    let Some(code) = command.exec_lua else {
        return;
    };
    if let Err(e) = env.exec_maybe_secure(code, command.exec_lua_secure) {
        eprintln!("[exec-lua] error: {e}");
    }
}

fn log_screenshot_batch(batch: &sim_gui::render::QuadBatch) {
    eprintln!(
        "QuadBatch: {} quads, {} texture requests",
        batch.quad_count(),
        batch.texture_requests.len()
    );
}

fn render_screenshot_image(
    env: &WowLuaEnv,
    batch: &sim_gui::render::QuadBatch,
    glyph_atlas: &sim_gui::render::GlyphAtlas,
    width: u32,
    height: u32,
) -> Result<image::RgbaImage, String> {
    let texture_manager = create_texture_manager(env);
    let mut tex_mgr = texture_manager.borrow_mut();
    let glyph_data = glyph_atlas.is_dirty().then(|| {
        let (data, size, _) = glyph_atlas.texture_data();
        (data, size)
    });
    sim_gui::render::headless::render_to_image(batch, &mut tex_mgr, width, height, glyph_data)
}

fn apply_optional_crop(img: image::RgbaImage, crop: Option<&str>) -> image::RgbaImage {
    match crop {
        Some(crop_str) => apply_crop(img, crop_str),
        None => img,
    }
}

pub(super) fn run_dump_texture(
    env: &WowLuaEnv,
    font_system: &Rc<RefCell<WowFontSystem>>,
    output: PathBuf,
    filter: Option<String>,
    frame_filter: Option<String>,
) {
    env.set_screen_size(1600.0, 1200.0);
    settle_headless_startup(env);
    let (batch, _) = build_screenshot_batch(env, font_system, 1600, 1200, frame_filter.as_deref());
    eprintln!(
        "QuadBatch: {} quads, {} tex requests",
        batch.quad_count(),
        batch.texture_requests.len()
    );
    let texture_manager = create_texture_manager(env);
    let mut tex_mgr = texture_manager.borrow_mut();
    sim_gui::dump_texture::dump_batch_textures(&batch, &mut tex_mgr, &output, filter.as_deref());
}

fn build_screenshot_batch(
    env: &WowLuaEnv,
    font_system: &Rc<RefCell<WowFontSystem>>,
    width: u32,
    height: u32,
    filter: Option<&str>,
) -> (sim_gui::render::QuadBatch, sim_gui::render::GlyphAtlas) {
    use sim_gui::iced_app::{
        RegistryQuadBatchParams, build_quad_batch_for_registry_with_quest_blobs,
    };
    use sim_gui::render::GlyphAtlas;

    let mut glyph_atlas = GlyphAtlas::new();
    let batch = {
        let mut fs = font_system.borrow_mut();
        let buckets = {
            let mut state = env.state().borrow_mut();
            sim_gui::iced_app::tooltip::prepare_tooltip_layout(&mut state);
            let _ = state.get_strata_buckets();
            state.strata_buckets.as_ref().unwrap().clone()
        };
        let state = env.state().borrow();
        glyph_atlas.follow_screen(&state);
        let tooltip_data = sim_gui::iced_app::tooltip::collect_tooltip_data(&state);
        build_quad_batch_for_registry_with_quest_blobs(
            RegistryQuadBatchParams::new(&state.widgets, (width as f32, height as f32), &buckets)
                .root_name(filter)
                .text_ctx(Some((&mut fs, &mut glyph_atlas)))
                .message_frames(Some(&state.message_frames))
                .tooltip_data(Some(&tooltip_data))
                .quest_blobs(Some(&state.quest_blobs))
                .unit_pins(Some(&wow_ui_sim::c_api::c_map::unit_pins(&state)))
                .elapsed_secs(state.clock_elapsed().as_secs_f64()),
        )
    };
    (batch, glyph_atlas)
}

fn dump_screenshot_tree(env: &WowLuaEnv, filter_key: Option<&str>, width: u32, height: u32) {
    let state = env.state().borrow();
    let addon_names: Vec<String> = state.addons.iter().map(|a| a.folder_name.clone()).collect();
    wow_ui_sim::dump::print_frame_tree(
        &state.widgets,
        &addon_names,
        None,
        filter_key,
        false,
        false,
        width as f32,
        height as f32,
    );
}

fn parse_crop(spec: &str) -> Option<(u32, u32, u32, u32)> {
    let (dims, rest) = spec.split_once('+')?;
    let (x_str, y_str) = rest.split_once('+')?;
    let (w_str, h_str) = dims.split_once('x')?;
    Some((
        w_str.parse().ok()?,
        h_str.parse().ok()?,
        x_str.parse().ok()?,
        y_str.parse().ok()?,
    ))
}

fn apply_crop(img: image::RgbaImage, crop_str: &str) -> image::RgbaImage {
    use image::GenericImageView;

    let (crop_width, crop_height, crop_x, crop_y) = parse_crop(crop_str).unwrap_or_else(|| {
        eprintln!("Invalid crop format '{}', expected WxH+X+Y", crop_str);
        std::process::exit(1);
    });
    if crop_x + crop_width > img.width() || crop_y + crop_height > img.height() {
        eprintln!("Crop region exceeds image bounds");
        std::process::exit(1);
    }
    img.view(crop_x, crop_y, crop_width, crop_height).to_image()
}

/// Write the rendered frame to `output`, losslessly with `png`, otherwise as
/// lossy WebP at `quality` (clamped to 1-100).
fn save_screenshot(img: &image::RgbaImage, output: &Path, png: bool, quality: f32) -> PathBuf {
    sim_gui::screenshot_output::save_screenshot(img, output, png, quality.clamp(1.0, 100.0))
        .unwrap_or_else(|e| {
            eprintln!("Failed to save screenshot: {e}");
            std::process::exit(1);
        })
}

fn create_texture_manager(env: &WowLuaEnv) -> Rc<RefCell<wow_ui_sim::texture::TextureManager>> {
    let class_index = env.state().borrow().player.class_index;
    let class = wow_ui_sim::lua_api::state::CLASS_LABELS
        .get((class_index - 1).max(0) as usize)
        .copied()
        .unwrap_or("Warrior");
    let texture_manager = { env.state().borrow().texture_manager() };
    let mut mgr = texture_manager.borrow_mut();
    mgr.preload_talent_textures(class_index);
    mgr.preload_talent_panel_textures(class);
    drop(mgr);
    texture_manager
}

#[cfg(test)]
mod reload_tests {
    use super::*;

    #[test]
    fn reload_ui_screenshot_owner_observes_fresh_environment() {
        let mut env = WowLuaEnv::new().unwrap();
        let command = ScreenshotCommand {
            output: PathBuf::from("unused.webp"),
            width: 800,
            height: 600,
            filter: None,
            crop: None,
            png: false,
            delay: None,
            exec_lua: Some("reload_sentinel = true; ReloadUI()"),
            exec_lua_secure: false,
            dump_tree: None,
            quality: 15.0,
            ui_scale: 1.0,
        };
        prepare_screenshot_env(&mut env, &mut None, &command);
        assert!(
            env.eval::<bool>("return reload_sentinel == nil").unwrap(),
            "screenshot must service reload before building render output"
        );
    }
}
