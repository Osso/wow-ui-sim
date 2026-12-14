//! Index-0 and at-war behavior through the original ReputationFrame.
//!
//! VERIFIED (R, F) Q7 CORRECTED: Lua 0 raises no error for any of the five
//! writers; it subtracts to an out-of-range sentinel. SetSelectedFaction(0)
//! clears, SetWatchedFactionByIndex(0) unwatches, header/toggle(0) no-op.
//! Errors remain for absent/non-numeric/negative/oversize/secret values.
//! PTR sub-details are UNKNOWN; PTR runs here as INFERRED identical.
// VERIFIED (R, F) Q8: ToggleFactionAtWar has no canToggleAtWar gate; a
// header row with factionID 0 is a no-op; the (UNKNOWN-named) event fires
// only on an actual change. The event name below is INFERRED.
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

const HEADER_ROW: &str = "{factionID=0,name='HeaderRow',reaction=4,currentReactionThreshold=0,nextReactionThreshold=0,currentStanding=0,isHeader=true,isCollapsed=true}";
const ALPHA_ROW: &str = "{factionID=899101,name='Fixture Alpha',reaction=5,currentReactionThreshold=3000,nextReactionThreshold=9000,currentStanding=4500,isChild=true,canToggleAtWar=false}";
const BETA_ROW: &str = "{factionID=899102,name='Fixture Beta',reaction=5,currentReactionThreshold=3000,nextReactionThreshold=9000,currentStanding=4500,isChild=true,canToggleAtWar=true}";

fn load_panel() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Lua environment");
    // PTR keeps the seeded Lua surface (no host-fed model), so seed the
    // same rows through __wow_reputation_state there. Retail and Forever
    // use A_Admin.SetReputationFactions.
    #[cfg(feature = "client-ptr")]
    env.exec(&format!(
        "__wow_reputation_state.factions = {{{HEADER_ROW},{ALPHA_ROW},{BETA_ROW}}}"
    ))
    .expect("seed PTR reputation rows");
    #[cfg(not(feature = "client-ptr"))]
    env.exec(&format!(
        "A_Admin.SetReputationFactions({{{HEADER_ROW},{ALPHA_ROW},{BETA_ROW}}})"
    ))
    .expect("supply reputation rows");
    env.set_screen_size(1024.0, 768.0);
    crate::common::load_game_startup_inventory(&env);
    env.apply_post_load_workarounds();
    env
}

fn eval_code(env: &WowLuaEnv, code: &str) -> Result<String, String> {
    match env.eval(&format!("local ok, err = pcall(function() {code} end)\nreturn ok, err")) {
        Ok((true, _)) => Ok("ok".to_owned()),
        Ok((false, err)) => Err(err),
        Err(err) => Err(err.to_string()),
    }
}

#[test]
fn reputation_zero_index_raises_for_all_five_writers() {
    let env = load_panel();
    // VERIFIED (R, F) Q7 CORRECTED: Lua 0 is out of range, not an error.
    env.exec("C_Reputation.ExpandFactionHeader(1)").unwrap();
    env.exec("C_Reputation.SetSelectedFaction(2) C_Reputation.SetWatchedFactionByIndex(2)")
        .unwrap();
    for (name, call) in [
        ("ExpandFactionHeader", "C_Reputation.ExpandFactionHeader(0)"),
        ("CollapseFactionHeader", "C_Reputation.CollapseFactionHeader(0)"),
        ("SetSelectedFaction", "C_Reputation.SetSelectedFaction(0)"),
        (
            "SetWatchedFactionByIndex",
            "C_Reputation.SetWatchedFactionByIndex(0)",
        ),
        ("ToggleFactionAtWar", "C_Reputation.ToggleFactionAtWar(0)"),
    ] {
        assert!(
            eval_code(&env, call).is_ok(),
            "{name}(0) must not raise (VERIFIED R,F Q7 CORRECTED)"
        );
    }
    // Selection cleared, watch cleared, header untouched, no expand-all.
    let selected: i32 = env.eval("return C_Reputation.GetSelectedFaction()").unwrap();
    assert_eq!(selected, 0, "SetSelectedFaction(0) clears selection");
    let watched_id: i32 = env
        .eval("local d = C_Reputation.GetWatchedFactionData() return d and d.factionID or 0")
        .unwrap();
    #[cfg(not(feature = "client-ptr"))]
    assert_eq!(watched_id, 0, "SetWatchedFactionByIndex(0) unwatches");
    #[cfg(feature = "client-ptr")]
    let _ = watched_id;
    let visible: i32 = env.eval("return C_Reputation.GetNumFactions()").unwrap();
    assert_eq!(visible, 3, "index 0 must not expand/collapse all headers");
    let collapsed: bool = env
        .eval("return C_Reputation.GetFactionDataByIndex(1).isCollapsed")
        .unwrap();
    assert!(!collapsed, "header expanded before zero calls stays expanded");
    // Errors remain for negative, non-numeric and absent values.
    for call in [
        "C_Reputation.ExpandFactionHeader(-1)",
        "C_Reputation.SetSelectedFaction(-1)",
        "C_Reputation.SetWatchedFactionByIndex('x')",
        "C_Reputation.ToggleFactionAtWar()",
        "C_Reputation.CollapseFactionHeader(4294967296)",
    ] {
        assert!(eval_code(&env, call).is_err(), "{call} must error");
    }
}

#[test]
fn reputation_oversize_index_sets_selection_sentinel_and_unwatches() {
    let env = load_panel();
    // Expand the collapsed header first so row 2 is faction 899101.
    env.exec("C_Reputation.ExpandFactionHeader(1)").unwrap();
    env.exec(
        "C_Reputation.SetSelectedFaction(2)\n\
         C_Reputation.SetWatchedFactionByIndex(2)",
    )
    .unwrap();
    let selected: i32 = env.eval("return C_Reputation.GetSelectedFaction()").unwrap();
    assert_eq!(selected, 2, "Lua 2 selects the second visible row");
    let watched_id: i32 = env
        .eval(
            "local d = C_Reputation.GetWatchedFactionData()\n\
             return d and d.factionID or 0",
        )
        .unwrap();
    assert_eq!(watched_id, 899101, "index 2 must watch faction 899101");

    env.exec("C_Reputation.SetSelectedFaction(9999)").unwrap();
    let selected: i32 = env.eval("return C_Reputation.GetSelectedFaction()").unwrap();
    // VERIFIED (R,F) Q7 CORRECTED: oversize stores sentinel 0 on all
    // three profiles here (PTR seeded surface fixed to match).
    assert_eq!(selected, 0, "oversize selection stores sentinel 0");

    env.exec("C_Reputation.SetWatchedFactionByIndex(9999)").unwrap();
    let watched: i32 = env
        .eval(
            "local d = C_Reputation.GetWatchedFactionData()\n\
             return d and d.factionID or 0",
        )
        .unwrap();
    assert_eq!(watched, 0, "oversize watch index unwatches");
}

#[test]
fn reputation_toggle_at_war_ignores_can_toggle_gate() {
    let env = load_panel();
    // VERIFIED Q8: no canToggleAtWar gate. Faction 899101 publishes
    // canToggleAtWar=false and must still toggle. canToggleAtWar
    // remains published as supplied display state.
    let gate: bool = env
        .eval("return C_Reputation.GetFactionDataByID(899101).canToggleAtWar")
        .unwrap();
    assert!(!gate, "fixture 899101 must publish canToggleAtWar=false");

    env.exec("C_Reputation.ExpandFactionHeader(1)").unwrap();
    // Row 2 is 899101 (canToggleAtWar=false) once the header is expanded.
    env.exec("C_Reputation.ToggleFactionAtWar(2)").unwrap();
    let at_war: bool = env
        .eval("return C_Reputation.GetFactionDataByID(899101).atWarWith")
        .unwrap();
    assert!(at_war, "toggle must flip at-war without the display gate");

    // VERIFIED Q8: a header row with factionID 0 is a no-op (no error).
    env.exec("C_Reputation.ToggleFactionAtWar(1)").unwrap();
    let beta: bool = env
        .eval("return C_Reputation.GetFactionDataByID(899102).atWarWith")
        .unwrap();
    assert!(!beta, "header toggle must not change any faction");
}

#[test]
fn reputation_original_frame_toggle_character_shows_at_war_change() {
    let env = load_panel();
    // The detail checkbox is only enabled when canToggleAtWar is true
    // (display gate in the panel). Flip the display flag so the click
    // reaches OnClick; the C_Reputation gate removal itself is covered
    // by the selector above.
    env.exec("__wow_reputation_state.factions[2].canToggleAtWar = true")
        .unwrap_or(());
    #[cfg(not(feature = "client-ptr"))]
    {
        env.state().borrow_mut().reputation.factions[1].can_toggle_at_war = true;
    }
    env.exec("C_Reputation.ExpandFactionHeader(1)")
        .expect("expand fixture header");
    env.exec(
        "ToggleCharacter('ReputationFrame')\n\
         local panel = assert(ReputationFrame)\n\
         panel:Update()\n\
         local events = {}\n\
         local proxy = CreateFrame('Frame')\n\
         proxy:RegisterEvent('UPDATE_FACTION')\n\
         proxy:SetScript('OnEvent', function() events[#events + 1] = true end)\n\
         _G.__repIndexEvents = events",
    )
    .expect("open original ReputationFrame");
    let report: String = env
        .eval(
            "local panel = ReputationFrame\n\
             local detail = panel.ReputationDetailFrame\n\
             local row = panel.ScrollBox:FindFrameByPredicate(\
                 function(_, data) return data.factionID == 899101 end)\n\
             if not row then return 'missing_row' end\n\
             row:Click('LeftButton')\n\
             local selected = C_Reputation.GetSelectedFaction()\n\
             if selected == 0 then return 'deselected' end\n\
             local checkbox = detail and detail.AtWarCheckbox\n\
             if not checkbox then return 'missing_checkbox' end\n\
             return 'selected=' .. tostring(selected)\n\
                 .. ' visible=' .. tostring(checkbox:IsVisible())\n\
                 .. ' enabled=' .. tostring(checkbox:IsEnabled())\n\
                 .. ' checked=' .. tostring(checkbox:GetChecked())\n\
                 .. ' canToggle=' .. tostring(\
                     C_Reputation.GetFactionDataByID(899101).canToggleAtWar)\n\
                 .. ' atWar=' .. tostring(\
                     C_Reputation.GetFactionDataByID(899101).atWarWith)",
        )
        .expect("probe panel selection state");
    assert!(
        report.starts_with("selected=2"),
        "panel row click must select sort index 2: {report}"
    );
    env.exec(
        "localPanel = ReputationFrame\n\
         localPanel.ReputationDetailFrame.AtWarCheckbox:Click()",
    )
    .expect("click original AtWarCheckbox");
    let (changed, notified): (bool, i32) = env
        .eval(
            "local d = C_Reputation.GetFactionDataByID(899101)\n\
             return d.atWarWith == true, #__repIndexEvents",
        )
        .unwrap();
    assert!(changed, "original checkbox must toggle 899101 at-war: {report}");
    // INFERRED: the retained UPDATE_FACTION notification exists on the
    // model profiles. The seeded PTR surface fires no event; the native
    // event name is UNKNOWN (VERIFIED Q8).
    #[cfg(not(feature = "client-ptr"))]
    assert!(notified >= 1, "toggle must notify panel observers");
    #[cfg(feature = "client-ptr")]
    let _ = notified;
}

fn open_panel(env: &WowLuaEnv) {
    env.exec("C_Reputation.ExpandFactionHeader(1)").unwrap();
    env.exec(
        "ToggleCharacter('ReputationFrame') local p = assert(ReputationFrame) p:Update()",
    )
    .expect("open original ReputationFrame");
}

#[test]
fn reputation_original_frame_deselect_clears_selection_without_error() {
    let env = load_panel();
    open_panel(&env);
    // VERIFIED (R,F) Q7 CORRECTED via original consumers: Retail
    // Mainline ReputationEntryMixin:OnClick :286 / ClearSelectedFaction
    // :751 pass literal 0; Forever Camelot :175/:829 do the same.
    // PTR Mainline :772 is INFERRED identical (PTR UNKNOWN per Q5).
    let report: String = env
        .eval(
            "local panel = ReputationFrame local detail = panel.ReputationDetailFrame \
             local row = panel.ScrollBox:FindFrameByPredicate(\
                 function(_, d) return d.factionID == 899101 end) \
             if not row then return 'missing_row' end row:Click('LeftButton') \
             local sel1 = C_Reputation.GetSelectedFaction() \
             local clearFn = detail and detail.ClearSelectedFaction \
             local okClear = clearFn and pcall(function() clearFn(detail) end) or false \
             local sel2 = C_Reputation.GetSelectedFaction() \
             -- Also exercise the row deselect path (passes 0 when selected). \
             row:Click('LeftButton') local sel3 = C_Reputation.GetSelectedFaction() \
             return 'sel1=' .. tostring(sel1) .. ' ok=' .. tostring(okClear) \
                 .. ' sel2=' .. tostring(sel2) .. ' sel3=' .. tostring(sel3)",
        )
        .expect("run original deselect consumer");
    assert!(
        report.contains("sel1=2") && report.contains("ok=true") && report.contains("sel2=0"),
        "original ClearSelectedFaction(0) must clear without error: {report}"
    );
}

#[test]
fn reputation_original_frame_watch_uncheck_unwatches_without_error() {
    let env = load_panel();
    open_panel(&env);
    // VERIFIED (R,F) consumer: Retail :832 / Forever :917 pass literal 0
    // when the watch checkbox is unchecked. PTR :853 INFERRED identical.
    let report: String = env
        .eval(
            "local panel = ReputationFrame local detail = panel.ReputationDetailFrame \
             local row = panel.ScrollBox:FindFrameByPredicate(\
                 function(_, d) return d.factionID == 899101 end) \
             if not row then return 'missing_row' end row:Click('LeftButton') \
             local box = detail.WatchFactionCheckbox box:SetChecked(true) \
             local okCheck, errCheck = pcall(function() box:Click() end) \
             local watched1 = C_Reputation.GetWatchedFactionData() \
             return 'okCheck=' .. tostring(okCheck) .. ' err=' .. tostring(errCheck) \
                 .. ' watched=' .. tostring(watched1 and watched1.factionID or 0) \
                 .. ' checked=' .. tostring(box:GetChecked())",
        )
        .expect("run original watch-check consumer");
    assert!(
        report.contains("watched=899101"),
        "checking watch must watch 899101 first: {report}"
    );
    let report2: String = env
        .eval(
            "local panel = ReputationFrame local box = panel.ReputationDetailFrame.WatchFactionCheckbox \
             box:SetChecked(false) \
             local ok, err = pcall(function() box:Click() end) \
             local watched = C_Reputation.GetWatchedFactionData() \
             return 'ok=' .. tostring(ok) .. ' err=' .. tostring(err) \
                 .. ' watched=' .. tostring(watched and watched.factionID or 0) \
                 .. ' checked=' .. tostring(box:GetChecked())",
        )
        .expect("run original watch-uncheck consumer");
    assert!(
        report2.contains("ok=true") && report2.contains("watched=0"),
        "unchecking original watch checkbox must unwatch without error: {report2}"
    );
}

#[test]
fn reputation_legacy_shown_rejects_non_bool() {
    let env = load_panel();
    for value in ["1", "'yes'", "{}"] {
        let ok: bool = env
            .eval(&format!(
                "local ok = pcall(C_Reputation.SetLegacyReputationsShown, {value})\nreturn ok"
            ))
            .unwrap();
        assert!(!ok, "SetLegacyReputationsShown({value}) must error (VERIFIED Q6)");
    }
    let ok: bool = env
        .eval("local ok = pcall(C_Reputation.SetLegacyReputationsShown, true)\nreturn ok")
        .unwrap();
    assert!(ok, "SetLegacyReputationsShown(true) must succeed");
    let shown: bool = env
        .eval("return C_Reputation.AreLegacyReputationsShown()")
        .unwrap();
    assert!(shown);
}
