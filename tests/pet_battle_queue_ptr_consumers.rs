//! Selected original-consumer proof for the Rust-backed PTR pet-battle PvP queue.
//! VERIFIED consumers: Blizzard_QueueStatusFrame Mainline QueueStatusFrame.lua
//! (`QueueStatusEntry_SetUpPetBattlePvP`, `QueueStatusDropdown_AddPetBattleButtons`)
//! and Blizzard_StaticPopup_Game Mainline StaticPopupSpecial.xml
//! (`PetBattleQueueReadyFrame` OnUpdate gating on `CanAcceptQueuedPVPMatch`).
//! INFERRED: PTR native return parity (the PTR API documentation declares
//! none of the four queue calls); PTR idle returns `nil, nil, nil`. The
//! consumer computes `GetTime() - queuedTime`, so the third value is in seconds.

use crate::common;
#[cfg(feature = "client-ptr")]
use wow_ui_sim::c_api::pet_battle_runtime_model::PetBattleRequest;
use wow_ui_sim::lua_api::WowLuaEnv;

const IDLE_ENTRY_COUNT: &str = r#"
QueueStatusFrame:Update()
local count = 0
for entry in QueueStatusFrame.statusEntriesPool:EnumerateActive() do
    if entry.Title:GetText() == PET_BATTLE_PVP_QUEUE then count = count + 1 end
end
return count
"#;

fn loaded_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.set_screen_size(1024.0, 768.0);
    env.state().borrow_mut().addon_base_paths = vec![common::blizzard_ui_dir()];
    common::supply_empty_forever_spellbook_outfits(&env);
    common::load_game_startup_inventory(&env);
    env.apply_post_load_workarounds();
    env.exec(
        "assert(C_AddOns.LoadAddOn('Blizzard_PetBattleUI')); \
         assert(C_AddOns.LoadAddOn('Blizzard_QueueStatusFrame')); \
         assert(C_AddOns.LoadAddOn('Blizzard_StaticPopup_Game'))",
    )
    .expect("load original queue consumers");
    env
}

fn supply_queue(env: &WowLuaEnv, status: u8, can_accept: bool) {
    let label = match status {
        0 => "nil",
        1 => "'queued'",
        2 => "'suspended'",
        3 => "'proposal'",
        4 => "'entry'",
        _ => unreachable!("queue status codes 0..4 only"),
    };
    env.exec(&format!(
        "A_Admin.SetPetBattleMatchmakingInfo({label}, 90, 2500, {can_accept})"
    ))
    .expect("supply matchmaking state through the admin setter");
}

fn select_count(env: &WowLuaEnv, call: &str) -> i32 {
    let code = format!("return select('#', {call})");
    env.eval(&code).unwrap()
}

fn assert_start_records_request(env: &WowLuaEnv) {
    assert!(
        !env.state().borrow().pet_battles.is_matchmaking,
        "no matchmaking request recorded yet"
    );
    #[cfg(feature = "client-ptr")]
    assert_eq!(
        env.state().borrow().pet_battles.runtime.requests,
        Vec::<PetBattleRequest>::new(),
        "host request list starts empty"
    );
    assert_eq!(
        select_count(env, "C_PetBattles.StartPVPMatchmaking()"),
        0,
        "Start returns 0 values"
    );
    assert!(
        env.state().borrow().pet_battles.is_matchmaking,
        "Start records a host request (no-op Start must fail here)"
    );
    #[cfg(feature = "client-ptr")]
    assert_eq!(
        env.state().borrow().pet_battles.runtime.requests,
        vec![PetBattleRequest::StartMatchmaking],
        "Start appends exactly one StartMatchmaking host request"
    );
}

fn assert_idle_queue_entry(env: &WowLuaEnv) {
    supply_queue(env, 0, false);
    assert_start_records_request(env);
    assert_eq!(
        select_count(env, "C_PetBattles.GetPVPMatchmakingInfo()"),
        3,
        "idle returns 3 values"
    );
    let idle: String = env
        .eval("local s, a, b = C_PetBattles.GetPVPMatchmakingInfo(); return tostring(s) .. ',' .. tostring(a) .. ',' .. tostring(b)")
        .unwrap();
    assert_eq!(idle, "nil,nil,nil", "PTR idle invents no numbers");
    let count: i32 = env.eval(IDLE_ENTRY_COUNT).unwrap();
    assert_eq!(count, 0, "idle (even after Start) shows no queue entry");
    assert_eq!(
        select_count(env, "C_PetBattles.AcceptQueuedPVPMatch()"),
        0,
        "Accept returns 0 values"
    );
    let still: String = env
        .eval("return tostring(C_PetBattles.GetPVPMatchmakingInfo())")
        .unwrap();
    assert_eq!(still, "nil", "Accept outside a proposal changes nothing");
}

fn assert_queued_entry(env: &WowLuaEnv) {
    supply_queue(env, 1, false);
    let queued: String = env
        .eval("local s, a, b = C_PetBattles.GetPVPMatchmakingInfo(); return s .. ',' .. a .. ',' .. b")
        .unwrap();
    assert_eq!(
        queued, "queued,90,2.5",
        "2500 host milliseconds are 2.5 seconds"
    );
    assert_eq!(
        select_count(env, "C_PetBattles.GetPVPMatchmakingInfo()"),
        3,
        "queued returns 3 values"
    );
    env.exec(
        r#"
        RuntimeQueueEntry = CreateFrame('Frame', nil, UIParent, 'QueueStatusEntryTemplate')
        QueueStatusEntry_SetUpPetBattlePvP(RuntimeQueueEntry)
        assert(RuntimeQueueEntry.Title:GetText() == PET_BATTLE_PVP_QUEUE)
        assert(not RuntimeQueueEntry.Status:IsShown())
        assert(RuntimeQueueEntry.AverageWait:IsShown() and RuntimeQueueEntry.TimeInQueue:IsShown())
        assert(RuntimeQueueEntry.queuedTime == 2.5)
        "#,
    )
    .expect("queued state reaches original entry setup");
}

fn assert_proposal_and_popup(env: &WowLuaEnv) {
    supply_queue(env, 3, true);
    env.exec(
        r#"
        QueueStatusEntry_SetUpPetBattlePvP(RuntimeQueueEntry)
        assert(RuntimeQueueEntry.Status:IsShown())
        assert(RuntimeQueueEntry.Status:GetText() == QUEUED_STATUS_PROPOSAL)
        assert(not RuntimeQueueEntry.TimeInQueue:IsShown())
        "#,
    )
    .expect("proposal state reaches original entry setup");
    assert_eq!(
        select_count(env, "C_PetBattles.CanAcceptQueuedPVPMatch()"),
        1,
        "CanAccept returns 1 value"
    );
}

fn assert_popup_accepts(env: &WowLuaEnv) {
    env.exec(
        r#"
        local accept_pvp_match = C_PetBattles.AcceptQueuedPVPMatch
        C_PetBattles.AcceptQueuedPVPMatch = function(...)
            PopupAcceptResultCount = select('#', accept_pvp_match(...))
        end
        PetBattleQueueReadyFrame.AcceptButton:Disable()
        PetBattleQueueReadyFrame:GetScript('OnUpdate')(PetBattleQueueReadyFrame)
        assert(PetBattleQueueReadyFrame.AcceptButton:IsEnabled())
        PopupAcceptResultCount = -1
        PetBattleQueueReadyFrame.AcceptButton:Click()
        assert(C_PetBattles.GetPVPMatchmakingInfo() == 'entry')
        assert(not C_PetBattles.CanAcceptQueuedPVPMatch())
        "#,
    )
    .expect("ready popup accepts the proposal");
    let click_count: i32 = env.eval("return PopupAcceptResultCount").unwrap();
    assert_eq!(click_count, 0, "popup-click Accept returns 0 values");
    #[cfg(feature = "client-ptr")]
    assert_accept_request_recorded(env);
}

#[cfg(feature = "client-ptr")]
fn assert_accept_request_recorded(env: &WowLuaEnv) {
    assert_eq!(
        env.state().borrow().pet_battles.runtime.requests,
        vec![
            PetBattleRequest::StartMatchmaking,
            PetBattleRequest::AcceptMatch
        ],
        "popup Accept appends exactly one AcceptMatch host request"
    );
}

#[cfg(feature = "client-ptr")]
#[test]
fn original_queue_consumers_track_rust_matchmaking_on_ptr() {
    test_timeout! {
        let env = loaded_env();
        assert_idle_queue_entry(&env);
        assert_queued_entry(&env);
        assert_proposal_and_popup(&env);
        assert_popup_accepts(&env);
        let accepted: String = env
            .eval("return tostring(C_PetBattles.GetPVPMatchmakingInfo())")
            .unwrap();
        assert_eq!(accepted, "entry", "popup Accept reaches entry state");
    }
}

#[cfg(feature = "client-ptr")]
#[test]
fn ptr_pet_battles_has_no_fabricated_members() {
    let env = WowLuaEnv::new().expect("Lua environment");
    let result: String = env
        .eval(
            r#"
        if C_PetBattles._state ~= nil then return "state" end
        if C_PetBattles.GetPetInfoByPetID ~= nil then return "pet-info" end
        if type(C_PetBattles.GetPVPMatchmakingInfo) ~= "function" then return "queue-info" end
        if type(C_PetBattles.CanAcceptQueuedPVPMatch) ~= "function" then return "can-accept" end
        if type(C_PetBattles.StartPVPMatchmaking) ~= "function" then return "start" end
        if type(C_PetBattles.AcceptQueuedPVPMatch) ~= "function" then return "accept" end
        return "ok"
        "#,
        )
        .expect("pet-battle publication probe");
    assert_eq!(result, "ok");
}

#[cfg(feature = "client-ptr")]
#[test]
fn ptr_flag_is_not_published_as_global() {
    let env = WowLuaEnv::new().expect("Lua environment");
    let leaked: bool = env
        .eval("return rawget(_G, '__wow_pet_battle_ptr') ~= nil")
        .unwrap();
    assert!(!leaked, "__wow_pet_battle_ptr must stay nil");
}
