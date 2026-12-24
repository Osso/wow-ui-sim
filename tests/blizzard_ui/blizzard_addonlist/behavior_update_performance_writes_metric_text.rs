//! AddonList performance metric text behavior for `Blizzard_AddOnList`.

use std::collections::VecDeque;

use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;
use wow_ui_sim::lua_api::{AddonInfo, WowLuaEnv};
use wow_ui_sim::lua_api::state::AddonRuntimeMetrics;

const ROOT: &str = "Blizzard_AddOnList";
const PROFILER_ADDON: &str = "AddonListProfilerMetricProbe";

// Wrath has no AddonList vendor widget/handler input; mixed and modeled probes remain enabled.
post_wrath_ui_fixture! {
#[test]
fn update_performance_writes_metric_text_when_profiler_is_enabled() {
    with_blizzard_addon_startup_shape(&[ROOT], &[], |env, _loaded| {
        env.fire_on_update(0.1).unwrap();
        let (app, before) = read_metrics(env);
        let sample = [app[0] * 0.25, app[1] * 0.50, app[2] * 0.75];
        register_profiled_addon(env, sample);
        // Retail, PTR and Forever aggregate peak only when they record a frame.
        let peak_delta = if cfg!(any(feature = "retail-12-1-5", feature = "client-wowforever")) { 0.0 } else { sample[2] };
        let expected = [before[0] + sample[0], before[1] + sample[1], before[2] + peak_delta];
        let [current, average, peak] = expected_percentages(app, expected);
        env.exec(&format!("local current, average, peak = {current:?}, {average:?}, {peak:?}\n{METRIC_TEXT}")).unwrap();
    });
}
}

fn read_metrics(env: &WowLuaEnv) -> ([f64; 3], [f64; 3]) {
    let (a, b, c, d, e, f): (f64, f64, f64, f64, f64, f64) = env.eval(r#"
        local p, m = C_AddOnProfiler, Enum.AddOnProfilerMetric
        return p.GetApplicationMetric(m.RecentAverageTime), p.GetApplicationMetric(m.SessionAverageTime),
            p.GetApplicationMetric(m.PeakTime), p.GetOverallMetric(m.RecentAverageTime),
            p.GetOverallMetric(m.SessionAverageTime), p.GetOverallMetric(m.PeakTime)
    "#).unwrap();
    ([a, b, c], [d, e, f])
}

fn expected_percentages(app: [f64; 3], overall: [f64; 3]) -> [String; 3] {
    std::array::from_fn(|index| {
        assert!(app[index] > 0.0, "profiler must record application time");
        let percent = overall[index] * 100.0 / app[index];
        if percent >= 1.0 {
            format!("{percent:.0}%")
        } else if percent >= 0.1 {
            format!("{percent:.1}%")
        } else if percent >= 0.01 {
            format!("{percent:.2}%")
        } else {
            "0%".to_string()
        }
    })
}

const METRIC_TEXT: &str = r#"
    assert(not InGlue(), 'game screen required')
    SetCVar('addonPerformanceMsgWarning', '0')
    AddonList:Show()
    local metrics = AddonList.Performance
    assert(metrics:IsShown(), 'profiler panel is visible')
    assert(metrics.Current:GetText() == ADDON_LIST_PERFORMANCE_CURRENT_CPU:format(current), metrics.Current:GetText())
    assert(metrics.Average:GetText() == ADDON_LIST_PERFORMANCE_AVERAGE_CPU:format(average), metrics.Average:GetText())
    assert(metrics.Peak:GetText() == ADDON_LIST_PERFORMANCE_PEAK_CPU:format(peak), metrics.Peak:GetText())
"#;

fn register_profiled_addon(env: &WowLuaEnv, [recent_ms, session_ms, peak_ms]: [f64; 3]) {
    env.register_addon(AddonInfo {
        folder_name: PROFILER_ADDON.into(),
        title: "AddonList Profiler Metric Probe".into(),
        enabled: true,
        loaded: true,
        runtime: AddonRuntimeMetrics {
            recent_frames: VecDeque::from([recent_ms]),
            session_total_ms: session_ms,
            session_frame_count: 1,
            peak_ms,
            ..Default::default()
        },
        ..Default::default()
    });
}
