//! Integration tests for `src/lua_api/globals/real/loot_method.rs`.

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("WowLuaEnv init")
}

// ── GetLootMethod ─────────────────────────────────────────────────────────────

#[test]
fn loot_method_refresh_queues_event_for_lua_listeners() {
    let env = env();
    env.exec(
        r#"
        __loot_method_refresh_received = false
        local listener = CreateFrame("Frame")
        listener:RegisterEvent("PARTY_LOOT_METHOD_CHANGED")
        listener:SetScript("OnEvent", function()
            __loot_method_refresh_received = true
        end)
        RequestPartyLootMethod()
        "#,
    )
    .unwrap();

    let queued_events = env.state().borrow_mut().events.drain();
    assert_eq!(queued_events.len(), 1, "one refresh event should be queued");
    assert_eq!(queued_events[0].name, "PARTY_LOOT_METHOD_CHANGED");

    env.fire_event(&queued_events[0].name).unwrap();
    let received: bool = env.eval("return __loot_method_refresh_received").unwrap();
    assert!(received, "Lua listeners should receive the queued refresh event");
}

#[test]
fn get_loot_method_defaults_follow_client_profile() {
    use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
    let env = env();
    let expected_token = match ACTIVE {
        ClientProfile::WowForever => "group",
        ClientProfile::Wrath => "freeforall",
        _ => "personalloot",
    };
    assert!(!env.eval::<bool>("return IsInGroup()").unwrap());
    let legacy: (String, i32, i32) = env.eval("return GetLootMethod()").unwrap();
    // Preserve the simulator's legacy representation; native binding is UNKNOWN.
    assert_eq!(legacy, (expected_token.into(), 0, 0));
    #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
    assert_modern_loot_methods(&env, expected_token);
}

#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
fn assert_modern_loot_methods(env: &WowLuaEnv, expected_token: &str) {
    let (symbol, numeric) = if cfg!(feature = "client-wowforever") {
        ("Group", 3)
    } else {
        ("Personal", 5)
    };
    env.exec(&format!(
        r#"
        local function check(method, token)
            assert(select('#', C_PartyInfo.GetLootMethod()) == 3)
            local actual, party, raid = C_PartyInfo.GetLootMethod()
            assert(actual == method and party == nil and raid == nil)
            assert(GetLootMethod() == token)
        end
        assert(Enum.LootMethod.{symbol} == {numeric})
        check(Enum.LootMethod.{symbol}, '{expected_token}')
        A_Admin.SetPartySize(2)
        assert(C_PartyInfo.SetLootMethod(Enum.LootMethod.Freeforall))
        check(Enum.LootMethod.Freeforall, 'freeforall')
        "#,
    ))
    .unwrap();
}

#[test]
fn get_loot_method_reads_master_indices_from_state() {
    let env = env();
    {
        let mut st = env.state().borrow_mut();
        st.loot_method.method = "master".into();
        st.loot_method.party_master_index = 2;
        st.loot_method.raid_master_index = 5;
    }
    let (method, party_idx, raid_idx): (String, i32, i32) =
        env.eval("return GetLootMethod()").unwrap();
    assert_eq!(method, "master");
    assert_eq!(party_idx, 2);
    assert_eq!(raid_idx, 5);
}

// ── GetMasterLooterThreshold ──────────────────────────────────────────────────

#[test]
fn get_master_looter_threshold_defaults_to_uncommon() {
    let env = env();
    let q: i32 = env.eval("return GetMasterLooterThreshold()").unwrap();
    assert_eq!(q, 2, "retail default master-loot threshold is Uncommon");
}

#[test]
fn get_master_looter_threshold_reads_state() {
    let env = env();
    env.state().borrow_mut().loot_method.threshold = 4; // Epic
    let q: i32 = env.eval("return GetMasterLooterThreshold()").unwrap();
    assert_eq!(q, 4);
}

// ── RequestPartyLootMethod ────────────────────────────────────────────────────

#[test]
fn request_party_loot_method_fires_party_loot_method_changed() {
    let env = env();
    env.exec("RequestPartyLootMethod()").unwrap();
    let fired = env
        .state()
        .borrow()
        .events
        .pending()
        .iter()
        .any(|e| e.name == "PARTY_LOOT_METHOD_CHANGED");
    assert!(
        fired,
        "expected PARTY_LOOT_METHOD_CHANGED to land in the event queue"
    );
}
