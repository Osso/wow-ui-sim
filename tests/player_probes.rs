//! Integration tests for `src/lua_api/globals/real/player_probes.rs`.

use wow_ui_sim::lua_api::WowLuaEnv;

fn source_path(relative_path: &str) -> std::path::PathBuf {
    std::path::PathBuf::from(env!("WOW_UI_SIM_TEST_SOURCE_ROOT")).join(relative_path)
}

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("WowLuaEnv init")
}

// ── IsLoggedIn ────────────────────────────────────────────────────────────────

#[test]
fn is_logged_in_reads_sim_state() {
    let env = env();
    // Default is false in SimState::new, but set it explicitly for clarity.
    env.state().borrow_mut().is_logged_in = false;
    let b: bool = env.eval("return IsLoggedIn()").unwrap();
    assert!(!b);
    env.state().borrow_mut().is_logged_in = true;
    let b: bool = env.eval("return IsLoggedIn()").unwrap();
    assert!(b);
}

// ── IsMenuOpen ────────────────────────────────────────────────────────────────

#[test]
#[cfg(not(modern_retail_api))]
fn is_menu_open_reads_sim_state() {
    let env = env();
    let b: bool = env.eval("return IsMenuOpen()").unwrap();
    assert!(!b);
    env.state().borrow_mut().menu_open = true;
    let b: bool = env.eval("return IsMenuOpen()").unwrap();
    assert!(b);
}

// ── IsXPUserDisabled ──────────────────────────────────────────────────────────

#[test]
fn is_xp_user_disabled_reads_sim_state() {
    let env = env();
    let b: bool = env.eval("return IsXPUserDisabled()").unwrap();
    assert!(!b);
    env.state().borrow_mut().xp_disabled = true;
    let b: bool = env.eval("return IsXPUserDisabled()").unwrap();
    assert!(b);
}

// ── PlayerCanTeleport ─────────────────────────────────────────────────────────

#[test]
fn player_can_teleport_defaults_true() {
    let env = env();
    let b: bool = env.eval("return PlayerCanTeleport()").unwrap();
    assert!(
        b,
        "default retail behaviour is that the player can teleport"
    );
}

#[test]
fn player_can_teleport_false_when_flag_off() {
    let env = env();
    env.state().borrow_mut().can_teleport = false;
    let b: bool = env.eval("return PlayerCanTeleport()").unwrap();
    assert!(!b);
}

// ── PlayerHasHearthstone ──────────────────────────────────────────────────────

/// Gives the item ID of a hearthstone in the bags, else nil.
#[cfg(modern_retail_api)]
#[test]
fn player_has_hearthstone_names_the_item_in_the_bags() {
    env()
        .exec(
            r#"
            A_Admin.ClearBags()
            assert(C_Container.PlayerHasHearthstone() == nil)
            A_Admin.AddBagItem(0, 1, 6948, 1)
            assert(C_Container.PlayerHasHearthstone() == 6948)
            "#,
        )
        .unwrap();
}

#[cfg(not(modern_retail_api))]
#[test]
fn player_has_hearthstone_defaults_true() {
    let env = env();
    let b: bool = env.eval("return PlayerHasHearthstone()").unwrap();
    assert!(b);
}

#[cfg(not(modern_retail_api))]
#[test]
fn player_has_hearthstone_false_when_flag_off() {
    let env = env();
    env.state().borrow_mut().has_hearthstone = false;
    let b: bool = env.eval("return PlayerHasHearthstone()").unwrap();
    assert!(!b);
}

#[test]
fn player_probe_globals_live_under_real_globals_boundary() {
    assert!(
        !source_path("src/lua_api/globals/player_probes.rs").exists()
            && !source_path("crates").read_dir().unwrap().any(|dir| dir
                .unwrap()
                .path()
                .join("src/lua_api/globals/player_probes.rs")
                .exists()),
        "player probe globals are modeled through SimState and belong under globals::real",
    );
    assert!(
        source_path("crates/sim-system/src/lua_api/globals/real/player_probes.rs").exists(),
        "player probe globals should stay classified as real modeled Lua globals",
    );
}
