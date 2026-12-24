//! Integration tests for `src/lua_api/globals/pvp_probes.rs`.

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("WowLuaEnv init")
}

// ── IsInActiveWorldPVP ────────────────────────────────────────────────────────

#[test]
fn is_in_active_world_pvp_false_for_contested() {
    let env = env();
    env.state().borrow_mut().world.pvp_type = "contested".into();
    let b: bool = env.eval("return IsInActiveWorldPVP()").unwrap();
    assert!(!b);
}

#[test]
fn is_in_active_world_pvp_true_for_combat_pvp_type() {
    let env = env();
    env.state().borrow_mut().world.pvp_type = "combat".into();
    let b: bool = env.eval("return IsInActiveWorldPVP()").unwrap();
    assert!(b);
}

#[test]
fn is_in_active_world_pvp_true_for_hostile_and_arena() {
    let env = env();
    env.state().borrow_mut().world.pvp_type = "hostile".into();
    assert!(env.eval::<bool>("return IsInActiveWorldPVP()").unwrap());
    env.state().borrow_mut().world.pvp_type = "arena".into();
    assert!(env.eval::<bool>("return IsInActiveWorldPVP()").unwrap());
}

// ── GetPVPDesired ─────────────────────────────────────────────────────────────

#[test]
fn get_pvp_desired_reads_player_pvp_enabled() {
    let env = env();
    // Wrath UnitPopup.lua:352 and :356 compare the result with 1 and 0.
    let probe = if cfg!(feature = "client-wrath") {
        "return GetPVPDesired() == 1"
    } else {
        "return GetPVPDesired()"
    };
    let b: bool = env.eval(probe).unwrap();
    assert!(!b);
    env.state().borrow_mut().player.pvp_enabled = true;
    let b: bool = env.eval(probe).unwrap();
    assert!(b);
}

// ── Names that no client has ──────────────────────────────────────────────────

/// VERIFIED (wowless API dumps) for Retail, PTR, Forever, Mists and Era. INFERRED for Wrath
/// and Anniversary from their vendor files, which do not call one.
#[test]
fn invented_pvp_names_do_not_exist() {
    assert_names_are_nil(&[
        "GetPVPLastHonorGain",
        "IsSubZonePVP",
        "GetHolidayBGInfo",
        "GetWorldPVPAreaInfo",
        "GetLocklistMap",
        "GetLocklistMapName",
        "SetLocklistMap",
        "ClearLocklistMap",
        "ToggleBattlefieldMinimap",
        "DoBattlefieldMaintenance",
        "GetNumBattlegroundEntries",
        "UnitIsPVPSanctioned",
        "DeclineDuel",
        "C_PvP.GetPVPLastHonorGain",
        "C_PvP.IsSubZonePVP",
        "C_PvP.GetPVPDesired",
        "C_PvP.IsInActiveWorldPVP",
    ]);
}

/// VERIFIED (wowless API dumps): Retail, PTR and Forever do not register these names.
/// `Blizzard_LFGUtil` defines `IsInLFDBattlefield` in Lua, so it is nil before the UI loads.
#[cfg(not(classic_client_api))]
#[test]
fn classic_pvp_names_do_not_exist() {
    assert_names_are_nil(&[
        "InActiveBattlefield",
        "IsBattlefieldArena",
        "IsInLFDBattlefield",
        "C_PvP.GetHolidayBGInfo",
        "C_PvP.GetWorldPVPAreaInfo",
        "C_PvP.GetLocklistMap",
        "C_PvP.GetLocklistMapName",
        "C_PvP.SetLocklistMap",
        "C_PvP.ClearLocklistMap",
    ]);
}

/// Only Wrath has these two globals. `C_PvP.JoinBattlefield` replaces the first one.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn wrath_battlefield_globals_do_not_exist() {
    assert_names_are_nil(&["JoinBattlefield", "RequestBattlefieldPositions"]);
}

fn assert_names_are_nil(names: &[&str]) {
    let env = env();
    for name in names {
        let kind: String = env.eval(&format!("return type({name})")).unwrap();
        assert_eq!(kind, "nil", "{name}");
    }
}
