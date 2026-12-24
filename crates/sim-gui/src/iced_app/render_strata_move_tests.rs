// A frame that leaves a strata takes its quads out of that batch.

fn medium_marker_vertices(app: &App) -> usize {
    let medium = wow_ui_sim::widget::FrameStrata::Medium.as_index();
    app.cached_strata_quads.borrow()[medium]
        .as_ref()
        .map_or(0, |batch| {
            crate::iced_app::issue90_line_tests::drawn(batch, 0.25).len()
        })
}

/// `setup` makes a shown `MovedFrame` in MEDIUM; `move_it` takes it out.
fn assert_move_empties_medium(setup: &str, move_it: &str) {
    let app = build_test_app();
    let size = Size::new(200.0, 200.0);
    app.env.borrow().exec(setup).unwrap();
    app.env
        .borrow()
        .exec(
            "local t = MovedFrame:CreateTexture() t:SetAllPoints() \
             t:SetColorTexture(0.25, 0.6, 1, 1)",
        )
        .unwrap();
    rebuild_after_widget_dirty(&app, size);
    assert!(medium_marker_vertices(&app) > 0, "MEDIUM draws the marker");

    app.env.borrow().exec(move_it).unwrap();
    rebuild_after_widget_dirty(&app, size);

    assert_eq!(medium_marker_vertices(&app), 0, "after {move_it}");
}

const MEDIUM_FRAME: &str = "local f = CreateFrame('Frame', 'MovedFrame', UIParent) \
     f:SetSize(50, 50) f:SetPoint('TOPLEFT')";

#[test]
fn set_frame_strata_removes_the_quads_from_the_old_strata() {
    assert_move_empties_medium(MEDIUM_FRAME, "MovedFrame:SetFrameStrata('HIGH')");
}

#[test]
fn dropdown_set_frame_strata_removes_the_quads_from_the_old_strata() {
    assert_move_empties_medium(
        MEDIUM_FRAME,
        "UIDropDownMenu_SetFrameStrata(MovedFrame, 'HIGH')",
    );
}

/// The old parent is in HIGH and the new one in LOW: neither names MEDIUM.
#[test]
fn set_parent_removes_the_quads_from_the_old_strata() {
    let setup = "local high = CreateFrame('Frame', nil, UIParent) high:SetFrameStrata('HIGH') \
         local low = CreateFrame('Frame', 'LowGroup', UIParent) low:SetFrameStrata('LOW') \
         low:SetSize(80, 80) low:SetPoint('TOPLEFT') low:SetFlattensRenderLayers(true) \
         local f = CreateFrame('Frame', 'MovedFrame', high) f:SetFrameStrata('MEDIUM') \
         f:SetSize(50, 50) f:SetPoint('TOPLEFT', UIParent)";
    assert_move_empties_medium(setup, "MovedFrame:SetParent(LowGroup)");
}
