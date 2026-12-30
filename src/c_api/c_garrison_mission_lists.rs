//! INFERRED (R88dg pending): host-supplied mission records for Retail/Forever consumers.

mod threats;

use std::collections::HashMap;

use crate::c_api::c_garrison_missions::details::add_details;
use crate::c_api::garrison_values::duration_text;
use crate::c_api::helpers::{ensure_namespace, set_table_array};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table_with_capacity, table_get,
    table_set_static, val_to_string,
};
use crate::lua_bridge::{TableBuilder, stack_val, table_set_rust_fn_static};
use crate::server_time::server_time_seconds;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val, runtime_error};

const INPUT_ERROR: &str = "A_Admin.SetGarrisonMissions: expected an array of mission tables";

#[derive(Clone, Debug, Default)]
pub struct GarrisonMissionLists {
    pub missions: Vec<GarrisonMission>,
    threat_inputs: threats::ThreatInputs,
    pub combat_ally_missions: HashMap<u32, u32>,
    pub follower_quality_tables: HashMap<u32, Vec<(u32, f64)>>,
    /// INFERRED (R88do, native evidence pending): supplied NPC interaction state.
    pub at_garrison_mission_npc: bool,
    pub visit_available: bool,
    pub using_party_garrison: bool,
    /// INFERRED (R88dr, native evidence pending): explicit map-tab visibility state.
    pub should_show_map_tab: Option<bool>,
}

#[derive(Clone, Debug)]
pub struct GarrisonMission {
    pub mission_id: u32,
    pub name: String,
    pub follower_type_id: u32,
    pub max_followers: Option<u32>,
    pub instance_id: Option<u32>,
    pub level: u32,
    pub duration_seconds: f64,
    pub duration: String,
    pub time_left: String,
    pub xp: f64,
    pub can_be_completed: bool,
    pub rewards: Vec<GarrisonMissionReward>,
    pub in_progress: bool,
    pub completed: bool,
    pub encounter_icon_info: Option<GarrisonMissionEncounterIconInfo>,
    /// Server time of the start; without it the supplied texts and flags count.
    pub started_at: Option<i64>,
    /// The chance at the start.
    pub success_chance: Option<u32>,
}

impl GarrisonMissionLists {
    pub fn mission(&self, id: u32) -> Option<&GarrisonMission> {
        self.missions
            .iter()
            .find(|mission| mission.mission_id == id)
    }

    pub fn mission_mut(&mut self, id: u32) -> Option<&mut GarrisonMission> {
        let mut missions = self.missions.iter_mut();
        missions.find(|mission| mission.mission_id == id)
    }
}

impl GarrisonMission {
    pub fn is_offered(&self) -> bool {
        !self.in_progress && !self.completed
    }

    /// The whole time when no start is known; zero for a completed mission.
    pub fn seconds_left(&self, now: i64) -> i64 {
        let duration = self.duration_seconds as i64;
        match self.started_at {
            _ if self.completed => 0,
            Some(start) => (start + duration - now).max(0),
            None => duration,
        }
    }

    /// Completed, or started with no time left.
    pub fn is_over(&self, now: i64) -> bool {
        self.completed || (self.in_progress && self.seconds_left(now) == 0)
    }

    fn time_left_text(&self, now: i64) -> String {
        match self.started_at {
            Some(_) => duration_text(self.seconds_left(now)),
            None => self.time_left.clone(),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct GarrisonMissionEncounterIconInfo {
    pub portrait_file_data_id: u32,
    pub mission_scalar: f64,
    pub is_elite: bool,
    pub is_rare: bool,
}

#[derive(Clone, Debug)]
pub struct GarrisonMissionReward {
    pub item_id: Option<u32>,
    pub currency_id: Option<u32>,
    pub quantity: Option<u32>,
    pub title: Option<String>,
}

#[derive(Clone, Copy)]
enum MissionListKind {
    Available,
    InProgress,
    Complete,
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_Garrison")?;
    table_set_rust_fn_static(state, namespace, "GetAvailableMissions", get_available)?;
    table_set_rust_fn_static(state, namespace, "GetInProgressMissions", get_in_progress)?;
    table_set_rust_fn_static(state, namespace, "GetCompleteMissions", get_complete)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetCombatAllyMission",
        get_combat_ally_mission,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetMissionEncounterIconInfo",
        get_mission_encounter_icon_info,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetFollowerQualityTable",
        get_follower_quality_table,
    )?;
    register_mission_npc(state, namespace)
}

fn register_mission_npc(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    use crate::client_profile::ACTIVE;
    if !ACTIVE.shares_retail_12_api() {
        return Ok(());
    }
    // GarrisonInfoDocumentation.lua:437-446 is byte-identical on Retail and Forever.
    table_set_rust_fn_static(
        state,
        namespace,
        "IsAtGarrisonMissionNPC",
        is_at_garrison_mission_npc,
    )?;
    if !ACTIVE.uses_retail_model() {
        return Ok(());
    }
    table_set_rust_fn_static(state, namespace, "CloseMissionNPC", close_mission_npc)?;
    table_set_rust_fn_static(state, namespace, "ShouldShowMapTab", should_show_map_tab)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetLandingPageItems",
        get_landing_page_items,
    )?;
    register_visit_queries(state, namespace)?;
    register_mission_tooltip(state, namespace)
}

fn register_visit_queries(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        namespace,
        "IsVisitGarrisonAvailable",
        visit_available,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "IsUsingPartyGarrison",
        using_party_garrison,
    )
}

fn visit_available(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.garrison_mission_lists.visit_available;
    state.push(Val::Bool(value));
    Ok(1)
}

fn using_party_garrison(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?
        .garrison_mission_lists
        .using_party_garrison;
    state.push(Val::Bool(value));
    Ok(1)
}

fn set_visit_observation(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let available = bool::from_stack(state, 1)?;
    let using_party = bool::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    sim.garrison_mission_lists.visit_available = available;
    sim.garrison_mission_lists.using_party_garrison = using_party;
    Ok(0)
}

// INFERRED legacy Retail publication: FloatingGarrisonFollowerTooltip.lua:635-649.
fn register_mission_tooltip(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    threats::register(state, namespace)?;
    table_set_rust_fn_static(state, namespace, "GetMissionName", get_mission_name)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetFollowerTypeByMissionID",
        get_mission_follower_type,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetMissionMaxFollowers",
        get_mission_max_followers,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetMissionRewardInfo",
        get_mission_reward_info,
    )
}

fn mission_by_argument(state: &LuaState) -> LuaResult<Option<GarrisonMission>> {
    let mission_id =
        read_u32(stack_val(state, 1)).ok_or_else(|| runtime_error("missionID must be a number"))?;
    Ok(borrow_state(state)?
        .garrison_mission_lists
        .mission(mission_id)
        .cloned())
}

fn get_mission_name(state: &mut LuaState) -> LuaResult<u32> {
    let value =
        mission_by_argument(state)?.map_or(Val::Nil, |mission| create_string(state, &mission.name));
    state.push(value);
    Ok(1)
}

fn get_mission_follower_type(state: &mut LuaState) -> LuaResult<u32> {
    let value = mission_by_argument(state)?.map_or(Val::Nil, |mission| {
        Val::Num(f64::from(mission.follower_type_id))
    });
    state.push(value);
    Ok(1)
}

fn get_mission_max_followers(state: &mut LuaState) -> LuaResult<u32> {
    let value = mission_by_argument(state)?
        .and_then(|mission| mission.max_followers)
        .map_or(Val::Nil, |count| Val::Num(f64::from(count)));
    state.push(value);
    Ok(1)
}

fn get_mission_reward_info(state: &mut LuaState) -> LuaResult<u32> {
    let instance_id = read_u32(stack_val(state, 2))
        .ok_or_else(|| runtime_error("missionDBID must be a number"))?;
    let mission =
        mission_by_argument(state)?.filter(|mission| mission.instance_id == Some(instance_id));
    let value = match mission {
        Some(mission) => publish_rewards(state, &mission.rewards)?,
        None => Val::Nil,
    };
    state.push(value);
    Ok(1)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    let builder = builder
        .set_function("SetGarrisonMissions", set_missions)?
        .set_function("SetGarrisonCombatAllyMission", set_combat_ally_mission)?
        .set_function(
            "SetGarrisonFollowerQualityTable",
            set_follower_quality_table,
        )?;
    use crate::client_profile::ACTIVE;
    if !ACTIVE.shares_retail_12_api() {
        return Ok(builder);
    }
    let builder = builder.set_function("SetAtGarrisonMissionNPC", set_at_garrison_mission_npc)?;
    if ACTIVE.uses_retail_model() {
        threats::register_admin(builder)?
            .set_function("SetGarrisonVisitObservation", set_visit_observation)?
            .set_function(
                "SetShouldShowGarrisonMissionMapTab",
                set_should_show_map_tab,
            )
    } else {
        Ok(builder)
    }
}

fn set_missions(state: &mut LuaState) -> LuaResult<u32> {
    let missions = parse_missions(state, stack_val(state, 1))?;
    let mut sim = borrow_state_mut(state)?;
    sim.garrison_mission_lists.missions = missions;
    sim.garrison_mission_lists.threat_inputs.missions.clear();
    Ok(0)
}

fn is_at_garrison_mission_npc(state: &mut LuaState) -> LuaResult<u32> {
    let at_npc = borrow_state(state)?
        .garrison_mission_lists
        .at_garrison_mission_npc;
    state.push(Val::Bool(at_npc));
    Ok(1)
}

fn set_at_garrison_mission_npc(state: &mut LuaState) -> LuaResult<u32> {
    let Val::Bool(at_npc) = stack_val(state, 1) else {
        return Err(runtime_error("bad argument #1 (boolean expected)"));
    };
    borrow_state_mut(state)?
        .garrison_mission_lists
        .at_garrison_mission_npc = at_npc;
    Ok(0)
}

fn close_mission_npc(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?
        .garrison_mission_lists
        .at_garrison_mission_npc = false;
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "GARRISON_MISSION_NPC_CLOSED",
        &[],
    )?;
    Ok(0)
}

fn should_show_map_tab(state: &mut LuaState) -> LuaResult<u32> {
    read_u32(stack_val(state, 1))
        .ok_or_else(|| runtime_error("bad argument #1 (garrisonType must be a number)"))?;
    let should_show = borrow_state(state)?
        .garrison_mission_lists
        .should_show_map_tab
        .unwrap_or(true);
    state.push(Val::Bool(should_show));
    Ok(1)
}

fn set_should_show_map_tab(state: &mut LuaState) -> LuaResult<u32> {
    let Val::Bool(should_show) = stack_val(state, 1) else {
        return Err(runtime_error("bad argument #1 (boolean expected)"));
    };
    borrow_state_mut(state)?
        .garrison_mission_lists
        .should_show_map_tab = Some(should_show);
    Ok(0)
}

// INFERRED from the original Retail landing report (R88h120) and the
// GarrisonFollowerOptions mapping. Report items are started or completed missions,
// not available missions, and both WoD follower types belong to its report.
fn get_landing_page_items(state: &mut LuaState) -> LuaResult<u32> {
    let garrison_type = read_follower_type(stack_val(state, 1), 1)?;
    let missions: Vec<_> = borrow_state(state)?
        .garrison_mission_lists
        .missions
        .iter()
        .filter(|mission| {
            report_follower_type(garrison_type, mission.follower_type_id)
                && (mission.in_progress || mission.completed)
        })
        .cloned()
        .collect();
    let result = create_table_with_capacity(state, missions.len());
    for (index, mission) in missions.iter().enumerate() {
        let row = publish_mission(state, mission)?;
        table_set_static(state, row, "isComplete", Val::Bool(mission.completed));
        set_table_array(state, result, index as i64 + 1, row);
    }
    state.push(result);
    Ok(1)
}

fn report_follower_type(garrison_type: u32, follower_type: u32) -> bool {
    matches!(
        (garrison_type, follower_type),
        (2, 1 | 2) | (3, 4) | (9, 22) | (111, 123)
    )
}

fn get_available(state: &mut LuaState) -> LuaResult<u32> {
    get_missions(state, MissionListKind::Available)
}

fn get_in_progress(state: &mut LuaState) -> LuaResult<u32> {
    get_missions(state, MissionListKind::InProgress)
}

fn get_complete(state: &mut LuaState) -> LuaResult<u32> {
    let follower_type_id = read_follower_type(stack_val(state, 1), 1)?;
    let missions = select_missions(state, follower_type_id, MissionListKind::Complete)?;
    let result = publish_missions(state, &missions)?;
    state.push(result);
    Ok(1)
}

fn get_combat_ally_mission(state: &mut LuaState) -> LuaResult<u32> {
    let follower_type_id = read_follower_type(stack_val(state, 1), 1)?;
    let mission = {
        let sim = borrow_state(state)?;
        let lists = &sim.garrison_mission_lists;
        let mission_id = lists.combat_ally_missions.get(&follower_type_id);
        mission_id.and_then(|id| lists.mission(*id).cloned())
    };
    let result = mission.map_or(Ok(Val::Nil), |mission| publish_mission(state, &mission))?;
    state.push(result);
    Ok(1)
}

fn set_combat_ally_mission(state: &mut LuaState) -> LuaResult<u32> {
    let follower_type_id = read_follower_type(stack_val(state, 1), 1)?;
    let mission_id = read_optional_mission_id(stack_val(state, 2))?;
    let mut sim = borrow_state_mut(state)?;
    let lists = &mut sim.garrison_mission_lists;
    match mission_id {
        Some(mission_id) => {
            validate_combat_ally_mission(lists, follower_type_id, mission_id)?;
            lists
                .combat_ally_missions
                .insert(follower_type_id, mission_id);
        }
        None => {
            lists.combat_ally_missions.remove(&follower_type_id);
        }
    }
    Ok(0)
}

fn read_optional_mission_id(value: Val) -> LuaResult<Option<u32>> {
    match value {
        Val::Nil => Ok(None),
        value => read_u32(value)
            .map(Some)
            .ok_or_else(|| runtime_error("missionID must be a positive integer or nil")),
    }
}

fn validate_combat_ally_mission(
    lists: &GarrisonMissionLists,
    follower_type_id: u32,
    mission_id: u32,
) -> LuaResult<()> {
    let belongs_to_follower_type = lists.missions.iter().any(|mission| {
        mission.mission_id == mission_id && mission.follower_type_id == follower_type_id
    });
    if belongs_to_follower_type {
        Ok(())
    } else {
        Err(runtime_error(
            "missionID must identify a supplied mission of followerTypeID",
        ))
    }
}

fn get_mission_encounter_icon_info(state: &mut LuaState) -> LuaResult<u32> {
    let mission_id = read_u32(stack_val(state, 1))
        .ok_or_else(|| runtime_error("bad argument #1 (missionID must be a number)"))?;
    let info = borrow_state(state)?
        .garrison_mission_lists
        .mission(mission_id)
        .and_then(|mission| mission.encounter_icon_info.clone())
        .unwrap_or_default();
    let result = publish_encounter_icon_info(state, &info);
    state.push(result);
    Ok(1)
}

fn get_follower_quality_table(state: &mut LuaState) -> LuaResult<u32> {
    let follower_type_id = read_follower_type(stack_val(state, 1), 1)?;
    let entries = borrow_state(state)?
        .garrison_mission_lists
        .follower_quality_tables
        .get(&follower_type_id)
        .cloned()
        .unwrap_or_default();
    let result = create_table_with_capacity(state, entries.len());
    let Val::Table(table_ref) = result else {
        unreachable!("create_table_with_capacity returns a table")
    };
    for (quality, xp) in entries {
        let table = state
            .gc
            .tables
            .get_mut(table_ref)
            .expect("newly created quality table exists");
        table.raw_set(
            Val::Num(f64::from(quality)),
            Val::Num(xp),
            &state.gc.string_arena,
        )?;
    }
    state.push(result);
    Ok(1)
}

fn set_follower_quality_table(state: &mut LuaState) -> LuaResult<u32> {
    let follower_type_id = read_follower_type(stack_val(state, 1), 1)?;
    let entries = parse_follower_quality_table(state, stack_val(state, 2))?;
    borrow_state_mut(state)?
        .garrison_mission_lists
        .follower_quality_tables
        .insert(follower_type_id, entries);
    Ok(0)
}

fn get_missions(state: &mut LuaState, kind: MissionListKind) -> LuaResult<u32> {
    let (output, follower_type_id) = read_list_arguments(state)?;
    let missions = select_missions(state, follower_type_id, kind)?;
    let result = output.unwrap_or_else(|| create_table_with_capacity(state, missions.len()));
    publish_missions_into(state, result, &missions)?;
    state.push(result);
    Ok(1)
}

fn read_list_arguments(state: &LuaState) -> LuaResult<(Option<Val>, u32)> {
    let first = stack_val(state, 1);
    match first {
        Val::Table(_) => Ok((Some(first), read_follower_type(stack_val(state, 2), 2)?)),
        Val::Num(_) => Ok((None, read_follower_type(first, 1)?)),
        Val::Nil => Ok((None, read_follower_type(stack_val(state, 2), 2)?)),
        _ => Err(runtime_error(
            "bad argument #1 (table, number or nil expected)",
        )),
    }
}

fn read_follower_type(value: Val, index: i32) -> LuaResult<u32> {
    read_u32(value).ok_or_else(|| {
        runtime_error(format!(
            "bad argument #{index} (followerTypeID must be a number)"
        ))
    })
}

fn select_missions(
    state: &LuaState,
    follower_type_id: u32,
    kind: MissionListKind,
) -> LuaResult<Vec<GarrisonMission>> {
    let sim = borrow_state(state)?;
    Ok(sim
        .garrison_mission_lists
        .missions
        .iter()
        .filter(|mission| {
            mission.follower_type_id == follower_type_id && matches_kind(mission, kind)
        })
        .cloned()
        .collect())
}

fn matches_kind(mission: &GarrisonMission, kind: MissionListKind) -> bool {
    match kind {
        MissionListKind::Available => mission.is_offered(),
        MissionListKind::InProgress => mission.in_progress,
        MissionListKind::Complete => mission.is_over(server_time_seconds() as i64),
    }
}

fn publish_missions(state: &mut LuaState, missions: &[GarrisonMission]) -> LuaResult<Val> {
    let result = create_table_with_capacity(state, missions.len());
    publish_missions_into(state, result, missions)?;
    Ok(result)
}

fn publish_encounter_icon_info(
    state: &mut LuaState,
    info: &GarrisonMissionEncounterIconInfo,
) -> Val {
    let result = create_table_with_capacity(state, 4);
    table_set_static(
        state,
        result,
        "portraitFileDataID",
        Val::Num(f64::from(info.portrait_file_data_id)),
    );
    table_set_static(
        state,
        result,
        "missionScalar",
        Val::Num(info.mission_scalar),
    );
    table_set_static(state, result, "isElite", Val::Bool(info.is_elite));
    table_set_static(state, result, "isRare", Val::Bool(info.is_rare));
    result
}

fn publish_missions_into(
    state: &mut LuaState,
    result: Val,
    missions: &[GarrisonMission],
) -> LuaResult<()> {
    let Val::Table(table) = result else {
        return Err(runtime_error("expected mission result table"));
    };
    clear_table(state, table)?;
    for (index, mission) in missions.iter().enumerate() {
        let value = publish_mission(state, mission)?;
        set_table_array(state, result, (index + 1) as i64, value);
    }
    Ok(())
}

pub(in crate::c_api) fn publish_mission(
    state: &mut LuaState,
    mission: &GarrisonMission,
) -> LuaResult<Val> {
    let result = create_table_with_capacity(state, 12);
    let name = create_string(state, &mission.name);
    let duration = create_string(state, &mission.duration);
    let time_left = mission.time_left_text(server_time_seconds() as i64);
    let time_left = create_string(state, &time_left);
    table_set_static(
        state,
        result,
        "missionID",
        Val::Num(f64::from(mission.mission_id)),
    );
    table_set_static(state, result, "name", name);
    table_set_static(
        state,
        result,
        "followerTypeID",
        Val::Num(f64::from(mission.follower_type_id)),
    );
    table_set_static(state, result, "level", Val::Num(f64::from(mission.level)));
    table_set_static(
        state,
        result,
        "durationSeconds",
        Val::Num(mission.duration_seconds),
    );
    table_set_static(state, result, "duration", duration);
    table_set_static(state, result, "timeLeft", time_left);
    table_set_static(state, result, "xp", Val::Num(mission.xp));
    table_set_static(
        state,
        result,
        "canBeCompleted",
        Val::Bool(mission.can_be_completed),
    );
    table_set_static(state, result, "inProgress", Val::Bool(mission.in_progress));
    table_set_static(state, result, "completed", Val::Bool(mission.completed));
    let rewards = publish_rewards(state, &mission.rewards)?;
    table_set_static(state, result, "rewards", rewards);
    let has_bonus_effect = threats::has_bonus_effect(state, mission.mission_id)?;
    add_details(state, result, mission, has_bonus_effect)?;
    Ok(result)
}

fn publish_rewards(state: &mut LuaState, rewards: &[GarrisonMissionReward]) -> LuaResult<Val> {
    let result = create_table_with_capacity(state, rewards.len());
    for (index, reward) in rewards.iter().enumerate() {
        let value = publish_reward(state, reward);
        set_table_array(state, result, (index + 1) as i64, value);
    }
    Ok(result)
}

fn publish_reward(state: &mut LuaState, reward: &GarrisonMissionReward) -> Val {
    let result = create_table_with_capacity(state, 4);
    if let Some(title) = reward.title.as_deref() {
        let title = create_string(state, title);
        table_set_static(state, result, "title", title);
    }
    set_optional_number(state, result, "itemID", reward.item_id);
    set_optional_number(state, result, "currencyID", reward.currency_id);
    set_optional_number(state, result, "quantity", reward.quantity);
    result
}

fn set_optional_number(state: &mut LuaState, table: Val, key: &'static str, value: Option<u32>) {
    if let Some(value) = value {
        table_set_static(state, table, key, Val::Num(f64::from(value)));
    }
}

pub(super) fn clear_table(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    let keys = table_keys(state, table_ref)?;
    let tables = &mut state.gc.tables;
    let strings = &state.gc.string_arena;
    if let Some(table) = tables.get_mut(table_ref) {
        for key in keys {
            table.raw_set(key, Val::Nil, strings)?;
        }
    }
    Ok(())
}

fn table_keys(state: &LuaState, table_ref: GcRef<Table>) -> LuaResult<Vec<Val>> {
    let Some(table) = state.gc.tables.get(table_ref) else {
        return Err(runtime_error("result table is unavailable"));
    };
    let mut keys = Vec::new();
    let mut key = Val::Nil;
    while let Some((next_key, _)) = table.next(key, &state.gc.string_arena)? {
        keys.push(next_key);
        key = next_key;
    }
    Ok(keys)
}

fn parse_missions(state: &mut LuaState, value: Val) -> LuaResult<Vec<GarrisonMission>> {
    let Val::Table(array) = value else {
        return Err(runtime_error(INPUT_ERROR));
    };
    let length = state
        .gc
        .tables
        .get(array)
        .ok_or_else(|| runtime_error(INPUT_ERROR))?
        .len(&state.gc.string_arena);
    (1..=length)
        .map(|index| {
            let entry = state
                .gc
                .tables
                .get(array)
                .map(|table| table.get_int(index as i64))
                .unwrap_or(Val::Nil);
            parse_mission(state, entry)
        })
        .collect()
}

fn parse_mission(state: &mut LuaState, value: Val) -> LuaResult<GarrisonMission> {
    let Val::Table(table) = value else {
        return Err(runtime_error(INPUT_ERROR));
    };
    let reward_values = field(state, table, "rewards");
    let rewards = parse_rewards(state, reward_values)?;
    let encounter_icon_info = parse_optional_encounter_icon_info(state, table)?;
    Ok(GarrisonMission {
        mission_id: read_field_u32(state, table, "missionID")?,
        name: read_field_string(state, table, "name")?,
        follower_type_id: read_field_u32(state, table, "followerTypeID")?,
        max_followers: read_optional_u32(state, table, "maxFollowers")?,
        instance_id: read_optional_u32(state, table, "missionDBID")?,
        level: read_field_u32(state, table, "level")?,
        duration_seconds: read_field_number(state, table, "durationSeconds")?,
        duration: read_field_string(state, table, "duration")?,
        time_left: read_field_string(state, table, "timeLeft")?,
        xp: read_field_number(state, table, "xp")?,
        can_be_completed: read_field_bool(state, table, "canBeCompleted")?,
        rewards,
        in_progress: read_field_bool(state, table, "inProgress")?,
        completed: read_field_bool(state, table, "completed")?,
        encounter_icon_info,
        started_at: read_optional_u32(state, table, "startedAt")?.map(i64::from),
        success_chance: read_optional_u32(state, table, "successChance")?,
    })
}

fn parse_optional_encounter_icon_info(
    state: &mut LuaState,
    mission: GcRef<Table>,
) -> LuaResult<Option<GarrisonMissionEncounterIconInfo>> {
    let value = field(state, mission, "encounterIconInfo");
    let Val::Table(info) = value else {
        return if matches!(value, Val::Nil) {
            Ok(None)
        } else {
            Err(invalid_field("encounterIconInfo"))
        };
    };
    Ok(Some(GarrisonMissionEncounterIconInfo {
        portrait_file_data_id: read_field_u32(state, info, "portraitFileDataID")?,
        mission_scalar: read_field_number(state, info, "missionScalar")?,
        is_elite: read_field_bool(state, info, "isElite")?,
        is_rare: read_field_bool(state, info, "isRare")?,
    }))
}

fn parse_follower_quality_table(state: &LuaState, value: Val) -> LuaResult<Vec<(u32, f64)>> {
    let Val::Table(table_ref) = value else {
        return Err(invalid_field("followerQualityTable"));
    };
    let table = state
        .gc
        .tables
        .get(table_ref)
        .ok_or_else(|| invalid_field("followerQualityTable"))?;
    let mut entries = Vec::new();
    let mut key = Val::Nil;
    while let Some((next_key, xp)) = table.next(key, &state.gc.string_arena)? {
        let quality = read_u32(next_key).ok_or_else(|| invalid_field("followerQuality"))?;
        let xp = match xp {
            Val::Num(value) if value.is_finite() && value >= 0.0 => value,
            _ => return Err(invalid_field("followerQualityXP")),
        };
        entries.push((quality, xp));
        key = next_key;
    }
    entries.sort_by_key(|(quality, _)| *quality);
    Ok(entries)
}

fn parse_rewards(state: &mut LuaState, value: Val) -> LuaResult<Vec<GarrisonMissionReward>> {
    let Val::Table(array) = value else {
        return Err(invalid_field("rewards"));
    };
    let length = state
        .gc
        .tables
        .get(array)
        .ok_or_else(|| invalid_field("rewards"))?
        .len(&state.gc.string_arena);
    (1..=length)
        .map(|index| {
            let entry = state
                .gc
                .tables
                .get(array)
                .map(|table| table.get_int(index as i64))
                .unwrap_or(Val::Nil);
            parse_reward(state, entry)
        })
        .collect()
}

fn parse_reward(state: &mut LuaState, value: Val) -> LuaResult<GarrisonMissionReward> {
    let Val::Table(table) = value else {
        return Err(invalid_field("reward"));
    };
    Ok(GarrisonMissionReward {
        item_id: read_optional_u32(state, table, "itemID")?,
        currency_id: read_optional_u32(state, table, "currencyID")?,
        quantity: read_optional_u32(state, table, "quantity")?,
        title: match field(state, table, "title") {
            Val::Nil => None,
            value => Some(val_to_string(state, value).ok_or_else(|| invalid_field("title"))?),
        },
    })
}

fn read_field_u32(state: &mut LuaState, table: GcRef<Table>, key: &'static str) -> LuaResult<u32> {
    read_u32(field(state, table, key)).ok_or_else(|| invalid_field(key))
}

fn read_optional_u32(
    state: &mut LuaState,
    table: GcRef<Table>,
    key: &'static str,
) -> LuaResult<Option<u32>> {
    match field(state, table, key) {
        Val::Nil => Ok(None),
        value => read_u32(value).map(Some).ok_or_else(|| invalid_field(key)),
    }
}

fn read_u32(value: Val) -> Option<u32> {
    match value {
        Val::Num(number)
            if number.is_finite()
                && number.fract() == 0.0
                && (0.0..=f64::from(u32::MAX)).contains(&number) =>
        {
            Some(number as u32)
        }
        _ => None,
    }
}

fn read_field_number(
    state: &mut LuaState,
    table: GcRef<Table>,
    key: &'static str,
) -> LuaResult<f64> {
    match field(state, table, key) {
        Val::Num(number) if number.is_finite() && number >= 0.0 => Ok(number),
        _ => Err(invalid_field(key)),
    }
}

fn read_field_string(
    state: &mut LuaState,
    table: GcRef<Table>,
    key: &'static str,
) -> LuaResult<String> {
    let value = field(state, table, key);
    val_to_string(state, value).ok_or_else(|| invalid_field(key))
}

fn read_field_bool(
    state: &mut LuaState,
    table: GcRef<Table>,
    key: &'static str,
) -> LuaResult<bool> {
    match field(state, table, key) {
        Val::Bool(value) => Ok(value),
        _ => Err(invalid_field(key)),
    }
}

fn field(state: &mut LuaState, table: GcRef<Table>, key: &'static str) -> Val {
    table_get(state, Val::Table(table), key)
}

fn invalid_field(key: &str) -> rilua::LuaError {
    runtime_error(format!("A_Admin.SetGarrisonMissions: invalid {key}"))
}
