//! `CanScanResearchSite`. Contract: `docs/specs/archaeology-dig-site.md`.

use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(not(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
)))]
#[test]
fn the_player_state_decides_the_result() {
    let env = WowLuaEnv::new().unwrap();
    let can_scan = || env.eval::<bool>("return CanScanResearchSite()").unwrap();
    assert!(!can_scan());
    env.exec("A_Admin.SetOnDigSite(true)").unwrap();
    assert!(can_scan());
    env.exec("A_Admin.SetOnDigSite(false)").unwrap();
    assert!(!can_scan());
}

/// The vendor progress bar checks the dig site each 0.5 s, and hides after the player left it.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn the_vendor_progress_bar_closes_away_from_a_dig_site() {
    let source = wow_ui_sim::paths::default_blizzard_ui_addons_path()
        .unwrap()
        .join("Blizzard_FrameXML/ArchaeologyProgressBar.lua");
    let env = WowLuaEnv::new().unwrap();
    env.exec(&std::fs::read_to_string(source).unwrap()).unwrap();
    env.exec(
        r#"
        closed = 0
        bar = {
            timeSinceLeftDigsiteCheck = 0,
            SetScript = function() end,
            AnimOut = { Play = function() closed = closed + 1 end },
        }
        A_Admin.SetOnDigSite(true)
        ArcheologyDigsiteProgressBarMixin.OnUpdate(bar, 0.5)
        assert(closed == 0, "the bar closed on a dig site")
        A_Admin.SetOnDigSite(false)
        ArcheologyDigsiteProgressBarMixin.OnUpdate(bar, 0.5)
        assert(closed == 1, "the bar stayed open away from a dig site")
        "#,
    )
    .unwrap();
}

#[cfg(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn clients_before_archaeology_have_no_dig_site_query() {
    let env = WowLuaEnv::new().unwrap();
    assert!(
        env.eval::<bool>("return CanScanResearchSite == nil")
            .unwrap()
    );
}
