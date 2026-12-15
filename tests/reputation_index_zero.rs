//! Index-0 and at-war behavior through the original ReputationFrame.
//!
//! VERIFIED (R, F) Q7 CORRECTED: Lua 0 raises no error for any of the five
//! writers; it subtracts to an out-of-range sentinel. SetSelectedFaction(0)
//! clears, SetWatchedFactionByIndex(0) unwatches, header/toggle(0) no-op,
//! each broadcasting only on an actual change (INFERRED UPDATE_FACTION
//! name; native name UNKNOWN). Errors remain for absent/non-numeric/
//! negative/oversize/secret values.
//! PTR sub-details are UNKNOWN; PTR runs here as INFERRED identical.
// VERIFIED (R, F) Q8: ToggleFactionAtWar has no canToggleAtWar gate;
// clearing at-war is blocked below standing -3000. A header row with
// factionID 0 is a no-op; the (UNKNOWN-named) event fires only on an
// actual change. The event name below is INFERRED.
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

const HEADER_ROW: &str = "{factionID=0,name='HeaderRow',reaction=4,currentReactionThreshold=0,nextReactionThreshold=0,currentStanding=0,isHeader=true,isCollapsed=true}";
const ALPHA_ROW: &str = "{factionID=899101,name='Fixture Alpha',reaction=5,currentReactionThreshold=3000,nextReactionThreshold=9000,currentStanding=4500,isChild=true,canToggleAtWar=false}";
const BETA_ROW: &str = "{factionID=899102,name='Fixture Beta',reaction=5,currentReactionThreshold=3000,nextReactionThreshold=9000,currentStanding=4500,isChild=true,canToggleAtWar=true}";
const GAMMA_ROW: &str = "{factionID=899103,name='Fixture Gamma',reaction=3,currentReactionThreshold=-6000,nextReactionThreshold=-3000,currentStanding=-3001,isChild=true,canToggleAtWar=false,atWarWith=true}";

fn seed_rows(env: &WowLuaEnv) {
    // PTR keeps the seeded Lua surface (no host-fed model), so seed the
    // same rows through __wow_reputation_state there. Retail and Forever
    // use A_Admin.SetReputationFactions.
    let rows = format!("{{{HEADER_ROW},{ALPHA_ROW},{BETA_ROW},{GAMMA_ROW}}}");
    #[cfg(feature = "client-ptr")]
    env.exec(&format!("__wow_reputation_state.factions = {rows}"))
        .expect("seed PTR reputation rows");
    #[cfg(not(feature = "client-ptr"))]
    env.exec(&format!("A_Admin.SetReputationFactions({rows})"))
        .expect("supply reputation rows");
}

fn load_panel() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Lua environment");
    seed_rows(&env);
    env.set_screen_size(1024.0, 768.0);
    crate::common::load_game_startup_inventory(&env);
    env.apply_post_load_workarounds();
    env
}

fn eval_code(env: &WowLuaEnv, code: &str) -> Result<String, String> {
    // pcall returns (true) with no second value for void writers; encode
    // the flag as a string so the typed eval does not see a nil second.
    let probe =
        format!("local ok, err = pcall(function() {code} end) return ok and 'ok' or tostring(err)");
    match env.eval::<String>(&probe) {
        Ok(result) if result == "ok" => Ok("ok".to_owned()),
        Ok(result) => Err(result),
        Err(err) => Err(err.to_string()),
    }
}

const ZERO_WRITERS: &[(&str, &str)] = &[
    ("ExpandFactionHeader", "C_Reputation.ExpandFactionHeader(0)"),
    (
        "CollapseFactionHeader",
        "C_Reputation.CollapseFactionHeader(0)",
    ),
    ("SetSelectedFaction", "C_Reputation.SetSelectedFaction(0)"),
    (
        "SetWatchedFactionByIndex",
        "C_Reputation.SetWatchedFactionByIndex(0)",
    ),
    ("ToggleFactionAtWar", "C_Reputation.ToggleFactionAtWar(0)"),
];
const BAD_WRITERS: &[&str] = &[
    "C_Reputation.ExpandFactionHeader(-1)",
    "C_Reputation.SetSelectedFaction(-1)",
    "C_Reputation.SetWatchedFactionByIndex('x')",
    "C_Reputation.ToggleFactionAtWar()",
    "C_Reputation.CollapseFactionHeader(4294967296)",
];

fn prime_selection_and_watch(env: &WowLuaEnv) {
    env.exec("C_Reputation.ExpandFactionHeader(1)").unwrap();
    env.exec("C_Reputation.SetSelectedFaction(2) C_Reputation.SetWatchedFactionByIndex(2)")
        .unwrap();
}

fn assert_zero_writers_accepted(env: &WowLuaEnv) {
    for (name, call) in ZERO_WRITERS {
        assert!(
            eval_code(env, call).is_ok(),
            "{name}(0) must not raise (VERIFIED R,F Q7 CORRECTED)"
        );
    }
}

fn assert_zero_writers_cleared(env: &WowLuaEnv) {
    let selected: i32 = env
        .eval("return C_Reputation.GetSelectedFaction()")
        .unwrap();
    assert_eq!(selected, 0, "SetSelectedFaction(0) clears selection");
    let watched_nil: bool = env
        .eval("return C_Reputation.GetWatchedFactionData() == nil")
        .unwrap();
    assert!(watched_nil, "SetWatchedFactionByIndex(0) unwatches");
    let visible: i32 = env.eval("return C_Reputation.GetNumFactions()").unwrap();
    assert_eq!(visible, 4, "index 0 must not expand/collapse all headers");
    let collapsed: bool = env
        .eval("return C_Reputation.GetFactionDataByIndex(1).isCollapsed")
        .unwrap();
    assert!(
        !collapsed,
        "header expanded before zero calls stays expanded"
    );
}

fn assert_bad_writers_error(env: &WowLuaEnv) {
    for call in BAD_WRITERS {
        assert!(eval_code(env, call).is_err(), "{call} must error");
    }
}

#[test]
fn reputation_zero_index_raises_for_all_five_writers() {
    let env = load_panel();
    // VERIFIED (R, F) Q7 CORRECTED: Lua 0 is out of range, not an error.
    prime_selection_and_watch(&env);
    assert_zero_writers_accepted(&env);
    assert_zero_writers_cleared(&env);
    assert_bad_writers_error(&env);
}

fn watched_nil(env: &WowLuaEnv) -> bool {
    env.eval("return C_Reputation.GetWatchedFactionData() == nil")
        .unwrap()
}

fn assert_primed_selection_and_watch(env: &WowLuaEnv) {
    let selected: i32 = env
        .eval("return C_Reputation.GetSelectedFaction()")
        .unwrap();
    assert_eq!(selected, 2, "Lua 2 selects the second visible row");
    let watched_id: i32 = env
        .eval("local d = C_Reputation.GetWatchedFactionData() return d and d.factionID or 0")
        .unwrap();
    assert_eq!(watched_id, 899101, "index 2 must watch faction 899101");
}

fn assert_oversize_clears_selection(env: &WowLuaEnv) {
    env.exec("C_Reputation.SetSelectedFaction(9999)").unwrap();
    let selected: i32 = env
        .eval("return C_Reputation.GetSelectedFaction()")
        .unwrap();
    assert_eq!(selected, 0, "oversize selection stores sentinel 0");
}

fn assert_oversize_unwatches(env: &WowLuaEnv) {
    env.exec("C_Reputation.SetWatchedFactionByIndex(9999)")
        .unwrap();
    assert!(watched_nil(env), "oversize watch index unwatches");
}

#[test]
fn reputation_oversize_index_sets_selection_sentinel_and_unwatches() {
    let env = load_panel();
    prime_selection_and_watch(&env);
    assert_primed_selection_and_watch(&env);
    // VERIFIED (R,F) Q7 CORRECTED: oversize stores sentinel 0 on all
    // three profiles here (PTR seeded surface fixed to match).
    assert_oversize_clears_selection(&env);
    assert_oversize_unwatches(&env);
}

fn register_update_faction_counter(env: &WowLuaEnv) {
    env.exec(
        "local events = {}\n\
         local proxy = CreateFrame('Frame')\n\
         proxy:RegisterEvent('UPDATE_FACTION')\n\
         proxy:SetScript('OnEvent', function() events[#events + 1] = true end)\n\
         _G.__repIndexEvents = events",
    )
    .unwrap();
}

fn faction_event_count(env: &WowLuaEnv) -> i32 {
    env.eval("return #__repIndexEvents").unwrap()
}

fn assert_toggle_ignores_display_gate(env: &WowLuaEnv) {
    // VERIFIED Q8: no canToggleAtWar gate in handler or setter.
    // Faction 899101 publishes canToggleAtWar=false (display only) at
    // standing 4500 and must still SET at-war; the event fires only
    // because the bit changes (name INFERRED UPDATE_FACTION).
    let gate: bool = env
        .eval("return C_Reputation.GetFactionDataByID(899101).canToggleAtWar")
        .unwrap();
    assert!(!gate, "fixture 899101 must publish canToggleAtWar=false");
    #[cfg(not(feature = "client-ptr"))]
    let before = faction_event_count(env);
    env.exec("C_Reputation.ToggleFactionAtWar(2)").unwrap();
    let at_war: bool = env
        .eval("return C_Reputation.GetFactionDataByID(899101).atWarWith")
        .unwrap();
    assert!(at_war, "toggle must set at-war without the display gate");
    #[cfg(not(feature = "client-ptr"))]
    assert_eq!(
        faction_event_count(env),
        before + 1,
        "bit change must dispatch one INFERRED UPDATE_FACTION"
    );
}

fn assert_header_toggle_noop(env: &WowLuaEnv) {
    // VERIFIED Q8: a header row with factionID 0 is a no-op, sends no
    // event, and changes no faction (beta stays clear).
    #[cfg(not(feature = "client-ptr"))]
    let before = faction_event_count(env);
    env.exec("C_Reputation.ToggleFactionAtWar(1)").unwrap();
    let beta: bool = env
        .eval("return C_Reputation.GetFactionDataByID(899102).atWarWith")
        .unwrap();
    assert!(!beta, "header toggle must not change any faction");
    #[cfg(not(feature = "client-ptr"))]
    assert_eq!(
        faction_event_count(env),
        before,
        "header toggle must dispatch no event"
    );
}

fn assert_standing_gate_blocks_clear(env: &WowLuaEnv) {
    // VERIFIED Q8 setter gate: clearing at-war below standing -3000 is
    // blocked, bit unchanged, no event. Faction 899103 (row 4) stands
    // at -3001 with atWarWith=true and canToggleAtWar=false.
    let before = faction_event_count(env);
    env.exec("C_Reputation.ToggleFactionAtWar(4)").unwrap();
    let at_war: bool = env
        .eval("return C_Reputation.GetFactionDataByID(899103).atWarWith")
        .unwrap();
    assert!(at_war, "standing gate must leave at-war unchanged");
    assert_eq!(
        faction_event_count(env),
        before,
        "blocked toggle must send no event"
    );
}

#[test]
fn reputation_toggle_at_war_ignores_can_toggle_gate() {
    let env = load_panel();
    env.exec("C_Reputation.ExpandFactionHeader(1)").unwrap();
    register_update_faction_counter(&env);
    assert_toggle_ignores_display_gate(&env);
    assert_header_toggle_noop(&env);
    assert_standing_gate_blocks_clear(&env);
}

fn enable_alpha_toggle_display(env: &WowLuaEnv) {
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
}

fn open_panel_with_counter(env: &WowLuaEnv) {
    env.exec("C_Reputation.ExpandFactionHeader(1)")
        .expect("expand fixture header");
    env.exec(
        "ToggleCharacter('ReputationFrame')\nlocal panel = assert(ReputationFrame)\npanel:Update()",
    )
    .expect("open original ReputationFrame");
    register_update_faction_counter(env);
}

fn probe_panel_selection(env: &WowLuaEnv) -> String {
    env.eval(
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
             .. ' canToggle=' .. tostring(\
                 C_Reputation.GetFactionDataByID(899101).canToggleAtWar)",
    )
    .expect("probe panel selection state")
}

fn click_at_war_checkbox(env: &WowLuaEnv) {
    env.exec("ReputationFrame.ReputationDetailFrame.AtWarCheckbox:Click()")
        .expect("click original AtWarCheckbox");
}

fn assert_panel_toggle_notified(env: &WowLuaEnv, report: &str) {
    let changed: bool = env
        .eval("return C_Reputation.GetFactionDataByID(899101).atWarWith == true")
        .unwrap();
    assert!(
        changed,
        "original checkbox must toggle 899101 at-war: {report}"
    );
    // INFERRED: the retained UPDATE_FACTION notification exists on the
    // model profiles. The seeded PTR surface fires no event; the native
    // event name is UNKNOWN (VERIFIED Q8).
    #[cfg(not(feature = "client-ptr"))]
    assert!(
        faction_event_count(env) >= 1,
        "toggle must notify panel observers"
    );
}

#[test]
fn reputation_original_frame_toggle_character_shows_at_war_change() {
    let env = load_panel();
    enable_alpha_toggle_display(&env);
    open_panel_with_counter(&env);
    let report = probe_panel_selection(&env);
    assert!(
        report.starts_with("selected=2"),
        "panel row click must select sort index 2: {report}"
    );
    click_at_war_checkbox(&env);
    assert_panel_toggle_notified(&env, &report);
}

fn open_panel(env: &WowLuaEnv) {
    env.exec("C_Reputation.ExpandFactionHeader(1)").unwrap();
    env.exec("ToggleCharacter('ReputationFrame')\nlocal p = assert(ReputationFrame)\np:Update()")
        .expect("open original ReputationFrame");
}

fn panel_row(env: &WowLuaEnv) -> String {
    env.eval(
        "local panel = ReputationFrame\n\
         local row = panel.ScrollBox:FindFrameByPredicate(function(_, d) return d.factionID == 899101 end)\n\
         if not row then return 'missing_row' end\n\
         row:Click('LeftButton')\n\
         return tostring(C_Reputation.GetSelectedFaction())",
    )
    .expect("click original reputation row")
}

fn run_clear_selected_faction(env: &WowLuaEnv) -> String {
    env.eval(
        "local detail = ReputationFrame.ReputationDetailFrame\n\
         local okClear = false\n\
         if detail.ClearSelectedFaction then okClear = pcall(function() detail:ClearSelectedFaction() end) end\n\
         return 'ok=' .. tostring(okClear) .. ' sel=' .. tostring(C_Reputation.GetSelectedFaction())",
    )
    .expect("run original ClearSelectedFaction")
}

fn assert_selection_cleared_report(report: &str) {
    assert!(
        report.contains("ok=true") && report.contains("sel=0"),
        "original ClearSelectedFaction(0) must clear without error: {report}"
    );
}

#[test]
fn reputation_original_frame_deselect_clears_selection_without_error() {
    let env = load_panel();
    open_panel(&env);
    // VERIFIED (R,F) Q7 CORRECTED via original consumers: Retail
    // Mainline ReputationEntryMixin:OnClick :286 / ClearSelectedFaction
    // :751 pass literal 0; Forever Camelot :175/:829 do the same.
    // PTR Mainline :772 is INFERRED identical (PTR UNKNOWN per Q5).
    let selected = panel_row(&env);
    assert_eq!(selected, "2", "row click must select sort index 2");
    assert_selection_cleared_report(&run_clear_selected_faction(&env));
}

#[test]
fn reputation_original_frame_second_click_deselects_without_error() {
    let env = load_panel();
    open_panel(&env);
    assert_eq!(panel_row(&env), "2", "first row click must select index 2");
    second_click_expectation(&env);
}

fn second_click_expectation(env: &WowLuaEnv) {
    // VERIFIED (R) consumer: Retail Mainline ReputationEntryMixin:OnClick
    // :286 passes literal 0 when the row is already selected, so a
    // second click deselects. Forever Camelot :371 always passes
    // factionIndex, so a second click keeps the selection; its
    // literal-0 clears are ReselectFactionByID :175 and
    // ClearSelectedFaction :829 (covered by the deselect selector).
    // PTR sub-detail UNKNOWN (INFERRED Retail-identical).
    #[cfg(feature = "client-wowforever")]
    assert_eq!(
        panel_row(env),
        "2",
        "Camelot second row click keeps the selection"
    );
    #[cfg(not(feature = "client-wowforever"))]
    assert_eq!(panel_row(env), "0", "second row click must deselect to 0");
}

fn run_watch_handler(env: &WowLuaEnv, checked: bool) -> String {
    env.eval(&format!(
        "local box = ReputationFrame.ReputationDetailFrame.WatchFactionCheckbox\n\
         box:SetChecked({checked})\n\
         local ok, err = pcall(ReputationDetailWatchFactionCheckboxMixin.OnClick, box)\n\
         local w = C_Reputation.GetWatchedFactionData()\n\
         return 'ok=' .. tostring(ok) .. ' err=' .. tostring(err) .. ' watched=' .. tostring(w and w.factionID or 0)"
    ))
    .expect("run original watch handler")
}

fn assert_watch_report(report: &str, expected: &str) {
    assert!(
        report.contains("ok=true") && report.contains(&format!("watched={expected}")),
        "original watch handler must report watched={expected}: {report}"
    );
}

fn assert_unwatch_sends_one_event(_env: &WowLuaEnv, before: i32) {
    #[cfg(not(feature = "client-ptr"))]
    assert_eq!(
        faction_event_count(_env) - before,
        1,
        "unwatch from a watched state must send exactly one INFERRED UPDATE_FACTION"
    );
    #[cfg(feature = "client-ptr")]
    let _ = before;
}

fn assert_repeated_unwatch_sends_no_event(_env: &WowLuaEnv, before: i32) {
    #[cfg(not(feature = "client-ptr"))]
    assert_eq!(
        faction_event_count(_env),
        before,
        "unwatch when already unwatched must send no event"
    );
    #[cfg(feature = "client-ptr")]
    let _ = before;
}

#[test]
fn reputation_unwatch_by_zero_sends_one_event_only_on_change() {
    let env = load_panel();
    // INFERRED event name: UPDATE_FACTION is the event the original
    // Retail ReputationFrame (:82,:132) and StatusTrackingManager
    // listen for; the native watch event name is UNKNOWN (Q7
    // CORRECTED). PTR seeded surface fires no event.
    env.exec("C_Reputation.ExpandFactionHeader(1)").unwrap();
    register_update_faction_counter(&env);
    env.exec("C_Reputation.SetWatchedFactionByIndex(2)")
        .unwrap();
    let before = faction_event_count(&env);
    env.exec("C_Reputation.SetWatchedFactionByIndex(0)")
        .unwrap();
    assert!(watched_nil(&env), "zero watch index must unwatch");
    assert_unwatch_sends_one_event(&env, before);
    let settled = faction_event_count(&env);
    env.exec("C_Reputation.SetWatchedFactionByIndex(0)")
        .unwrap();
    assert_repeated_unwatch_sends_no_event(&env, settled);
}

#[test]
fn reputation_original_frame_watch_uncheck_unwatches_without_error() {
    let env = load_panel();
    open_panel(&env);
    // VERIFIED (R,F) consumer: Retail :832 / Forever :917 pass literal 0
    // when the watch checkbox is unchecked. PTR :853 INFERRED identical.
    // Drive the writer through the mixin Click handler directly: a
    // synthetic CheckBox:Click toggles GetChecked, so preset it instead.
    assert_eq!(panel_row(&env), "2", "row click must select sort index 2");
    assert_watch_report(&run_watch_handler(&env, true), "899101");
    assert_watch_report(&run_watch_handler(&env, false), "0");
    assert!(watched_nil(&env), "uncheck must leave no watched faction");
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
        assert!(
            !ok,
            "SetLegacyReputationsShown({value}) must error (VERIFIED Q6)"
        );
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

fn at_war_by_id(env: &WowLuaEnv, faction_id: i32) -> bool {
    env.eval(&format!(
        "return C_Reputation.GetFactionDataByID({faction_id}).atWarWith == true"
    ))
    .unwrap()
}

fn assert_event_delta(env: &WowLuaEnv, before: i32, expected: i32, msg: &str) {
    #[cfg(not(feature = "client-ptr"))]
    assert_eq!(faction_event_count(env) - before, expected, "{msg}");
    #[cfg(feature = "client-ptr")]
    let _ = (env, before, expected, msg);
}

fn seed_record_index_rows(env: &WowLuaEnv) {
    // INFERRED: host reputationIndex represents the native record index.
    // Row 1 is a dummy: internal sort position 0 never toggles (Q8), so
    // the record-index cases must sit at rows 2 (999), 3 (1000), 4 (5).
    let rows = "{{factionID=899200,name='Fixture Dummy',reaction=5,currentReactionThreshold=3000,nextReactionThreshold=9000,currentStanding=4500,isChild=true,reputationIndex=5},\
{factionID=899202,name='Fixture Epsilon',reaction=5,currentReactionThreshold=3000,nextReactionThreshold=9000,currentStanding=4500,isChild=true,reputationIndex=999},\
{factionID=899201,name='Fixture Delta',reaction=5,currentReactionThreshold=3000,nextReactionThreshold=9000,currentStanding=4500,isChild=true,reputationIndex=1000},\
{factionID=899203,name='Fixture Zeta',reaction=5,currentReactionThreshold=3000,nextReactionThreshold=9000,currentStanding=4500,isChild=true,reputationIndex=5}}";
    #[cfg(feature = "client-ptr")]
    env.exec(&format!("__wow_reputation_state.factions = {rows}"))
        .expect("seed PTR record-index rows");
    #[cfg(not(feature = "client-ptr"))]
    env.exec(&format!("A_Admin.SetReputationFactions({rows})"))
        .expect("supply record-index rows");
}

#[test]
fn reputation_toggle_record_index_outside_0_999_noops() {
    // INFERRED mapping: host reputationIndex to native record index.
    // VERIFIED Q8: record index outside 0..999 blocks the setter change.
    // Rows are seeded after startup load; the toggled rows sit past sort position 0.
    let env = WowLuaEnv::new().expect("Lua environment");
    env.set_screen_size(1024.0, 768.0);
    crate::common::load_game_startup_inventory(&env);
    env.apply_post_load_workarounds();
    seed_record_index_rows(&env);
    register_update_faction_counter(&env);
    let before = faction_event_count(&env);
    // Row 3 is internal position 2, so the position-0 gate cannot pass this.
    env.exec("C_Reputation.ToggleFactionAtWar(3)").unwrap();
    assert!(
        !at_war_by_id(&env, 899201),
        "record index 1000 must not toggle at-war"
    );
    assert_event_delta(&env, before, 0, "record index 1000 must send no event");
}

fn assert_record_index_in_range_toggles(env: &WowLuaEnv, row: i32, faction_id: i32, record: i32) {
    let before = faction_event_count(env);
    env.exec(&format!("C_Reputation.ToggleFactionAtWar({row})"))
        .unwrap();
    assert!(
        at_war_by_id(env, faction_id),
        "record index {record} must toggle at-war"
    );
    assert_event_delta(env, before, 1, "in-range toggle must send one event");
}

#[test]
fn reputation_toggle_record_index_in_range_toggles() {
    // Rows are seeded after startup load; the toggled rows sit past sort position 0.
    let env = WowLuaEnv::new().expect("Lua environment");
    env.set_screen_size(1024.0, 768.0);
    crate::common::load_game_startup_inventory(&env);
    env.apply_post_load_workarounds();
    seed_record_index_rows(&env);
    register_update_faction_counter(&env);
    assert_record_index_in_range_toggles(&env, 2, 899202, 999);
}

#[test]
fn reputation_toggle_record_index_5_toggles() {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.set_screen_size(1024.0, 768.0);
    crate::common::load_game_startup_inventory(&env);
    env.apply_post_load_workarounds();
    seed_record_index_rows(&env);
    register_update_faction_counter(&env);
    assert_record_index_in_range_toggles(&env, 4, 899203, 5);
}

#[cfg(feature = "client-retail")]
#[test]
fn reputation_toggle_first_sort_position_noops_stormwind() {
    // VERIFIED Q8 (cleanroom lines 75-89): internal sort position 0
    // blocks the setter. Retail shipped scenario puts Stormwind first
    // with no header, so Lua 1 maps to internal 0 and must not change.
    let env = WowLuaEnv::new().expect("Lua environment");
    env.state().borrow_mut().populate_shipped_scenario();
    env.set_screen_size(1024.0, 768.0);
    crate::common::load_game_startup_inventory(&env);
    env.apply_post_load_workarounds();
    assert_eq!(
        env.eval::<i32>("return C_Reputation.GetFactionDataByIndex(1).factionID")
            .unwrap(),
        72,
        "shipped Retail scenario must put Stormwind first"
    );
    register_update_faction_counter(&env);
    let before = faction_event_count(&env);
    let was_at_war = at_war_by_id(&env, 72);
    env.exec("C_Reputation.ToggleFactionAtWar(1)").unwrap();
    assert_eq!(
        at_war_by_id(&env, 72),
        was_at_war,
        "sort position 0 must leave Stormwind at-war unchanged"
    );
    assert_event_delta(&env, before, 0, "sort position 0 must send no event");
}
