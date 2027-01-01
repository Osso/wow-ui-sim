//! Integration tests for `src/lua_api/globals/battlefield_lfg_probes.rs`.

use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::BattlefieldStatus;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("WowLuaEnv init")
}

// ── GetBattlefieldStatus ──────────────────────────────────────────────────────

#[test]
fn get_battlefield_status_reports_none_when_queue_empty() {
    let env = env();
    let map_name = if ACTIVE.shares_retail_12_api() {
        "''"
    } else {
        "nil"
    };
    env.exec(&format!(
        "local status, name = GetBattlefieldStatus(1)
         assert(status == 'none' and name == {map_name})"
    ))
    .unwrap();
}

#[test]
fn get_battlefield_status_returns_queued_entry_for_matching_index() {
    let env = env();
    {
        let mut st = env.state().borrow_mut();
        st.battlefield_queue.status = BattlefieldStatus::Queued;
        st.battlefield_queue.index = 1;
        st.battlefield_queue.name = "Warsong Gulch".into();
    }
    let (status, map_name): (String, String) = env
        .eval(
            r#"
            local status, mapName = GetBattlefieldStatus(1)
            return status, mapName
            "#,
        )
        .unwrap();
    assert_eq!(status, "queued");
    assert_eq!(map_name, "Warsong Gulch");
}

#[test]
fn get_battlefield_status_none_for_mismatched_index() {
    let env = env();
    {
        let mut st = env.state().borrow_mut();
        st.battlefield_queue.status = BattlefieldStatus::Queued;
        st.battlefield_queue.index = 1;
        st.battlefield_queue.name = "Warsong Gulch".into();
    }
    let status: String = env
        .eval("return select(1, GetBattlefieldStatus(2))")
        .unwrap();
    assert_eq!(status, "none", "other indexes should report an empty queue");
}

#[test]
fn get_battlefield_status_returns_the_values_of_the_client() {
    let env = env();
    let expected = match ACTIVE {
        ClientProfile::Wrath => 7,
        ClientProfile::Mists | ClientProfile::Era | ClientProfile::Anniversary => 15,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever => 9,
    };
    let arity: i32 = env
        .eval("return select('#', GetBattlefieldStatus(1))")
        .unwrap();
    assert_eq!(arity, expected);
}

#[cfg(classic_client_api)]
#[test]
fn classic_battlefield_status_gives_an_empty_slot_a_queue_and_a_usage_error() {
    let env = env();
    env.exec(
        r#"
        -- `nil` values compare too: every position is checked.
        function CheckStatus(index, expected)
            local values = { GetBattlefieldStatus(index) }
            for position = 1, 15 do
                assert(values[position] == expected[position],
                    position .. ": " .. tostring(values[position]))
            end
        end
        EmptySlot = { "none", nil, 0, 0, 0, 0, false, false, false }
        CheckStatus(1, EmptySlot)
        CheckStatus(7, EmptySlot)
        for _, wrong in ipairs({ "text", {}, true }) do
            local ok, message = pcall(GetBattlefieldStatus, wrong)
            assert(not ok and message:find("Usage: GetBattlefieldStatus(id)", 1, true))
        end
        assert(not pcall(GetBattlefieldStatus))
        "#,
    )
    .unwrap();
    {
        let mut sim = env.state().borrow_mut();
        let row = sim
            .pvp_catalog
            .battlegrounds
            .iter_mut()
            .find(|row| row.name == "Warsong Gulch")
            .expect("Warsong Gulch in the battleground list");
        row.game_type = "Capture the Flag".into();
        sim.battlefield_queue.status = BattlefieldStatus::Queued;
        sim.battlefield_queue.index = 1;
        sim.battlefield_queue.name = "Warsong Gulch".into();
        sim.battlefield_queue.instance_id = 12;
        sim.battlefield_queue.suspended = true;
    }
    env.exec(
        r#"
        CheckStatus(1, { "queued", "Warsong Gulch", 12, 0, 0, 0, false, true, true,
            "BATTLEGROUND", "Capture the Flag", nil, false, nil, nil })
        CheckStatus(2, EmptySlot)
        "#,
    )
    .unwrap();
}

// ── GetBattlefieldPortExpiration ─────────────────────────────────────────────

#[test]
fn port_expiration_counts_only_a_confirmed_queue() {
    let env = env();
    let seconds = |index: i32| -> i32 {
        env.eval(&format!("return GetBattlefieldPortExpiration({index})"))
            .unwrap()
    };
    let supply = |status: BattlefieldStatus, seconds: u64| {
        let mut sim = env.state().borrow_mut();
        let deadline = sim.clock_elapsed() + std::time::Duration::from_secs(seconds);
        sim.battlefield_queue.index = 2;
        sim.battlefield_queue.status = status;
        sim.battlefield_queue.expiration_deadline = Some(deadline);
    };
    assert_eq!(seconds(2), 0, "no queue");
    supply(BattlefieldStatus::Queued, 80);
    assert_eq!(seconds(2), 0, "the player still waits");
    supply(BattlefieldStatus::Confirm, 80);
    assert!((60..=80).contains(&seconds(2)));
    assert_eq!(seconds(1), 0, "another slot");
    supply(BattlefieldStatus::Confirm, 0);
    assert_eq!(seconds(2), 0, "no time is left");
    supply(BattlefieldStatus::Active, 80);
    assert_eq!(seconds(2), 0, "the player is inside");
}

// ── GetBattlefieldInstanceRunTime ─────────────────────────────────────────────

#[test]
fn get_battlefield_instance_run_time_zero() {
    let env = env();
    let ms: i32 = env.eval("return GetBattlefieldInstanceRunTime()").unwrap();
    assert_eq!(ms, 0);
}

// ── GetNumBattlegroundTypes ───────────────────────────────────────────────────

#[test]
fn get_num_battleground_types_reports_seeded_battlegrounds() {
    let env = env();
    let n: i32 = env.eval("return GetNumBattlegroundTypes()").unwrap();
    // The rows of each `BattlemasterList` with flag 16. Vanilla: the rows with a known map.
    let expected = match ACTIVE {
        ClientProfile::Era | ClientProfile::Anniversary => 3,
        ClientProfile::Wrath => 7,
        ClientProfile::WowForever => 3,
        ClientProfile::Retail | ClientProfile::Ptr => 15,
        ClientProfile::Mists => 14,
    };
    assert_eq!(n, expected);
}

// ── GetLFGDungeonInfo / Mode / NumEncounters ──────────────────────────────────

#[test]
fn get_lfg_dungeon_info_nil() {
    let env = env();
    let v: Option<String> = env.eval("return GetLFGDungeonInfo(9999)").unwrap();
    assert_eq!(v, None);
}

#[test]
fn get_lfg_mode_returns_two_nils() {
    let env = env();
    let (a, b): (Option<String>, Option<String>) = env.eval("return GetLFGMode(1)").unwrap();
    assert_eq!(a, None);
    assert_eq!(b, None);
}

#[test]
fn get_lfg_random_cooldown_expiration_is_nil_without_a_cooldown() {
    let env = env();
    let expiration: Option<f64> = env.eval("return GetLFGRandomCooldownExpiration()").unwrap();
    assert_eq!(expiration, None);
}

#[test]
fn get_lfg_dungeon_num_encounters_zero() {
    let env = env();
    let n: i32 = env.eval("return GetLFGDungeonNumEncounters(9999)").unwrap();
    assert_eq!(n, 0);
}
