#[cfg(test)]
mod tests {
    use super::*;
    use crate::iced_app::update_helpers::build_hit_grid;
    use crate::iced_app::{build_hittable_rects, frame_collect::collect_hittable_frames};
    use iced::Point;
    use rustc_hash::FxHashSet;
    use std::collections::HashMap;
    use std::fs;
    use std::path::Path;
    use tempfile::tempdir;
    use wow_ui_sim::render::FrameQuadSnapshot;
    use wow_ui_sim::texture::{TextureManager, normalize_wow_path};

    fn dirty_mask(strata: usize) -> u16 {
        1u16 << strata
    }

    fn build_test_app() -> App {
        super::test_support::build_test_app()
    }

    #[test]
    fn cursor_moved_outside_canvas_publishes_mouse_leave() {
        let bounds = Rectangle::new(Point::new(10.0, 20.0), Size::new(100.0, 80.0));
        let event = mouse::Event::CursorMoved {
            position: Point::new(150.0, 40.0),
        };

        let action = handle_mouse_event(&event, bounds, mouse::Cursor::Unavailable, None)
            .expect("outside canvas movement should publish a canvas leave event");
        let (message, _, _) = action.into_inner();

        assert!(
            matches!(
                message,
                Some(Message::CanvasEvent(CanvasMessage::MouseLeave))
            ),
            "outside canvas movement should clear hover state"
        );
    }

    #[test]
    fn window_size_maps_canvas_pointer_into_game_layout() {
        let bounds = Rectangle::new(Point::new(20.0, 40.0), Size::new(1600.0, 900.0));
        let scene_size = Some(Size::new(1365.3334, 768.0));
        let position = Point::new(420.0, 490.0);
        let cursor = mouse::Cursor::Available(position);
        let moved = handle_mouse_event(
            &mouse::Event::CursorMoved { position },
            bounds,
            cursor,
            scene_size,
        )
        .unwrap();
        let pressed = handle_mouse_event(
            &mouse::Event::ButtonPressed(mouse::Button::Left),
            bounds,
            cursor,
            scene_size,
        )
        .unwrap();
        let Some(Message::CanvasEvent(CanvasMessage::MouseMove(moved))) = moved.into_inner().0
        else {
            panic!("expected a game-space pointer position");
        };
        let Some(Message::CanvasEvent(CanvasMessage::MouseDown(pressed))) = pressed.into_inner().0
        else {
            panic!("expected a game-space button position");
        };
        assert_eq!(moved, Point::new(341.33334, 384.0));
        assert_eq!(pressed, moved);
    }

    #[test]
    fn canvas_routes_outside_releases_in_both_modes() {
        let bounds = Rectangle::new(Point::new(20.0, 40.0), Size::new(1600.0, 900.0));
        let fixed_scene = Some(Size::new(1365.3334, 768.0));
        let letterbox_cursor = mouse::Cursor::Available(Point::new(15.0, 200.0));
        let position = Point::new(100.0, 100.0);
        let covered = mouse::Cursor::Levitating(position);
        for scene_size in [None, fixed_scene] {
            for cursor in [letterbox_cursor, covered, mouse::Cursor::Unavailable] {
                for button in [mouse::Button::Left, mouse::Button::Right] {
                    let event = mouse::Event::ButtonReleased(button);
                    let message = handle_mouse_event(&event, bounds, cursor, scene_size)
                        .unwrap()
                        .into_inner()
                        .0;
                    assert!(matches!(
                        (button, message),
                        (
                            mouse::Button::Left,
                            Some(Message::CanvasEvent(CanvasMessage::MouseUpOutside))
                        ) | (
                            mouse::Button::Right,
                            Some(Message::CanvasEvent(CanvasMessage::RightMouseUpOutside))
                        )
                    ));
                }
            }
        }

        let event = mouse::Event::CursorMoved { position };
        let message = handle_mouse_event(&event, bounds, covered, fixed_scene)
            .unwrap()
            .into_inner()
            .0;
        assert!(matches!(
            message,
            Some(Message::CanvasEvent(CanvasMessage::MouseLeave))
        ));
    }

    #[test]
    fn window_unfocused_publishes_mouse_leave() {
        let app = build_test_app();
        let mut shader_state = ();
        let action = <&App as shader::Program<Message>>::update(
            &&app,
            &mut shader_state,
            &Event::Window(window::Event::Unfocused),
            Rectangle::new(Point::ORIGIN, Size::new(100.0, 80.0)),
            mouse::Cursor::Unavailable,
        )
        .expect("window unfocus should publish a canvas leave event");
        let (message, _, _) = action.into_inner();

        assert!(
            matches!(
                message,
                Some(Message::CanvasEvent(CanvasMessage::MouseLeave))
            ),
            "window unfocus should clear hover state"
        );
    }

    #[test]
    fn format_texture_preload_log_reports_budget_reason_and_samples() {
        let log = format_texture_preload_log(&TexturePreloadPassTelemetry {
            elapsed: std::time::Duration::from_millis(26),
            budget: Some(std::time::Duration::from_millis(25)),
            queued: 2,
            loaded: 1,
            remaining: 1,
            remaining_sample: vec!["queued-a".to_string()],
            pending: true,
        });

        assert!(log.contains("elapsed=26.000ms"));
        assert!(log.contains("budget_ms=25.000"));
        assert!(log.contains("queued=2"));
        assert!(log.contains("loaded=1"));
        assert!(log.contains("remaining=1"));
        assert!(log.contains("pending=true"));
        assert!(log.contains("reason=queued_budget"));
        assert!(log.contains("sample=queued-a"));
    }

    #[test]
    fn texture_preload_reason_reports_complete_after_queue_drains() {
        assert_eq!(
            texture_preload_reason(&TexturePreloadPassTelemetry::default()),
            "complete"
        );
    }

    fn file_data_id_to_wow_path(file_data_id: u32) -> Option<String> {
        let path = wow_ui_sim::manifest_interface_data::get_texture_path(file_data_id)?;
        Some(format!("Interface\\{}", path.replace('/', "\\")))
    }

    fn first_map_with_art_and_overlay_paths() -> Option<(u32, String, String)> {
        let mut texture_manager = TextureManager::new();
        for map_id in 1..=10_000 {
            let Some((art_paths, overlay_paths)) = map_preload_paths(map_id) else {
                continue;
            };
            if all_paths_loadable(&mut texture_manager, &art_paths, &overlay_paths) {
                return Some((map_id, art_paths[0].clone(), overlay_paths[0].clone()));
            }
        }
        None
    }

    fn map_preload_paths(map_id: u32) -> Option<(Vec<String>, Vec<String>)> {
        let art_paths: Vec<_> = wow_ui_sim::map_art::get_map_art(map_id)?
            .tiles
            .iter()
            .flat_map(|tiles| tiles.iter().copied())
            .filter_map(file_data_id_to_wow_path)
            .collect();
        let overlay_paths: Vec<_> = wow_ui_sim::map_exploration::get_overlays_for_map(map_id)?
            .iter()
            .flat_map(|overlay| overlay.file_data_ids.iter().copied())
            .filter_map(file_data_id_to_wow_path)
            .collect();
        (!art_paths.is_empty() && !overlay_paths.is_empty()).then_some((art_paths, overlay_paths))
    }

    fn all_paths_loadable(
        texture_manager: &mut TextureManager,
        art_paths: &[String],
        overlay_paths: &[String],
    ) -> bool {
        art_paths.iter().chain(overlay_paths.iter()).all(|path| {
            preload_texture_request_source(texture_manager, path);
            texture_manager.is_cached(path)
        })
    }

    fn write_test_texture(base: &Path, wow_path: &str, color: [u8; 4]) {
        let normalized = normalize_wow_path(wow_path);
        let relative = normalized
            .strip_prefix("Interface/")
            .unwrap_or(normalized.as_str());
        let file_path = base.join(format!("{relative}.webp"));
        if let Some(parent) = file_path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        let image = image::RgbaImage::from_pixel(4, 4, image::Rgba(color));
        image.save(&file_path).unwrap();
    }

    fn rebuild_after_widget_dirty(app: &App, size: Size) -> u16 {
        let (dirty_mask, dirty_ids) = app
            .env
            .borrow()
            .state()
            .borrow()
            .widgets
            .take_render_dirty_with_ids();
        app.mark_strata_dirty(dirty_mask);
        app.merge_pending_dirty_ids(dirty_ids);
        app.rebuild_dirty_strata(size, dirty_mask)
    }

    fn texture_request_alphas(app: &App, needle: &str) -> Vec<f32> {
        let mut alphas = Vec::new();
        let strata = app.cached_strata_quads.borrow();
        for batch in strata.iter().flatten() {
            for request in &batch.texture_requests {
                if !request.path.contains(needle) {
                    continue;
                }
                let start = request.vertex_start as usize;
                let end = start + request.vertex_count as usize;
                alphas.extend(
                    batch.vertices[start..end]
                        .iter()
                        .map(|vertex| vertex.color[3]),
                );
            }
        }
        alphas
    }

    fn snapshot_texture_alphas(app: &App, frame_id: u64) -> Vec<f32> {
        let mut alphas = Vec::new();
        let snapshots = app.cached_frame_snapshots.borrow();
        for snapshot in snapshots.iter().flatten() {
            let Some(snapshot) = snapshot.get(&frame_id) else {
                continue;
            };
            for request in &snapshot.texture_requests {
                let start = request.vertex_start as usize;
                let end = start + request.vertex_count as usize;
                alphas.extend(
                    snapshot.vertices[start..end]
                        .iter()
                        .map(|vertex| vertex.color[3]),
                );
            }
        }
        alphas
    }

    fn snapshot_texture_paths(app: &App, frame_id: u64) -> Vec<String> {
        let mut paths = Vec::new();
        let snapshots = app.cached_frame_snapshots.borrow();
        for snapshot in snapshots.iter().flatten() {
            let Some(snapshot) = snapshot.get(&frame_id) else {
                continue;
            };
            paths.extend(
                snapshot
                    .texture_requests
                    .iter()
                    .map(|request| request.path.clone()),
            );
        }
        paths
    }

    fn overlay_texture_request_count(app: &App) -> usize {
        app.build_overlay().texture_requests.len()
    }

    #[test]
    fn cursor_talent_icon_renders_in_overlay() {
        // Camelot 70707: Holy Power (134816) and Sanctified Light (134817).
        let definition_ids: &[u32] = if cfg!(feature = "client-wowforever") {
            &[134816, 134817]
        } else {
            &[137759]
        };
        let mut app = build_test_app();
        app.mouse_position = Some(Point::new(48.0, 48.0));
        let mut icons = Vec::new();
        for &talent_id in definition_ids {
            app.env.borrow().state().borrow_mut().cursor_item =
                Some(wow_ui_sim::lua_api::state::CursorInfo::Talent {
                    talent_id,
                    pvp: false,
                });
            let overlay = app.build_overlay();
            assert_eq!(
                overlay.texture_requests.len(),
                2,
                "talent icon plus pointer"
            );
            assert_ne!(overlay.texture_requests[0].path, r"Interface\Cursor\Point");
            assert_eq!(overlay.texture_requests[1].path, r"Interface\Cursor\Point");
            icons.push(overlay.texture_requests[0].path.clone());
        }
        if cfg!(feature = "client-wowforever") {
            assert_ne!(icons[0], icons[1]);
        }
    }

    #[test]
    fn cursor_overlay_uses_sim_mouse_position_when_app_position_is_empty() {
        let app = build_test_app();
        {
            let env = app.env.borrow();
            let mut state = env.state().borrow_mut();
            state.set_mouse_position(Some((72.0, 72.0)));
            state.cursor_item =
                Some(wow_ui_sim::lua_api::state::CursorInfo::Spell { spell_id: 19750 });
        }
        let overlay = app.build_overlay();
        assert_eq!(overlay.texture_requests.len(), 2, "spell icon plus pointer");
    }

    #[test]
    fn cursor_overlay_is_last_in_screenshot_batch() {
        let mut app = build_test_app();
        app.mouse_position = Some(Point::new(48.0, 48.0));
        app.env.borrow().state().borrow_mut().cursor_item =
            Some(wow_ui_sim::lua_api::state::CursorInfo::Spell { spell_id: 19750 });
        let overlay = app.build_overlay();
        let (screenshot, _) = app.build_screenshot_batch(128, 128, None);
        let cursor_request = screenshot
            .texture_requests
            .last()
            .expect("screenshot pointer");
        assert_eq!(cursor_request.path, r"Interface\Cursor\Point");
        let overlay_vertices = overlay.vertices.len();
        let screenshot_positions: Vec<_> = screenshot.vertices
            [screenshot.vertices.len() - overlay_vertices..]
            .iter()
            .map(|vertex| vertex.position)
            .collect();
        let overlay_positions: Vec<_> = overlay
            .vertices
            .iter()
            .map(|vertex| vertex.position)
            .collect();
        assert_eq!(
            screenshot_positions, overlay_positions,
            "cursor overlay must follow screenshot UI quads"
        );
    }

    fn mark_frames_dirty(app: &App, frame_ids: &[u64]) {
        let env = app.env.borrow();
        let state = env.state().borrow();
        for frame_id in frame_ids {
            state.widgets.mark_visual_dirty(*frame_id);
        }
    }

    fn rebuild_hittable_cache(app: &App, size: Size) {
        let env = app.env.borrow();
        let mut state = env.state().borrow_mut();
        state.ensure_layout_rects();
        let grid = build_hit_grid(&mut state, size.width, size.height);
        *app.cached_hittable.borrow_mut() = Some(grid);
    }

    #[test]
    fn scaled_frames_scale_hit_rect_insets() {
        let app = build_test_app();
        app.env
            .borrow()
            .exec(
                r#"
                ScaledHitInsetButton = CreateFrame("Button", "ScaledHitInsetButton", UIParent)
                ScaledHitInsetButton:SetSize(32, 32)
                ScaledHitInsetButton:SetScale(0.625)
                ScaledHitInsetButton:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 100, -100)
                ScaledHitInsetButton:EnableMouse(true)
                ScaledHitInsetButton:SetHitRectInsets(6, 6, 7, 7)
            "#,
            )
            .expect("scaled hit inset frame setup should succeed");

        let env = app.env.borrow();
        let mut state = env.state().borrow_mut();
        state.ensure_layout_rects();
        let strata_buckets = state
            .get_strata_buckets()
            .expect("visible strata buckets should exist")
            .clone();
        let frame_id = state
            .widgets
            .get_id_by_name("ScaledHitInsetButton")
            .expect("scaled hit inset button should exist");
        let collected = collect_hittable_frames(&state.widgets, &strata_buckets);
        let hittable = build_hittable_rects(&collected, &state.widgets);
        let (_, rect, _) = hittable
            .iter()
            .find(|(id, _, _)| *id == frame_id)
            .expect("scaled hit inset button should be hittable");

        assert_eq!(rect.width, 12.5);
        assert_eq!(rect.height, 11.25);
    }

    #[test]
    fn cached_button_normal_texture_alpha_restores_after_hover_hide() {
        let temp_dir = tempdir().unwrap();
        let normal_path = "Interface/Buttons/UI-Panel-Button-Up";
        write_test_texture(temp_dir.path(), normal_path, [0xaa, 0x22, 0x22, 0xff]);

        let app = build_test_app();
        app.env
            .borrow()
            .exec(
                r#"
                CachedHoverButton = CreateFrame("Button", "CachedHoverButton", UIParent)
                CachedHoverButton:SetSize(100, 40)
                CachedHoverButton:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 20, -20)
                CachedHoverButton:SetNormalTexture("Interface/Buttons/UI-Panel-Button-Up")
            "#,
            )
            .expect("cached hover button setup should succeed");

        let size = Size::new(320.0, 240.0);
        *app.pending_dirty_ids.borrow_mut() = None;
        app.mark_all_strata_dirty();
        app.rebuild_dirty_strata(size, app.strata_dirty.get());

        let initial_alphas = texture_request_alphas(&app, "UI-Panel-Button-Up");
        assert!(
            initial_alphas.contains(&1.0),
            "initial normal texture should render opaque"
        );

        app.env
            .borrow()
            .exec("CachedHoverButton:GetNormalTexture():SetAlpha(0)")
            .expect("normal texture should hide");
        rebuild_after_widget_dirty(&app, size);
        let hidden_alphas = texture_request_alphas(&app, "UI-Panel-Button-Up");
        assert!(
            hidden_alphas.iter().all(|alpha| *alpha == 0.0),
            "normal texture should render transparent while hover code hides it"
        );

        app.env
            .borrow()
            .exec("CachedHoverButton:GetNormalTexture():SetAlpha(1)")
            .expect("normal texture should restore");
        rebuild_after_widget_dirty(&app, size);
        let restored_alphas = texture_request_alphas(&app, "UI-Panel-Button-Up");
        assert!(
            restored_alphas.contains(&1.0),
            "normal texture should render opaque again after OnLeave restores alpha"
        );
    }

    #[test]
    fn cached_button_state_texture_restores_normal_after_hover() {
        let mut app = build_test_app();
        app.env
            .borrow()
            .exec(
                r#"
                CachedMicroButton = CreateFrame("Button", "CachedMicroButton", UIParent)
                CachedMicroButton:SetSize(32, 40)
                CachedMicroButton:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 20, -20)
                CachedMicroButton:SetNormalAtlas("UI-HUD-MicroMenu-Professions-Up")
                CachedMicroButton:SetHighlightAtlas("UI-HUD-MicroMenu-Professions-Mouseover", "BLEND")
            "#,
            )
            .expect("cached micro button setup should succeed");

        let (button_id, normal_id, highlight_id) = {
            let env = app.env.borrow();
            let state = env.state().borrow();
            let button = state
                .widgets
                .get_by_name("CachedMicroButton")
                .expect("cached micro button should exist");
            let normal_id = *button
                .children_keys
                .get("NormalTexture")
                .expect("normal texture child should exist");
            let highlight_id = *button
                .children_keys
                .get("HighlightTexture")
                .expect("highlight texture child should exist");
            let normal = state
                .widgets
                .get(normal_id)
                .expect("normal texture child should resolve");
            assert_eq!(
                normal.atlas_tex_coords,
                normal.file_tex_coords(),
                "button SetNormalAtlas should preserve atlas sub-region metadata on the child texture",
            );
            (button.id, normal_id, highlight_id)
        };

        let size = Size::new(320.0, 240.0);
        *app.pending_dirty_ids.borrow_mut() = None;
        app.mark_all_strata_dirty();
        app.rebuild_dirty_strata(size, app.strata_dirty.get());

        app.env
            .borrow()
            .exec("CachedMicroButton:GetNormalTexture():SetAlpha(0)")
            .expect("normal texture should hide on hover");
        {
            app.env.borrow().state().borrow_mut().hovered_frame = Some(button_id);
        }
        app.hovered_frame = Some(button_id);
        mark_frames_dirty(&app, &[button_id, normal_id, highlight_id]);
        rebuild_after_widget_dirty(&app, size);
        let hovered_overlay_requests = overlay_texture_request_count(&app);
        assert!(
            hovered_overlay_requests > 0,
            "hover should emit the highlight texture through the overlay batch \
             (append_hover_highlight)"
        );

        app.env
            .borrow()
            .exec("CachedMicroButton:GetNormalTexture():SetAlpha(1)")
            .expect("normal texture should restore after hover");
        {
            app.env.borrow().state().borrow_mut().hovered_frame = None;
        }
        app.hovered_frame = None;
        mark_frames_dirty(&app, &[button_id, normal_id, highlight_id]);
        rebuild_after_widget_dirty(&app, size);

        assert!(
            snapshot_texture_alphas(&app, normal_id).contains(&1.0),
            "leaving hover should re-emit the normal texture at full alpha"
        );
        assert!(
            snapshot_texture_paths(&app, normal_id)
                .iter()
                .any(|path| path.contains("@crop:")),
            "restored normal texture should render through an isolated atlas crop"
        );
        let unhovered_overlay_requests = overlay_texture_request_count(&app);
        assert!(
            unhovered_overlay_requests < hovered_overlay_requests,
            "leaving hover should drop highlight texture requests from the overlay batch \
             (was {hovered_overlay_requests}, now {unhovered_overlay_requests})"
        );
    }

    #[test]
    fn mouse_leave_rebuild_restores_button_normal_texture() {
        let mut app = build_test_app();
        app.env
            .borrow()
            .exec(
                r#"
                MouseLeaveMicroButton = CreateFrame("Button", "MouseLeaveMicroButton", UIParent)
                MouseLeaveMicroButton:SetSize(32, 40)
                MouseLeaveMicroButton:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 20, -20)
                MouseLeaveMicroButton:SetNormalAtlas("UI-HUD-MicroMenu-Professions-Up")
                MouseLeaveMicroButton:SetHighlightAtlas("UI-HUD-MicroMenu-Professions-Mouseover", "BLEND")
                MouseLeaveMicroButton:SetScript("OnEnter", function(self)
                    self:GetNormalTexture():SetAlpha(0)
                end)
                MouseLeaveMicroButton:SetScript("OnLeave", function(self)
                    self:GetNormalTexture():SetAlpha(1)
                end)
            "#,
            )
            .expect("mouse-leave micro button setup should succeed");

        let normal_id = {
            let env = app.env.borrow();
            let state = env.state().borrow();
            let button = state
                .widgets
                .get_by_name("MouseLeaveMicroButton")
                .expect("mouse-leave micro button should exist");
            let normal_id = *button
                .children_keys
                .get("NormalTexture")
                .expect("normal texture child should exist");
            let _ = *button
                .children_keys
                .get("HighlightTexture")
                .expect("highlight texture child should exist");
            normal_id
        };

        let size = Size::new(320.0, 240.0);
        app.mark_all_strata_dirty();
        app.rebuild_dirty_strata(size, app.strata_dirty.get());

        app.handle_mouse_move(Point::new(30.0, 40.0));
        app.rebuild_dirty_strata(size, app.strata_dirty.get());
        let hovered_overlay_requests = overlay_texture_request_count(&app);
        assert!(
            hovered_overlay_requests > 0,
            "hover should emit the highlight texture through the overlay batch \
             (append_hover_highlight) on the real mouse path"
        );

        app.handle_mouse_leave();
        app.rebuild_dirty_strata(size, app.strata_dirty.get());
        assert!(
            snapshot_texture_alphas(&app, normal_id).contains(&1.0),
            "mouse leave should re-emit the normal texture after OnLeave restores alpha"
        );
        let unhovered_overlay_requests = overlay_texture_request_count(&app);
        assert!(
            unhovered_overlay_requests < hovered_overlay_requests,
            "mouse leave should drop highlight texture requests from the overlay batch \
             (was {hovered_overlay_requests}, now {unhovered_overlay_requests})"
        );
    }

    #[test]
    fn mouse_up_rebuild_restores_pressed_button_normal_texture() {
        let mut app = build_test_app();
        app.env
            .borrow()
            .exec(
                r#"
                PressedMicroButton = CreateFrame("Button", "PressedMicroButton", UIParent)
                PressedMicroButton:SetSize(32, 40)
                PressedMicroButton:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 20, -20)
                PressedMicroButton:EnableMouse(true)
                PressedMicroButton:SetNormalAtlas("UI-HUD-MicroMenu-SpecTalents-Up")
                PressedMicroButton:SetPushedAtlas("UI-HUD-MicroMenu-SpecTalents-Down")
            "#,
            )
            .expect("pressed micro button setup should succeed");

        let (normal_id, pushed_id) = {
            let env = app.env.borrow();
            let state = env.state().borrow();
            let button = state
                .widgets
                .get_by_name("PressedMicroButton")
                .expect("pressed micro button should exist");
            let normal_id = *button
                .children_keys
                .get("NormalTexture")
                .expect("normal texture child should exist");
            let pushed_id = *button
                .children_keys
                .get("PushedTexture")
                .expect("pushed texture child should exist");
            (normal_id, pushed_id)
        };

        let size = Size::new(320.0, 240.0);
        app.screen_size.set(size);
        app.mark_all_strata_dirty();
        app.rebuild_dirty_strata(size, app.strata_dirty.get());
        rebuild_hittable_cache(&app, size);

        let click_pos = Point::new(30.0, 40.0);
        app.handle_mouse_down(click_pos);
        app.rebuild_dirty_strata(size, app.strata_dirty.get());
        assert!(
            snapshot_texture_alphas(&app, normal_id).is_empty(),
            "pressed button should remove the normal texture snapshot"
        );
        assert!(
            snapshot_texture_alphas(&app, pushed_id).contains(&1.0),
            "pressed button should emit the pushed texture snapshot"
        );

        app.handle_mouse_up(click_pos);
        app.rebuild_dirty_strata(size, app.strata_dirty.get());
        assert!(
            snapshot_texture_alphas(&app, normal_id).contains(&1.0),
            "mouse up should dirty and re-emit the normal texture snapshot"
        );
        assert!(
            snapshot_texture_alphas(&app, pushed_id).is_empty(),
            "mouse up should remove the pushed texture snapshot"
        );
    }

    /// The mouse sets the same state as SetButtonState; its second argument keeps the state.
    #[test]
    fn a_mouse_press_changes_the_button_state_unless_lua_locked_it() {
        let mut app = build_test_app();
        let run = |app: &App, code: &str| app.env.borrow().exec(code).expect(code);
        run(
            &app,
            r#"
            PressStateButton = CreateFrame("Button", "PressStateButton", UIParent)
            PressStateButton:SetSize(32, 40)
            PressStateButton:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 20, -20)
            PressStateButton:SetNormalTexture("Interface\\Buttons\\WHITE8X8")
            PressStateButton:SetPushedTexture("Interface\\Buttons\\WHITE8X8")
            function ExpectState(state, normal, pushed)
                local b = PressStateButton
                assert(b:GetButtonState() == state, b:GetButtonState())
                assert(b:GetNormalTexture():IsShown() == normal)
                assert(b:GetPushedTexture():IsShown() == pushed)
            end
        "#,
        );
        let size = Size::new(320.0, 240.0);
        app.screen_size.set(size);
        app.mark_all_strata_dirty();
        app.rebuild_dirty_strata(size, app.strata_dirty.get());
        rebuild_hittable_cache(&app, size);

        let click_pos = Point::new(30.0, 40.0);
        app.handle_mouse_down(click_pos);
        run(&app, "ExpectState('PUSHED', false, true)");
        app.handle_mouse_up(click_pos);
        run(&app, "ExpectState('NORMAL', true, false)");

        run(&app, "PressStateButton:SetButtonState('PUSHED', true)");
        app.handle_mouse_down(click_pos);
        app.handle_mouse_up(click_pos);
        run(&app, "ExpectState('PUSHED', false, true)");

        run(&app, "PressStateButton:Disable() PressStateButton:Enable()");
        app.handle_mouse_down(click_pos);
        run(&app, "ExpectState('PUSHED', false, true)");
        app.handle_mouse_up(click_pos);
        run(&app, "ExpectState('NORMAL', true, false)");
    }

    #[test]
    fn mouse_leave_clears_pressed_button_texture_state() {
        let mut app = build_test_app();
        app.env
            .borrow()
            .exec(
                r#"
                PressedLeaveMicroButton = CreateFrame("Button", "PressedLeaveMicroButton", UIParent)
                PressedLeaveMicroButton:SetSize(32, 40)
                PressedLeaveMicroButton:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 20, -20)
                PressedLeaveMicroButton:EnableMouse(true)
                PressedLeaveMicroButton:SetNormalAtlas("UI-HUD-MicroMenu-SpecTalents-Up")
                PressedLeaveMicroButton:SetPushedAtlas("UI-HUD-MicroMenu-SpecTalents-Down")
            "#,
            )
            .expect("pressed leave micro button setup should succeed");

        let normal_id = {
            let env = app.env.borrow();
            let state = env.state().borrow();
            let button = state
                .widgets
                .get_by_name("PressedLeaveMicroButton")
                .expect("pressed leave micro button should exist");
            *button
                .children_keys
                .get("NormalTexture")
                .expect("normal texture child should exist")
        };

        let size = Size::new(320.0, 240.0);
        app.screen_size.set(size);
        app.mark_all_strata_dirty();
        app.rebuild_dirty_strata(size, app.strata_dirty.get());
        rebuild_hittable_cache(&app, size);

        app.handle_mouse_down(Point::new(30.0, 40.0));
        app.rebuild_dirty_strata(size, app.strata_dirty.get());
        app.handle_mouse_leave();
        app.rebuild_dirty_strata(size, app.strata_dirty.get());

        assert!(
            app.pressed_frame.is_none(),
            "mouse leave should clear the app pressed target"
        );
        assert!(
            snapshot_texture_alphas(&app, normal_id).contains(&1.0),
            "mouse leave should dirty and restore the normal texture snapshot"
        );
    }

    fn snapshot_vertex_alphas(app: &App, frame_id: u64) -> Vec<f32> {
        app.cached_frame_snapshots
            .borrow()
            .iter()
            .flatten()
            .filter_map(|snapshots| snapshots.get(&frame_id))
            .flat_map(|snapshot| snapshot.vertices.iter().map(|vertex| vertex.color[3]))
            .collect()
    }

    fn create_zero_alpha_texture(app: &App) -> u64 {
        app.env
            .borrow()
            .exec(
                r#"
                local parent = CreateFrame('Frame', nil, UIParent)
                parent:SetFrameStrata('TOOLTIP')
                parent:SetAllPoints()
                parent:SetAlpha(0.5)
                parent:CreateTexture('DirtyGradient')
                DirtyGradient:SetAllPoints()
                DirtyGradient:SetColorTexture(1, 1, 1)
                DirtyGradient:SetAlpha(0)
                "#,
            )
            .unwrap();
        app.env
            .borrow()
            .state()
            .borrow()
            .widgets
            .get_id_by_name("DirtyGradient")
            .unwrap()
    }

    fn assert_gradient_rebuilds_strata(app: &App, texture_id: u64, size: Size) {
        rebuild_after_widget_dirty(app, size);
        let strata_index = wow_ui_sim::widget::FrameStrata::Tooltip.as_index();
        assert!(
            snapshot_vertex_alphas(app, texture_id).is_empty(),
            "the zero-alpha texture must not be in the GUI strata cache"
        );

        app.env
            .borrow()
            .exec("DirtyGradient:SetGradient('HORIZONTAL', CreateColor(1,0,0,1), CreateColor(0,1,0,1))")
            .unwrap();
        let rebuilt = rebuild_after_widget_dirty(app, size);
        assert_ne!(
            rebuilt & dirty_mask(strata_index),
            0,
            "the gradient must keep its strata dirty for the GUI rebuild"
        );
        let alphas = snapshot_vertex_alphas(app, texture_id);
        assert!(
            !alphas.is_empty(),
            "the gradient must enter the GUI strata cache"
        );
        assert!(
            alphas.iter().all(|alpha| (alpha - 0.5).abs() < 0.01),
            "the gradient must inherit half parent alpha: {alphas:?}"
        );
    }

    #[test]
    fn dirty_strata_rebuilds_for_gradient_with_zero_stored_alpha() {
        let app = build_test_app();
        let texture_id = create_zero_alpha_texture(&app);
        assert_gradient_rebuilds_strata(&app, texture_id, Size::new(320.0, 240.0));
    }

    /// The left edge of the drawn masked square in the GUI strata cache.
    fn masked_square_left_edge(app: &App) -> f32 {
        let strata = app.cached_strata_quads.borrow();
        let vertices = strata
            .iter()
            .flatten()
            .flat_map(|batch| crate::iced_app::issue90_line_tests::drawn(batch, 0.25))
            .collect::<Vec<_>>();
        crate::iced_app::issue90_line_tests::bounds(&vertices)[0]
    }

    #[test]
    fn a_changed_mask_redraws_the_cached_region_it_cuts() {
        let app = build_test_app();
        app.env
            .borrow()
            .exec(
                r#"
                CutOwner = CreateFrame('Frame', nil, UIParent)
                CutOwner:SetFrameStrata('TOOLTIP')
                CutOwner:SetAllPoints()
                local texture = CutOwner:CreateTexture()
                texture:SetColorTexture(0.25, 0.6, 1, 1)
                texture:SetSize(20, 20)
                texture:SetPoint('TOPLEFT', CutOwner, 'TOPLEFT', 10, -10)
                CutMask = CutOwner:CreateMaskTexture()
                CutMask:SetTexture('Interface\\CharacterFrame\\TempPortraitAlphaMask')
                CutMask:SetSize(100, 100)
                CutMask:SetPoint('TOPLEFT', CutOwner, 'TOPLEFT', 15, 0)
                texture:AddMaskTexture(CutMask)
                "#,
            )
            .unwrap();
        let changes = [
            ("", 15.0),
            ("CutMask:Hide()", 10.0),
            ("CutMask:Show()", 15.0),
            (
                "CutMask:SetPoint('TOPLEFT', CutOwner, 'TOPLEFT', 18, 0)",
                18.0,
            ),
        ];
        for (change, left) in changes {
            app.env.borrow().exec(change).unwrap();
            rebuild_after_widget_dirty(&app, Size::new(320.0, 240.0));
            let drawn_left = masked_square_left_edge(&app);
            assert!((drawn_left - left).abs() < 0.01, "{change}: {drawn_left}");
        }
    }

    #[test]
    fn prune_irrelevant_dirty_strata_skips_cached_strata_without_bucket_or_snapshot_hits() {
        let registry = wow_ui_sim::widget::WidgetRegistry::new();
        let dirty_ids = FxHashSet::from_iter([99_u64]);
        let buckets = vec![vec![1_u64, 2_u64]];
        let cached = std::array::from_fn(|i| (i == 0).then(|| Arc::new(QuadBatch::new())));
        let snapshots = std::array::from_fn(|i| {
            (i == 0).then(|| HashMap::from([(1_u64, FrameQuadSnapshot::default())]))
        });

        let pruned = prune_irrelevant_dirty_strata(
            dirty_mask(0),
            Some(&dirty_ids),
            &registry,
            Some(&buckets),
            &cached,
            &snapshots,
        );

        assert_eq!(
            pruned, 0,
            "irrelevant dirty ids should not rebuild cached strata"
        );
    }

    #[test]
    fn prune_irrelevant_dirty_strata_keeps_strata_when_snapshot_must_be_removed() {
        let registry = wow_ui_sim::widget::WidgetRegistry::new();
        let dirty_ids = FxHashSet::from_iter([3_u64]);
        let buckets = vec![vec![1_u64, 2_u64]];
        let cached = std::array::from_fn(|i| (i == 0).then(|| Arc::new(QuadBatch::new())));
        let snapshots = std::array::from_fn(|i| {
            (i == 0).then(|| HashMap::from([(3_u64, FrameQuadSnapshot::default())]))
        });

        let pruned = prune_irrelevant_dirty_strata(
            dirty_mask(0),
            Some(&dirty_ids),
            &registry,
            Some(&buckets),
            &cached,
            &snapshots,
        );

        assert_eq!(
            pruned,
            dirty_mask(0),
            "dirty frames with cached snapshots still need a rebuild to clear old quads"
        );
    }

    #[test]
    fn prune_irrelevant_dirty_strata_keeps_strata_when_bucket_contains_dirty_frame() {
        let registry = wow_ui_sim::widget::WidgetRegistry::new();
        let dirty_ids = FxHashSet::from_iter([2_u64]);
        let buckets = vec![vec![1_u64, 2_u64]];
        let cached = std::array::from_fn(|i| (i == 0).then(|| Arc::new(QuadBatch::new())));
        let snapshots = std::array::from_fn(|i| {
            (i == 0).then(|| HashMap::from([(1_u64, FrameQuadSnapshot::default())]))
        });

        let pruned = prune_irrelevant_dirty_strata(
            dirty_mask(0),
            Some(&dirty_ids),
            &registry,
            Some(&buckets),
            &cached,
            &snapshots,
        );

        assert_eq!(
            pruned,
            dirty_mask(0),
            "dirty frames still present in the bucket must rebuild that strata"
        );
    }

    #[test]
    fn rebuild_dirty_strata_skips_irrelevant_cached_strata() {
        let app = build_test_app();
        app.cached_strata_quads.borrow_mut()[0] = Some(Arc::new(QuadBatch::new()));
        app.cached_frame_snapshots.borrow_mut()[0] =
            Some(HashMap::from([(1_u64, FrameQuadSnapshot::default())]));
        *app.pending_dirty_ids.borrow_mut() = Some(rustc_hash::FxHashSet::from_iter([99_u64]));
        app.env.borrow().state().borrow_mut().strata_buckets = Some(vec![vec![1_u64, 2_u64]]);

        let rebuilt = app.rebuild_dirty_strata(Size::new(64.0, 64.0), dirty_mask(0));

        assert_eq!(
            rebuilt, 0,
            "irrelevant dirty ids should short-circuit cached strata rebuilds"
        );
    }

    #[test]
    fn rebuild_dirty_strata_resets_consumed_full_rebuild_sentinel() {
        let app = build_test_app();
        app.pending_dirty_ids.borrow_mut().take();

        let _ = app.rebuild_dirty_strata(Size::new(64.0, 64.0), dirty_mask(0));

        let pending = app.pending_dirty_ids.borrow();
        assert!(
            pending.as_ref().is_some_and(FxHashSet::is_empty),
            "after consuming a full-rebuild sentinel, pending dirty IDs must reset to an empty concrete set"
        );
    }

    #[test]
    fn consumed_full_rebuild_sentinel_preserves_next_incremental_fast_path() {
        let app = build_test_app();
        app.cached_strata_quads.borrow_mut()[0] = Some(Arc::new(QuadBatch::new()));
        app.cached_frame_snapshots.borrow_mut()[0] =
            Some(HashMap::from([(1_u64, FrameQuadSnapshot::default())]));
        app.env.borrow().state().borrow_mut().strata_buckets = Some(vec![vec![1_u64, 2_u64]]);

        app.pending_dirty_ids.borrow_mut().take();
        let first = app.rebuild_dirty_strata(Size::new(64.0, 64.0), dirty_mask(0));
        assert_eq!(
            first,
            dirty_mask(0),
            "consuming a full-rebuild sentinel should allow one full rebuild pass"
        );

        app.merge_pending_dirty_ids(Some(FxHashSet::from_iter([99_u64])));
        let second = app.rebuild_dirty_strata(Size::new(64.0, 64.0), dirty_mask(0));
        assert_eq!(
            second, 0,
            "after the sentinel is consumed, unrelated dirty IDs must still prune cached strata rebuilds"
        );
    }

    include!("render_map_tests.rs");
    include!("render_strata_move_tests.rs");
}

#[cfg(test)]
#[path = "render/pending_texture_tests.rs"]
mod pending_texture_tests;
