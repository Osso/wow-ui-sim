#![cfg(feature = "client-wowforever")]

use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;

#[test]
fn legacy_reward_fill_uses_the_track_extent() {
    with_blizzard_addon_startup_shape(&["Blizzard_LegacySystem"], &[], |env, _| {
        env.exec(LEGACY_FILL).unwrap();
    });
}

#[test]
fn focus_frame_responds_to_admin_selection_and_clear() {
    with_blizzard_addon_startup_shape(&["Blizzard_UnitFrame"], &[], |env, _| {
        env.exec(FOCUS_SELECTION).unwrap();
    });
}

#[cfg(feature = "gui")]
#[test]
fn unanchored_professions_flyout_does_not_draw_its_sibling_anchored_regions() {
    with_blizzard_addon_startup_shape(&["Blizzard_ProfessionsTemplates"], &[], |env, _| {
        env.set_screen_size(1600.0, 1200.0);
        let before_close = tooltip_quads_in_flyout_box(env, 0.0, 0.0);
        env.exec("CloseProfessionsItemFlyout()").unwrap();
        assert_eq!(
            before_close,
            tooltip_quads_in_flyout_box(env, 0.0, 0.0),
            "the unanchored original singleton must not draw a backdrop"
        );
        env.exec(
            "Rank14Flyout = CreateFrame('Frame', 'Rank14Flyout', nil, 'ProfessionsFlyoutTemplate')",
        )
        .unwrap();
        for x in [300.0, 620.0] {
            env.exec(&format!("Rank14Flyout:ClearAllPoints(); Rank14Flyout:SetPoint('TOPLEFT', UIParent, 'TOPLEFT', {x}, -50)")).unwrap();
            assert!(
                tooltip_quads_in_flyout_box(env, x, 50.0) > 0,
                "anchored flyout must draw"
            );
        }
    });
}

#[cfg(feature = "gui")]
fn tooltip_quads_in_flyout_box(env: &wow_ui_sim::lua_api::WowLuaEnv, x: f32, y: f32) -> usize {
    use wow_ui_sim::iced_app::{RegistryQuadBatchParams, build_quad_batch_for_registry};
    let mut sim = env.state().borrow_mut();
    sim.ensure_layout_rects();
    let buckets = sim.get_strata_buckets().unwrap().clone();
    let batch = build_quad_batch_for_registry(RegistryQuadBatchParams::new(
        &sim.widgets,
        (1600.0, 1200.0),
        &buckets,
    ));
    batch
        .texture_requests
        .iter()
        .filter(|request| {
            if !request.path.to_ascii_lowercase().contains("uiframetooltip") {
                return false;
            }
            let start = request.vertex_start as usize;
            let end = start + request.vertex_count as usize;
            batch.vertices[start..end].iter().all(|vertex| {
                let [vx, vy] = vertex.position;
                (x..=x + 200.0).contains(&vx) && (y..=y + 150.0).contains(&vy)
            })
        })
        .count()
}

const FOCUS_SELECTION: &str = r#"
    local label = FocusFrame.TargetFrameContent.TargetFrameContentMain.Name
    assert(not UnitExists('focus') and not FocusFrame:IsShown())
    for _, input in ipairs({{'Jaina', 20, 8, false}, {'Hogger', 11, 1, true}}) do
        A_Admin.SetFocus(unpack(input))
        assert(UnitExists('focus') and UnitName('focus') == input[1])
        assert(FocusFrame:IsVisible(), 'positive focus selection must show the original frame')
        assert(label:IsVisible() and label:GetText() == input[1])
        A_Admin.ClearFocus()
        assert(not UnitExists('focus') and not FocusFrame:IsShown())
    end
"#;

const LEGACY_FILL: &str = r#"
    local faction = Constants.LegacyConsts.LEGACY_REWARD_TRACK_FACTION_ID
    local page = LegacySystemFrame.RewardTrackPage
    for _, input in ipairs({{15, 12}, {25, 38}}) do
        A_Admin.SetMajorFactionRenown(faction, input[1], 90)
        LegacySystemFrame:SelectPage(1)
        ShowUIPanel(LegacySystemFrame)
        local bar = page.LegacyRewardProgressBar
        assert(bar:IsVisible() and bar:GetValue() == input[2])
        local minValue, maxValue = bar:GetMinMaxValues()
        assert(minValue == 0 and maxValue == 100)
        local _, _, barWidth, barHeight = bar:GetRect()
        local _, _, textureWidth, textureHeight = bar:GetStatusBarTexture():GetRect()
        assert(barWidth == 850 and barHeight > 0)
        assert(textureWidth == barWidth and textureHeight == barHeight,
            ('fill source %sx%s is smaller than track %sx%s'):format(textureWidth, textureHeight, barWidth, barHeight))
        HideUIPanel(LegacySystemFrame)
    end
"#;
