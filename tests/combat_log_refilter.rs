//! `C_CombatLog.RefilterEntries` reaches the original processor.
#![cfg(modern_retail_api)]

use crate::common::blizzard_addon_harness::{blizzard_ui_dir, build_blizzard_addon_closure_env};

/// Blizzard_CombatLog.lua calls it after each change of the filters (:1281, :1339, :1374).
/// Blizzard_CombatLogProcessor.lua:22 receives the notification and starts again.
#[test]
fn refilter_entries_restarts_the_original_processor() {
    let addons = ["Blizzard_CombatLogProcessor"];
    let (env, _) = build_blizzard_addon_closure_env(&blizzard_ui_dir(), &addons, &[]);
    env.exec(
        r#"
        local processor = assert(rawget(__secureenv, "CombatLogProcessor"))
        assert(not processor:IsRefiltering())
        assert(select('#', C_CombatLog.RefilterEntries()) == 0)
        local first = assert(processor.refilterTicker, "no notification")
        C_CombatLog.RefilterEntries()
        assert(first:IsCancelled(), "the first run stops")
        assert(processor:IsRefiltering() and processor.refilterTicker ~= first)
        processor:StopRefiltering()
        "#,
    )
    .unwrap();
}
