//! Integration tests for the glyph cursor globals registered in
//! `src/lua_api/globals/real/glyph_state.rs`.

use wow_ui_sim::lua_api::WowLuaEnv;

fn source_path(relative_path: &str) -> std::path::PathBuf {
    std::path::PathBuf::from(env!("WOW_UI_SIM_TEST_SOURCE_ROOT")).join(relative_path)
}

/// Retail, PTR and Forever have no glyph events; the state changes are the same there.
fn listen_for_glyph_events(env: &WowLuaEnv) -> bool {
    let known = wow_ui_sim::event::is_registerable_event("GLYPH_ADDED");
    env.exec(&format!(
        "events_seen = {{}}\n\
         local f = CreateFrame('Frame')\n\
         if {known} then f:RegisterEvent('GLYPH_ADDED') f:RegisterEvent('GLYPH_REMOVED') end\n\
         f:SetScript('OnEvent', function(_, event, sid) table.insert(events_seen, event .. sid) end)"
    ))
    .expect("listen for glyph events");
    known
}

fn assert_glyph_events(env: &WowLuaEnv, known: bool, expected: &str) {
    let seen: String = env.eval("return table.concat(events_seen, ',')").unwrap();
    assert_eq!(seen, if known { expected } else { "" });
}

fn arm_cursor_glyph(env: &WowLuaEnv, name: &str) {
    let mut state = env.state().borrow_mut();
    state.glyph.pending_glyph_name = Some(name.to_string());
    state.glyph.pending_glyph_removal = false;
}

#[test]
fn glyph_globals_live_under_real_globals_boundary() {
    assert!(
        !source_path("src/lua_api/globals/glyph_state.rs").exists(),
        "glyph globals are modeled through SimState and belong under globals::real",
    );
    assert!(
        source_path("src/lua_api/globals/real/glyph_state.rs").exists(),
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

#[test]
fn attach_glyph_to_spell_inscribes_and_clears_pending() {
    let env = WowLuaEnv::new().expect("env");
    arm_cursor_glyph(&env, "Glyph of Holy Light");

    let known = listen_for_glyph_events(&env);
    env.exec("AttachGlyphToSpell(635)")
        .expect("AttachGlyphToSpell");

    let state = env.state().borrow();
    assert_eq!(
        state.glyph.attached_glyphs.get(&635),
        Some(&"Glyph of Holy Light".to_string()),
    );
    assert!(state.glyph.pending_glyph_name.is_none());
    assert!(!state.glyph.pending_glyph_removal);
    drop(state);

    assert_glyph_events(&env, known, "GLYPH_ADDED635");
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

    let known = listen_for_glyph_events(&env);
    env.exec("AttachGlyphToSpell(635)")
        .expect("AttachGlyphToSpell removal");

    let state = env.state().borrow();
    assert!(!state.glyph.attached_glyphs.contains_key(&635));
    assert!(state.glyph.pending_glyph_name.is_none());
    assert!(!state.glyph.pending_glyph_removal);
    drop(state);

    assert_glyph_events(&env, known, "GLYPH_REMOVED635");
}

#[test]
fn attach_glyph_to_spell_is_noop_without_pending() {
    let env = WowLuaEnv::new().expect("env");
    let known = listen_for_glyph_events(&env);
    env.exec("AttachGlyphToSpell(635)")
        .expect("AttachGlyphToSpell noop");

    assert_glyph_events(&env, known, "");
    assert!(env.state().borrow().glyph.attached_glyphs.is_empty());
}
