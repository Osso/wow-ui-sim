//! Selected original-consumer proof for the Rust-backed PTR pet-battle PvP queue.
//! VERIFIED consumers: Blizzard_QueueStatusFrame Mainline QueueStatusFrame.lua
//! (`QueueStatusEntry_SetUpPetBattlePvP`, `QueueStatusDropdown_AddPetBattleButtons`)
//! and Blizzard_StaticPopup_Game Mainline StaticPopupSpecial.xml
//! (`PetBattleQueueReadyFrame` OnUpdate gating on `CanAcceptQueuedPVPMatch`).

use crate::common;
use wow_ui_sim::lua_api::WowLuaEnv;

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
    let mut sim = env.state().borrow_mut();
    let queue = &mut sim.pet_battles.runtime.matchmaking;
    queue.status = status;
    queue.estimated_time = 90;
    queue.queued_time_ms = 2500;
    queue.can_accept = can_accept;
}

#[cfg(feature = "client-ptr")]
#[test]
fn original_queue_consumers_track_rust_matchmaking_on_ptr() {
    test_timeout! {
        let env = loaded_env();
        // Idle publishes no pet-battle queue entry; Start alone is not an acknowledgement.
        supply_queue(&env, 0, false);
        env.exec("C_PetBattles.StartPVPMatchmaking()").unwrap();
        let count: i32 = env.eval(
            r#"
            QueueStatusFrame:Update()
            local count = 0
            for entry in QueueStatusFrame.statusEntriesPool:EnumerateActive() do
                if entry.Title:GetText() == PET_BATTLE_PVP_QUEUE then count = count + 1 end
            end
            return count
            "#,
        ).unwrap();
        assert_eq!(count, 0, "idle (even after StartPVPMatchmaking) shows no queue entry");

        // Queued and proposal states reach the original queue entry setup.
        supply_queue(&env, 1, false);
        env.exec(
            r#"
            RuntimeQueueEntry = CreateFrame('Frame', nil, UIParent, 'QueueStatusEntryTemplate')
            QueueStatusEntry_SetUpPetBattlePvP(RuntimeQueueEntry)
            assert(RuntimeQueueEntry.Title:GetText() == PET_BATTLE_PVP_QUEUE)
            assert(not RuntimeQueueEntry.Status:IsShown())
            assert(RuntimeQueueEntry.AverageWait:IsShown() and RuntimeQueueEntry.TimeInQueue:IsShown())
            assert(RuntimeQueueEntry.queuedTime == 2.5)
            "#,
        ).expect("queued state reaches original entry setup");
        supply_queue(&env, 3, true);
        env.exec(
            r#"
            QueueStatusEntry_SetUpPetBattlePvP(RuntimeQueueEntry)
            assert(RuntimeQueueEntry.Status:IsShown())
            assert(RuntimeQueueEntry.Status:GetText() == QUEUED_STATUS_PROPOSAL)
            assert(not RuntimeQueueEntry.TimeInQueue:IsShown())
            "#,
        ).expect("proposal state reaches original entry setup");

        // The original ready-popup gates its Accept button on CanAccept, and
        // its original OnClick accepts into the entry state.
        env.exec(
            r#"
            PetBattleQueueReadyFrame.AcceptButton:Disable()
            PetBattleQueueReadyFrame:GetScript('OnUpdate')(PetBattleQueueReadyFrame)
            assert(PetBattleQueueReadyFrame.AcceptButton:IsEnabled())
            PetBattleQueueReadyFrame.AcceptButton:Click()
            assert(C_PetBattles.GetPVPMatchmakingInfo() == 'entry')
            assert(not C_PetBattles.CanAcceptQueuedPVPMatch())
            "#,
        ).expect("ready popup accepts the proposal");
        assert_eq!(
            env.state().borrow_mut().pet_battles.runtime.take_requests(),
            vec![wow_ui_sim::c_api::pet_battle_runtime_model::PetBattleRequest::StartMatchmaking,
                 wow_ui_sim::c_api::pet_battle_runtime_model::PetBattleRequest::AcceptMatch],
            "Start and Accept publish one host request each"
        );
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
