#[cfg(test)]
mod hit_grid_tests {
    use super::*;
    use iced::Point;
    use rustc_hash::FxHashSet;

    fn dirty_mask(strata: usize) -> u16 {
        1u16 << strata
    }

    fn build_test_app() -> App {
        super::test_support::build_test_app()
    }

    #[test]
    fn scroll_offsets_move_cached_hit_target_without_moving_chrome_or_logical_rect() {
        let app = build_test_app();
        app.env
            .borrow()
            .exec(
                r#"
                ScrollHitViewport = CreateFrame("ScrollFrame", "ScrollHitViewport", UIParent)
                ScrollHitViewport:SetSize(100, 100)
                ScrollHitViewport:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 20, -20)
                local child = CreateFrame("Frame", nil, ScrollHitViewport)
                child:SetSize(200, 200)
                child:SetPoint("TOPLEFT", ScrollHitViewport, "TOPLEFT")
                ScrollHitViewport:SetScrollChild(child)
                ScrollHitContent = CreateFrame("Button", "ScrollHitContent", child)
                ScrollHitContent:SetSize(20, 20)
                ScrollHitContent:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 70, -70)
                ScrollHitContent:EnableMouse(true)
                ScrollHitContent:RegisterForClicks("LeftButtonUp")
                ScrollHitChrome = CreateFrame("Button", "ScrollHitChrome", ScrollHitViewport)
                ScrollHitChrome:SetSize(20, 20)
                ScrollHitChrome:SetPoint("TOPLEFT", ScrollHitViewport, "TOPLEFT", 80, 0)
                ScrollHitChrome:EnableMouse(true)
                ScrollHitChrome:RegisterForClicks("LeftButtonUp")
            "#,
            )
            .expect("scroll hit fixture should load");
        let size = Size::new(800.0, 600.0);
        app.mark_all_strata_dirty();
        app.rebuild_dirty_strata(size, app.strata_dirty.get());
        let original = Point::new(75.0, 75.0);
        let shifted = Point::new(35.0, 35.0);
        let chrome = Point::new(105.0, 25.0);
        let target = app.hit_test_mouse_button(original, "LeftButton", false);
        let chrome_target = app.hit_test_mouse_button(chrome, "LeftButton", false);
        assert_initial_hit(&app, "ScrollHitContent", original, target);
        assert_initial_hit(&app, "ScrollHitChrome", chrome, chrome_target);
        assert_ne!(target, chrome_target);
        assert_ne!(
            app.hit_test_mouse_button(shifted, "LeftButton", false),
            target
        );
        let logical_rect: (f64, f64, f64, f64) = app
            .env
            .borrow()
            .eval("return ScrollHitContent:GetRect()")
            .expect("content logical rectangle should be readable");

        app.env
            .borrow()
            .exec("ScrollHitViewport:SetHorizontalScroll(40); ScrollHitViewport:SetVerticalScroll(40)")
            .expect("scroll setters should succeed");
        rebuild_after_widget_dirty(&app, size);
        assert_eq!(
            app.hit_test_mouse_button(shifted, "LeftButton", false),
            target
        );
        assert_ne!(
            app.hit_test_mouse_button(original, "LeftButton", false),
            target
        );
        assert_eq!(
            app.hit_test_mouse_button(chrome, "LeftButton", false),
            chrome_target
        );
        assert_eq!(
            app.env
                .borrow()
                .eval::<(f64, f64, f64, f64)>("return ScrollHitContent:GetRect()")
                .unwrap(),
            logical_rect,
            "scroll presentation must not mutate logical layout",
        );

        app.env
            .borrow()
            .exec("ScrollHitViewport:SetHorizontalScroll(40); ScrollHitViewport:SetVerticalScroll(40)")
            .unwrap();
        rebuild_after_widget_dirty(&app, size);
        assert_eq!(
            app.hit_test_mouse_button(shifted, "LeftButton", false),
            target,
            "same offset must not accumulate"
        );

        app.env
            .borrow()
            .exec(
                "ScrollHitViewport:SetHorizontalScroll(0); ScrollHitViewport:SetVerticalScroll(0)",
            )
            .unwrap();
        rebuild_after_widget_dirty(&app, size);
        assert_eq!(
            app.hit_test_mouse_button(original, "LeftButton", false),
            target
        );
        assert_ne!(
            app.hit_test_mouse_button(shifted, "LeftButton", false),
            target
        );
    }

    #[test]
    fn nested_scroll_offsets_accumulate_in_cached_hits_and_clip_outside_outer_viewport() {
        let app = build_test_app();
        app.env
            .borrow()
            .exec(
                r#"
                NestedHitOuter = CreateFrame("ScrollFrame", "NestedHitOuter", UIParent)
                NestedHitOuter:SetSize(100, 100)
                NestedHitOuter:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 20, -20)
                local outerChild = CreateFrame("Frame", nil, NestedHitOuter)
                outerChild:SetSize(250, 250)
                outerChild:SetPoint("TOPLEFT", NestedHitOuter, "TOPLEFT")
                NestedHitOuter:SetScrollChild(outerChild)
                NestedHitInner = CreateFrame("ScrollFrame", "NestedHitInner", outerChild)
                NestedHitInner:SetSize(50, 50)
                NestedHitInner:SetPoint("TOPLEFT", outerChild, "TOPLEFT", 40, -40)
                local innerChild = CreateFrame("Frame", nil, NestedHitInner)
                innerChild:SetSize(120, 120)
                innerChild:SetPoint("TOPLEFT", NestedHitInner, "TOPLEFT")
                NestedHitInner:SetScrollChild(innerChild)
                NestedHitContent = CreateFrame("Button", "NestedHitContent", innerChild)
                NestedHitContent:SetSize(20, 20)
                NestedHitContent:SetPoint("TOPLEFT", innerChild, "TOPLEFT", 30, -30)
                NestedHitContent:EnableMouse(true)
                NestedHitContent:RegisterForClicks("LeftButtonUp")
                NestedHitChrome = CreateFrame("Button", "NestedHitChrome", NestedHitOuter)
                NestedHitChrome:SetSize(20, 20)
                NestedHitChrome:SetPoint("TOPLEFT", NestedHitOuter, "TOPLEFT", 80, 0)
                NestedHitChrome:EnableMouse(true)
                NestedHitChrome:RegisterForClicks("LeftButtonUp")
            "#,
            )
            .unwrap();
        let size = Size::new(800.0, 600.0);
        app.mark_all_strata_dirty();
        app.rebuild_dirty_strata(size, app.strata_dirty.get());
        let original = Point::new(95.0, 95.0);
        let outer_only = Point::new(75.0, 75.0);
        let combined = Point::new(55.0, 55.0);
        let chrome = Point::new(105.0, 25.0);
        let target = app.hit_test_mouse_button(original, "LeftButton", false);
        let chrome_target = app.hit_test_mouse_button(chrome, "LeftButton", false);
        assert_initial_hit(&app, "NestedHitContent", original, target);
        assert_initial_hit(&app, "NestedHitChrome", chrome, chrome_target);
        assert_ne!(target, chrome_target);

        app.env
            .borrow()
            .exec("NestedHitOuter:SetHorizontalScroll(20); NestedHitOuter:SetVerticalScroll(20)")
            .unwrap();
        rebuild_after_widget_dirty(&app, size);
        assert_eq!(
            app.hit_test_mouse_button(outer_only, "LeftButton", false),
            target
        );
        assert_eq!(
            app.hit_test_mouse_button(chrome, "LeftButton", false),
            chrome_target
        );

        app.env
            .borrow()
            .exec("NestedHitInner:SetHorizontalScroll(20); NestedHitInner:SetVerticalScroll(20)")
            .unwrap();
        rebuild_after_widget_dirty(&app, size);
        assert_eq!(
            app.hit_test_mouse_button(combined, "LeftButton", false),
            target
        );
        assert_ne!(
            app.hit_test_mouse_button(outer_only, "LeftButton", false),
            target
        );
        assert_eq!(
            app.hit_test_mouse_button(chrome, "LeftButton", false),
            chrome_target
        );

        app.env
            .borrow()
            .exec(
                "NestedHitOuter:SetHorizontalScroll(-200); NestedHitOuter:SetVerticalScroll(-200)",
            )
            .unwrap();
        rebuild_after_widget_dirty(&app, size);
        assert_ne!(
            app.hit_test_mouse_button(Point::new(275.0, 275.0), "LeftButton", false),
            target,
            "content outside the outer viewport must not receive hits",
        );
        assert_eq!(
            app.hit_test_mouse_button(chrome, "LeftButton", false),
            chrome_target
        );
    }

    #[test]
    fn layout_move_updates_cached_hit_grid_rects() {
        let app = build_test_app();
        app.env
            .borrow()
            .exec(
                r#"
                MovingHitButton = CreateFrame("Button", "MovingHitButton", UIParent)
                MovingHitButton:SetSize(100, 40)
                MovingHitButton:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 20, -20)
                MovingHitButton:EnableMouse(true)
                MovingHitButton:RegisterForClicks("LeftButtonUp")
            "#,
            )
            .expect("moving hit button setup should succeed");

        let size = Size::new(800.0, 600.0);
        app.mark_all_strata_dirty();
        app.rebuild_dirty_strata(size, app.strata_dirty.get());

        let original_point = Point::new(30.0, 30.0);
        let moved_point = Point::new(330.0, 30.0);
        let initial_target = app.hit_test_mouse_button(original_point, "LeftButton", false);
        assert!(
            initial_target.is_some(),
            "button should start at original rect"
        );

        app.env
            .borrow()
            .exec(
                r#"
                MovingHitButton:ClearAllPoints()
                MovingHitButton:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 320, -20)
            "#,
            )
            .expect("moving hit button should succeed");
        rebuild_after_widget_dirty(&app, size);

        let stale_target = app.hit_test_mouse_button(original_point, "LeftButton", false);
        let moved_target = app.hit_test_mouse_button(moved_point, "LeftButton", false);
        assert_eq!(
            stale_target, None,
            "original rect should stop accepting clicks after layout moves"
        );
        assert_eq!(
            moved_target, initial_target,
            "moved rect should accept clicks after layout rebuild"
        );
    }

    #[test]
    fn layout_only_move_updates_alpha_zero_hit_grid_rects() {
        let app = build_test_app();
        app.env
            .borrow()
            .exec(
                r#"
                AlphaZeroMovingHitButton = CreateFrame("Button", "AlphaZeroMovingHitButton", UIParent)
                AlphaZeroMovingHitButton:SetSize(100, 40)
                AlphaZeroMovingHitButton:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 20, -20)
                AlphaZeroMovingHitButton:EnableMouse(true)
                AlphaZeroMovingHitButton:RegisterForClicks("LeftButtonUp")
                AlphaZeroMovingHitButton:SetAlpha(0)
            "#,
            )
            .expect("alpha-zero moving hit button setup should succeed");

        let size = Size::new(800.0, 600.0);
        app.mark_all_strata_dirty();
        app.rebuild_dirty_strata(size, app.strata_dirty.get());

        let original_point = Point::new(30.0, 30.0);
        let moved_point = Point::new(330.0, 30.0);
        let initial_target = app.hit_test_mouse_button(original_point, "LeftButton", false);
        assert!(
            initial_target.is_some(),
            "alpha-zero button should start at original rect"
        );

        move_alpha_zero_button(&app);
        let (frame_id, strata_index) = alpha_zero_frame_id_and_strata(&app);
        drain_render_dirty_ids(&app);
        app.mark_strata_dirty(dirty_mask(strata_index));
        app.merge_pending_dirty_ids(Some(FxHashSet::from_iter([frame_id])));
        let rebuilt = app.rebuild_dirty_strata(size, dirty_mask(strata_index));

        let stale_target = app.hit_test_mouse_button(original_point, "LeftButton", false);
        let moved_target = app.hit_test_mouse_button(moved_point, "LeftButton", false);
        assert_eq!(
            rebuilt, 0,
            "alpha-zero hit-only movement should reproduce the pruned render path"
        );
        assert_eq!(
            stale_target, None,
            "original rect should stop accepting clicks after alpha-zero layout moves"
        );
        assert_eq!(
            moved_target, initial_target,
            "moved alpha-zero rect should accept clicks after pruned layout rebuild"
        );
    }

    #[test]
    fn shown_hidden_subtree_is_hit_testable_without_resize() {
        let mut app = build_test_app();
        app.env
            .borrow()
            .exec(
                r#"
                RuntimeShownParent = CreateFrame("Frame", "RuntimeShownParent", UIParent)
                RuntimeShownParent:SetSize(140, 80)
                RuntimeShownParent:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 200, -160)
                RuntimeShownParent:Hide()

                RuntimeShownChild = CreateFrame("Button", "RuntimeShownChild", RuntimeShownParent)
                RuntimeShownChild:SetSize(60, 30)
                RuntimeShownChild:SetPoint("TOPLEFT", RuntimeShownParent, "TOPLEFT", 20, -20)
                RuntimeShownChild:EnableMouse(true)
                RuntimeShownChild:SetScript("OnEnter", function()
                    __runtime_shown_child_enter = (__runtime_shown_child_enter or 0) + 1
                end)
                __runtime_shown_child_enter = 0
            "#,
            )
            .expect("runtime shown subtree setup should succeed");

        let size = Size::new(800.0, 600.0);
        app.mark_all_strata_dirty();
        app.rebuild_dirty_strata(size, app.strata_dirty.get());
        app.strata_dirty.set(0);

        app.env
            .borrow()
            .exec("RuntimeShownParent:Show()")
            .expect("showing hidden subtree should succeed");
        app.invalidate_after_lua_mutation();
        app.rebuild_dirty_strata(size, app.strata_dirty.get());

        app.handle_mouse_move(Point::new(230.0, 195.0));

        let enter_count: f64 = app
            .env
            .borrow()
            .eval("return __runtime_shown_child_enter")
            .expect("runtime shown child counter should be readable");
        assert_eq!(
            enter_count, 1.0,
            "newly shown child should receive hover without waiting for GUI resize"
        );
    }

    #[test]
    fn hit_rect_insets_scale_with_frame_scale() {
        let app = build_test_app();
        app.env
            .borrow()
            .exec(
                r#"
                ScaledHitInsetButton = CreateFrame("Button", "ScaledHitInsetButton", UIParent)
                ScaledHitInsetButton:SetSize(50, 50)
                ScaledHitInsetButton:SetScale(0.5)
                ScaledHitInsetButton:SetHitRectInsets(6, 6, 7, 7)
                ScaledHitInsetButton:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 100, -100)
                ScaledHitInsetButton:EnableMouse(true)
            "#,
            )
            .expect("scaled hit inset setup should succeed");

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
        let collected =
            super::super::frame_collect::collect_hittable_frames(&state.widgets, &strata_buckets);
        let hittable = build_hittable_rects(&collected, &state.widgets);
        let (_, rect, _) = hittable
            .iter()
            .find(|(id, _, _)| *id == frame_id)
            .expect("scaled hit inset button should be hittable");

        assert_eq!(rect.width, 19.0);
        assert_eq!(rect.height, 18.0);
    }

    #[test]
    fn incremental_hit_order_tracks_raised_render_segments_and_unchanged_siblings() {
        let app = build_test_app();
        app.env
            .borrow()
            .exec(
                r#"
            local function panel(name, level)
                local f = CreateFrame("Button", name, UIParent)
                f:SetSize(100, 100)
                f:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 100, -100)
                f:SetFrameStrata("MEDIUM")
                f:SetFrameLevel(level)
                f:SetToplevel(true)
                f:EnableMouse(true)
                f:Hide()
                return f
            end
            HitOrderFirst = panel("HitOrderFirst", 1)
            for i = 1, 6 do
                local region = HitOrderFirst:CreateTexture(nil, "ARTWORK")
                region:SetAllPoints()
            end
            HitOrderFirst:SetAlpha(0)
            HitOrderFirst:Show()
            HitOrderSecond = panel("HitOrderSecond", 10)
            HitOrderSecond:Show()
        "#,
            )
            .unwrap();
        let size = Size::new(800.0, 600.0);
        app.mark_all_strata_dirty();
        app.rebuild_dirty_strata(size, app.strata_dirty.get());
        let first = hit_order_frame_id(&app, "HitOrderFirst");
        let second = hit_order_frame_id(&app, "HitOrderSecond");
        let point = Point::new(100.0, 100.0);
        assert_eq!(
            app.hit_test_mouse_button(point, "LeftButton", false),
            Some(second)
        );

        app.env
            .borrow()
            .exec("HitOrderFirst:Hide(); HitOrderFirst:Show()")
            .unwrap();
        app.apply_hit_grid_changes();
        assert_rendered_after(&app, first, second);
        assert_eq!(
            app.hit_test_mouse_button(point, "LeftButton", false),
            Some(first),
            "incremental insertion must rekey unchanged siblings after group ordinals shift",
        );
        *app.cached_hittable.borrow_mut() = None;
        app.mark_all_strata_dirty();
        app.rebuild_dirty_strata(size, app.strata_dirty.get());
        assert_eq!(
            app.hit_test_mouse_button(point, "LeftButton", false),
            Some(first)
        );
    }

    #[test]
    fn incremental_hit_order_tracks_reparented_high_child_without_resize() {
        let app = build_test_app();
        app.env
            .borrow()
            .exec(
                r#"
            HitGroupLow = CreateFrame("Frame", "HitGroupLow", UIParent)
            HitGroupLow:SetSize(100, 100)
            HitGroupLow:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 100, -100)
            HitGroupLow:SetFrameStrata("LOW")
            HitGroupLow:SetToplevel(true)
            HitGroupChild = CreateFrame("Button", "HitGroupChild", HitGroupLow)
            HitGroupChild:SetAllPoints(HitGroupLow)
            HitGroupChild:SetFrameStrata("HIGH")
            HitGroupChild:EnableMouse(true)
            HitGroupPanel = CreateFrame("Button", "HitGroupPanel", UIParent)
            HitGroupPanel:SetAllPoints(HitGroupLow)
            HitGroupPanel:SetFrameStrata("MEDIUM")
            HitGroupPanel:EnableMouse(true)
        "#,
            )
            .unwrap();
        let size = Size::new(800.0, 600.0);
        app.mark_all_strata_dirty();
        app.rebuild_dirty_strata(size, app.strata_dirty.get());
        let child = hit_order_frame_id(&app, "HitGroupChild");
        let panel = hit_order_frame_id(&app, "HitGroupPanel");
        let point = Point::new(100.0, 100.0);
        assert_rendered_after(&app, panel, child);
        assert_eq!(
            app.hit_test_mouse_button(point, "LeftButton", false),
            Some(panel)
        );

        app.env
            .borrow()
            .exec("HitGroupChild:SetParent(UIParent); HitGroupChild:SetFrameStrata('HIGH')")
            .unwrap();
        app.apply_hit_grid_changes();
        assert_rendered_after(&app, child, panel);
        assert_eq!(
            app.hit_test_mouse_button(point, "LeftButton", false),
            Some(child)
        );
        app.env
            .borrow()
            .exec("HitGroupChild:SetParent(HitGroupLow); HitGroupChild:SetFrameStrata('HIGH')")
            .unwrap();
        app.apply_hit_grid_changes();
        assert_rendered_after(&app, panel, child);
        assert_eq!(
            app.hit_test_mouse_button(point, "LeftButton", false),
            Some(panel)
        );
    }

    #[track_caller]
    fn assert_initial_hit(app: &App, name: &str, point: Point, actual: Option<u64>) {
        let id = hit_order_frame_id(app, name);
        let env = app.env.borrow();
        let state = env.state().borrow();
        let frame = state.widgets.get(id).unwrap();
        let grid = app.cached_hittable.borrow();
        let in_grid = grid.as_ref().is_some_and(|grid| grid.contains(id, point));
        let buckets = state.strata_buckets.as_deref().unwrap_or_default();
        let in_bucket = buckets.iter().any(|bucket| bucket.contains(&id));
        assert_eq!(
            actual,
            Some(id),
            "{name} at {point:?}: rect={:?}, valid={}, in_bucket={in_bucket}, in_grid={in_grid}",
            frame.layout_rect,
            frame.rect_valid
        );
    }

    fn hit_order_frame_id(app: &App, name: &str) -> u64 {
        app.env
            .borrow()
            .state()
            .borrow()
            .widgets
            .get_id_by_name(name)
            .unwrap()
    }

    #[track_caller]
    fn assert_rendered_after(app: &App, top: u64, bottom: u64) {
        let env = app.env.borrow();
        let mut state = env.state().borrow_mut();
        let order: Vec<_> = state
            .get_strata_buckets()
            .unwrap()
            .iter()
            .flatten()
            .copied()
            .collect();
        let top_index = order.iter().position(|&id| id == top).unwrap();
        let bottom_index = order.iter().position(|&id| id == bottom).unwrap();
        assert!(
            top_index > bottom_index,
            "render order must establish the expected hit winner: top={top} at {top_index}, bottom={bottom} at {bottom_index}"
        );
    }

    fn move_alpha_zero_button(app: &App) {
        app.env
            .borrow()
            .exec(
                r#"
                AlphaZeroMovingHitButton:ClearAllPoints()
                AlphaZeroMovingHitButton:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 320, -20)
            "#,
            )
            .expect("moving alpha-zero hit button should succeed");
    }

    fn alpha_zero_frame_id_and_strata(app: &App) -> (u64, usize) {
        let env = app.env.borrow();
        let state = env.state().borrow();
        let frame_id = state
            .widgets
            .iter_ids()
            .find(|id| {
                state
                    .widgets
                    .get(*id)
                    .is_some_and(|f| f.name.as_deref() == Some("AlphaZeroMovingHitButton"))
            })
            .expect("alpha-zero moving hit button should exist");
        let strata_index = state
            .widgets
            .get(frame_id)
            .expect("alpha-zero moving hit button should be registered")
            .frame_strata
            .as_index();
        (frame_id, strata_index)
    }

    fn drain_render_dirty_ids(app: &App) {
        let _ = app
            .env
            .borrow()
            .state()
            .borrow()
            .widgets
            .take_render_dirty_with_ids();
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
}
