//! PTR 70493 world-map queries through the original selected consumers.
//! Selectors: `WorldMapFilterMixin:Get` (`C_Minimap.IsFilteredOut`),
//! `WorldMapFilterMixin:GetDefault` (`C_Minimap.GetDefaultTrackingValue`),
//! `WorldMapBountyBoard` (`C_QuestLog.GetBountiesForMapID`),
//! `WorldMapThreatFrameMixin:Refresh` (`C_QuestLog.HasActiveThreats` +
//! `C_QuestLog.GetActiveThreatMaps`).

#![cfg(feature = "client-ptr")]

use crate::common::load_game_startup_inventory;
use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::QuestBounty;

fn load_env() -> WowLuaEnv {
    assert_eq!(ACTIVE, ClientProfile::Ptr);
    let env = WowLuaEnv::new().expect("PTR Lua environment should initialize");
    env.state().borrow_mut().populate_shipped_scenario();
    let blizzard_ui = wow_ui_sim::paths::default_blizzard_ui_addons_path()
        .expect("PTR Blizzard UI cache should be available");
    env.state().borrow_mut().addon_base_paths = vec![blizzard_ui];
    wow_ui_sim::xml::register_intrinsic_templates();
    load_game_startup_inventory(&env);
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env
}

#[test]
fn ptr_world_map_tracking_defaults_follow_filter_masks() {
    let env = load_env();
    env.exec(
        r#"
        local button = CreateFromMixins(WorldMapTrackingOptionsButtonMixin)
        button:BuildFilterTable()
        local off = button:GetWorldMapFilter('trivialQuests')
        local on = button:GetWorldMapFilter('showAccountCompletedQuests')
        assert(off:GetDefault() == false)
        assert(on:GetDefault() == true)
        assert(C_Minimap.GetDefaultTrackingValue(0) == true)
        assert(C_Minimap.GetDefaultTrackingValue(2097152 + 1024) == false)
        assert(C_Minimap.GetDefaultTrackingValue(2097152) == true)
        assert(C_Minimap.GetDefaultTrackingValue(1024) == false)
        assert(not pcall(C_Minimap.IsFilteredOut, {}))
        assert(C_Minimap.IsFilteredOut(1024))
        assert(not C_Minimap.IsFilteredOut(2097152))
        assert(not C_Minimap.IsFilteredOut(2097152 + 1024))
        assert(not C_Minimap.IsFilteredOut(0))
        "#,
    )
    .expect("original world-map filters must observe both PTR defaults");
}

#[test]
fn ptr_world_map_bounty_board_reads_supplied_bounties() {
    let env = load_env();
    {
        let mut state = env.state().borrow_mut();
        state.bounty_set_maps.insert(98701, vec![2248]);
        state.quest_log_entries.bounties_by_set.insert(
            98701,
            vec![QuestBounty {
                quest_id: 701,
                faction_id: 72,
                icon: Some(83),
                num_objectives: 2,
                turnin_requirement_text: Some("Return to camp".to_string()),
            }],
        );
    }
    env.exec(
        r#"
        WorldMapFrame:SetMapID(2248)
        local board = CreateFrame('Frame', nil, WorldMapFrame, 'WorldMapBountyBoardTemplate')
        board:Refresh()
        assert(#board.bounties == 1 and board.bounties[1].questID == 701)
        assert(board.bounties[1].factionID == 72 and board.bounties[1].icon == 83)
        assert(board.bounties[1].numObjectives == 2)
        assert(board.bounties[1].turninRequirementText == 'Return to camp')
        assert(not pcall(C_QuestLog.GetBountiesForMapID, {}))
    "#,
    )
    .expect("original PTR bounty board must read the supplied bounty");
    env.state()
        .borrow_mut()
        .quest_log_entries
        .bounties_by_set
        .insert(98701, vec![]);
    env.exec(
        r#"
        local bounties = C_QuestLog.GetBountiesForMapID(2248)
        assert(type(bounties) == 'table' and #bounties == 0)
        assert(C_QuestLog.GetBountiesForMapID(-98701) == nil)
        "#,
    )
    .expect("resolved empty and missing PTR maps must differ");
}

#[test]
fn ptr_world_map_threat_frame_reads_quest_log_flags() {
    let env = load_env();
    let quest_id = env
        .state()
        .borrow()
        .quest_log_entries
        .entries
        .first()
        .expect("seed quest")
        .quest_id;
    env.state()
        .borrow_mut()
        .quest_log_entries
        .threat_entry_flags
        .insert(quest_id, 8);
    env.exec(
        r#"
        local frame = CreateFrame('Frame', nil, WorldMapFrame, 'WorldMapThreatFrameTemplate')
        frame:Refresh()
        assert(C_QuestLog.HasActiveThreats() == true)
        assert(select('#', C_QuestLog.GetActiveThreatMaps()) == 0)
        "#,
    )
    .expect("original PTR threat frame must query the active quest");
    env.state()
        .borrow_mut()
        .quest_log_entries
        .threat_entry_flags
        .insert(quest_id, 8 | 32);
    env.exec(
        r#"
        assert(C_QuestLog.HasActiveThreats() == false)
        "#,
    )
    .expect("excluded PTR quest flags must not count as active threats");
}

#[test]
fn ptr_active_threat_maps_follow_supplied_snapshot() {
    let env = load_env();
    env.state()
        .borrow_mut()
        .quest_log_entries
        .map_observations
        .threat_maps = vec![2248, 2214];
    env.exec(
        r#"
        local maps = C_QuestLog.GetActiveThreatMaps()
        assert(type(maps) == 'table' and #maps == 2 and maps[1] == 2248 and maps[2] == 2214)
        "#,
    )
    .expect("supplied PTR threat maps must be returned in order");
    env.state()
        .borrow_mut()
        .quest_log_entries
        .map_observations
        .threat_maps = vec![];
    env.exec("assert(select('#', C_QuestLog.GetActiveThreatMaps()) == 0)")
        .expect("empty supplied PTR threat maps return no values");
}
