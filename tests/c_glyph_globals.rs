//! Integration tests for the glyph cursor globals registered in
//! `src/lua_api/globals/real/glyph_state.rs`.

use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

fn source_path(relative_path: &str) -> std::path::PathBuf {
    std::path::PathBuf::from(env!("WOW_UI_SIM_TEST_SOURCE_ROOT")).join(relative_path)
}

fn arm_cursor_glyph(env: &WowLuaEnv, name: &str) {
    let mut state = env.state().borrow_mut();
    state.glyph.pending_glyph_name = Some(name.to_string());
    state.glyph.pending_glyph_removal = false;
}

#[test]
fn glyph_globals_live_under_real_globals_boundary() {
    assert!(
        !source_path("src/lua_api/globals/glyph_state.rs").exists()
            && !source_path("crates").read_dir().unwrap().any(|dir| dir
                .unwrap()
                .path()
                .join("src/lua_api/globals/glyph_state.rs")
                .exists()),
        "glyph globals are modeled through SimState and belong under globals::real",
    );
    assert!(
        source_path("crates/sim-combat/src/lua_api/globals/real/glyph_state.rs").exists(),
        "glyph globals should stay classified as real modeled Lua globals",
    );
}

/// Mists has its glyph sockets: `mists_windows.rs` tests the glyph that waits for one.
#[cfg(not(feature = "client-mists"))]
#[test]
fn has_pending_glyph_cast_tracks_cursor_state() {
    let env = WowLuaEnv::new().expect("env");
    let before: bool = env.eval("return HasPendingGlyphCast()").unwrap();
    assert!(!before);

    arm_cursor_glyph(&env, "Glyph of Flash of Light");
    let after: bool = env.eval("return HasPendingGlyphCast()").unwrap();
    assert!(after);
}

#[test]
fn get_pending_glyph_name_round_trips() {
    let env = WowLuaEnv::new().expect("env");
    let nil_first: bool = env.eval("return GetPendingGlyphName() == nil").unwrap();
    assert!(nil_first);

    arm_cursor_glyph(&env, "Glyph of Holy Shock");
    let name: String = env.eval("return GetPendingGlyphName()").unwrap();
    assert_eq!(name, "Glyph of Holy Shock");
}

#[test]
fn is_pending_glyph_removal_reads_flag() {
    let env = WowLuaEnv::new().expect("env");
    {
        let mut state = env.state().borrow_mut();
        state.glyph.pending_glyph_name = Some("Remove Glyph".to_string());
        state.glyph.pending_glyph_removal = true;
    }
    let removal: bool = env.eval("return IsPendingGlyphRemoval()").unwrap();
    assert!(removal);
}

#[test]
fn has_attached_glyph_checks_map() {
    let env = WowLuaEnv::new().expect("env");
    env.state()
        .borrow_mut()
        .glyph
        .attached_glyphs
        .insert(635, "Glyph of Holy Light".to_string());

    let attached: bool = env.eval("return HasAttachedGlyph(635)").unwrap();
    assert!(attached);

    let missing: bool = env.eval("return HasAttachedGlyph(19750)").unwrap();
    assert!(!missing);
}

#[test]
fn get_current_glyph_name_for_spell_returns_inscribed_name() {
    let env = WowLuaEnv::new().expect("env");
    env.state()
        .borrow_mut()
        .glyph
        .attached_glyphs
        .insert(635, "Glyph of Holy Light".to_string());

    let name: String = env.eval("return GetCurrentGlyphNameForSpell(635)").unwrap();
    assert_eq!(name, "Glyph of Holy Light");

    let missing: bool = env
        .eval("return GetCurrentGlyphNameForSpell(99999) == nil")
        .unwrap();
    assert!(missing);
}

#[test]
fn is_spell_valid_for_pending_glyph_requires_cursor_glyph() {
    let env = WowLuaEnv::new().expect("env");
    let no_cursor: bool = env.eval("return IsSpellValidForPendingGlyph(635)").unwrap();
    assert!(!no_cursor);

    arm_cursor_glyph(&env, "Glyph of Holy Light");
    let with_cursor: bool = env.eval("return IsSpellValidForPendingGlyph(635)").unwrap();
    assert!(with_cursor);
}

const GLYPH_EVENTS: [&str; 4] = [
    "ACTIVATE_GLYPH",
    "GLYPH_ADDED",
    "GLYPH_REMOVED",
    "GLYPH_UPDATED",
];

/// Call `AttachGlyphToSpell(635)` and return each glyph event with its argument and the pending
/// state that a handler reads.
fn attach_and_record(env: &WowLuaEnv) -> String {
    // The names that are no events of this client raise an error, so each has its own pcall.
    env.exec(&format!(
        "glyph_events = {{}}\n\
         local f = CreateFrame('Frame')\n\
         for _, name in ipairs({{'{}'}}) do pcall(f.RegisterEvent, f, name) end\n\
         f:SetScript('OnEvent', function(_, event, id)\n\
             table.insert(glyph_events, table.concat({{event, tostring(id),\n\
                 tostring(HasPendingGlyphCast()), tostring(IsPendingGlyphRemoval())}}, ':'))\n\
         end)\n\
         AttachGlyphToSpell(635)",
        GLYPH_EVENTS.join("','")
    ))
    .expect("AttachGlyphToSpell");
    env.eval("return table.concat(glyph_events, ' ')").unwrap()
}

/// The events of the active client: `ACTIVATE_GLYPH` while the glyph is pending, no event on
/// Mists, and `classic_change` after the change on the older clients.
fn expected_events(removal: bool, classic_change: &str) -> String {
    match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever => {
            format!("ACTIVATE_GLYPH:635:true:{removal}")
        }
        ClientProfile::Mists => String::new(),
        ClientProfile::Wrath | ClientProfile::Era | ClientProfile::Anniversary => {
            format!("{classic_change}:635:false:false")
        }
    }
}

fn assert_no_pending_glyph(env: &WowLuaEnv) {
    let state = env.state().borrow();
    assert!(state.glyph.pending_glyph_name.is_none());
    assert!(!state.glyph.pending_glyph_removal);
}

#[test]
fn attach_glyph_to_spell_inscribes_and_clears_pending() {
    let env = WowLuaEnv::new().expect("env");
    arm_cursor_glyph(&env, "Glyph of Holy Light");

    assert_eq!(
        attach_and_record(&env),
        expected_events(false, "GLYPH_ADDED")
    );
    assert_eq!(
        env.state().borrow().glyph.attached_glyphs.get(&635),
        Some(&"Glyph of Holy Light".to_string()),
    );
    assert_no_pending_glyph(&env);
}

#[test]
fn attach_glyph_to_spell_with_removal_pending_erases_entry() {
    let env = WowLuaEnv::new().expect("env");
    {
        let mut state = env.state().borrow_mut();
        state
            .glyph
            .attached_glyphs
            .insert(635, "Glyph of Holy Light".to_string());
        state.glyph.pending_glyph_name = Some("Remove Glyph".to_string());
        state.glyph.pending_glyph_removal = true;
    }

    assert_eq!(
        attach_and_record(&env),
        expected_events(true, "GLYPH_REMOVED")
    );
    assert!(env.state().borrow().glyph.attached_glyphs.is_empty());
    assert_no_pending_glyph(&env);
}

#[test]
fn attach_glyph_to_spell_is_noop_without_pending() {
    let env = WowLuaEnv::new().expect("env");
    assert_eq!(attach_and_record(&env), "");
    assert!(env.state().borrow().glyph.attached_glyphs.is_empty());
}
