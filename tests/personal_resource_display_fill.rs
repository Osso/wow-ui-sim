//! The original PRD uses Edit Mode heights and draws the live resource fractions.
#![cfg(all(
    feature = "gui",
    any(feature = "client-retail", feature = "client-wowforever")
))]

use wow_ui_sim::iced_app::{RegistryQuadBatchParams, build_quad_batch_for_registry};
use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn original_prd_applies_preset_heights_and_draws_health_and_power() {
    let env = WowLuaEnv::new().unwrap();
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env.exec(ENABLE_PRD).unwrap();
    for (health, power) in [(25, 60), (75, 30)] {
        env.exec(&format!(
            "A_Admin.SetPlayerHealth({health},100); A_Admin.SetPlayerPower({power},100); \
             A_Admin.FireEvent('UNIT_POWER_FREQUENT','player',select(2,UnitPowerType('player')))"
        ))
        .unwrap();
        assert_fill(&env, "healthbar", health as f32 / 100.0);
        assert_fill(&env, "PowerBar", power as f32 / 100.0);
    }
    env.exec("A_Admin.SetGameRule('PersonalResourceDisplayDisabled', true); PersonalResourceDisplayFrame:UpdateShownState(); assert(not PersonalResourceDisplayFrame:IsVisible())").unwrap();
}

const ENABLE_PRD: &str = r#"
    local f = PersonalResourceDisplayFrame
    assert(f.HealthBarsContainer:GetHeight() == 15, 'startup health preset height')
    assert(f.PowerBar:GetHeight() == 15, 'startup power preset height')
    A_Admin.SetGameRule('PersonalResourceDisplayDisabled', false)
    SetCVar('nameplateShowSelf', '0')
    f:UpdateShownState()
    assert(not f:IsVisible())
    SetCVar('nameplateShowSelf', '1')
    SetCVar('showBuilderFeedback', '0')
    SetCVar('showSpenderFeedback', '0')
    f:UpdateShownState()
    assert(f:IsVisible() and f.healthbar:IsVisible() and f.PowerBar:IsVisible())
"#;

fn assert_fill(env: &WowLuaEnv, bar: &str, fraction: f32) {
    let (left, bottom, width, height, value, minimum, maximum): (f32, f32, f32, f32, f32, f32, f32) = env
        .eval(&format!("local b=PersonalResourceDisplayFrame.{bar}; local x,y,w,h=b:GetScaledRect(); local min,max=b:GetMinMaxValues(); return x,y,w,h,b:GetValue(),min,max"))
        .unwrap();
    assert!(height > 0.0 && width > 0.0, "{bar} has a nonzero extent");
    assert!(((value - minimum) / (maximum - minimum) - fraction).abs() < 0.001);
    let top = 1200.0 - bottom - height;
    let expected = [left, top, left + width * fraction, top + height];
    assert_rendered_fill(env, expected, bar);
}

fn assert_rendered_fill(env: &WowLuaEnv, expected: [f32; 4], bar: &str) {
    let mut sim = env.state().borrow_mut();
    sim.ensure_layout_rects();
    let buckets = sim.get_strata_buckets().unwrap().clone();
    let batch = build_quad_batch_for_registry(
        RegistryQuadBatchParams::new(&sim.widgets, (1600.0, 1200.0), &buckets)
            .root_name(Some("PersonalResourceDisplayFrame")),
    );
    let candidates = visible_texture_bounds(&batch);
    let rendered = candidates.iter().any(|(path, bounds)| {
        path.to_ascii_lowercase().contains("uicooldownmanager")
            && bounds
                .iter()
                .zip(expected)
                .all(|(a, b)| (a - b).abs() < 1.0)
    });
    assert!(
        rendered,
        "{bar} original fill quad at {expected:?}; actual {candidates:?}"
    );
}

fn visible_texture_bounds(batch: &wow_ui_sim::render::QuadBatch) -> Vec<(&str, [f32; 4])> {
    batch
        .texture_requests
        .iter()
        .filter_map(|request| {
            let start = request.vertex_start as usize;
            let end = start + request.vertex_count as usize;
            let vertices = &batch.vertices[start..end];
            vertices.iter().any(|v| v.color[3] > 0.0).then(|| {
                (
                    request.path.as_str(),
                    vertex_bounds(vertices.iter().map(|v| v.position)),
                )
            })
        })
        .collect()
}

fn vertex_bounds(positions: impl Iterator<Item = [f32; 2]>) -> [f32; 4] {
    positions.fold(
        [
            f32::INFINITY,
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::NEG_INFINITY,
        ],
        |b, [x, y]| [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)],
    )
}
