pub mod area_poi;
// Supplied brawl model. The pinned Retail/PTR PvpInfoDocumentation.lua declares
// GetActiveBrawlInfo (:109), GetAvailableBrawlInfo (:255),
// GetSpecialEventBrawlInfo (:775) and the PvpBrawlInfo structure; the pinned
// WowForever documentation declares the same names at the same lines.
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub mod available_brawl;
pub mod battlefield_vehicles;
mod battleground_enlistment;
pub mod match_observations;
mod outdoor_wait_state;
mod rated_rewards;
mod rated_season;
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
pub(crate) mod rating_observations;
pub mod reward_cache;
pub(crate) mod skirmish;
pub mod war_mode;
pub use outdoor_wait_state::OutdoorPvpWorldState;

/// Simulator-observable transport submissions, not server acceptance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PvpRequest {
    Set(bool),
    Toggle,
}

#[derive(Debug, Default)]
pub struct PvpRequestTransport {
    pub state: Option<i32>,
    pub submitted: Vec<PvpRequest>,
}

/// Supplied inputs for the battleground enlistment query.
#[derive(Debug, Default)]
pub struct BattlegroundEnlistmentInputs {
    pub player_level: Option<u32>,
    pub prerequisites_present: bool,
    pub flags_allow: bool,
    pub configuration_key: Option<u8>,
    pub cache_enabled: bool,
    pub cached_values: std::collections::HashMap<i32, i64>,
}

#[cfg(any(
    all(
        feature = "retail-12-0-5",
        any(feature = "profile-retail", feature = "client-ptr")
    ),
    feature = "client-wowforever"
))]
mod active_brawl;
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
mod brawl_info;
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub use brawl_info::{PvpBrawlInfo, SpecialEventBrawlInfo};

pub mod catalog;
use crate::c_api::ensure_namespace;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;

/// Catalog classification, independent of queue membership or active match state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrainingGroundKind {
    Arena,
    Battleground,
}

pub(crate) fn register_c_pvp_surface(state: &mut LuaState) -> LuaResult<()> {
    let ns = ensure_namespace(state, "C_PvP")?;
    register_supplied_pvp_inputs(state, ns)?;
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Mists {
        battlefield_vehicles::register(state, ns)?;
    }
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        crate::lua_bridge::table_set_rust_fn_static(state, ns, "IsMatchActive", is_match_active)?;
    }
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
            | crate::client_profile::ClientProfile::Mists
    ) {
        outdoor_wait_state::register(state, ns)?;
    }
    #[cfg(feature = "retail-12-0-0")]
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail | crate::client_profile::ClientProfile::Ptr
    ) {
        crate::lua_bridge::table_set_rust_fn_static(
            state,
            ns,
            "IsMatchComplete",
            is_match_complete,
        )?;
    }
    if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
        war_mode::register(state, ns)?;
    }
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
        crate::lua_bridge::table_set_rust_fn_static(
            state,
            ns,
            "IsWarModeDesired",
            war_mode::is_war_mode_desired,
        )?;
    }
    catalog::register(state, ns)?;
    #[cfg(any(
        all(
            feature = "retail-12-0-5",
            any(feature = "profile-retail", feature = "client-ptr")
        ),
        feature = "client-wowforever"
    ))]
    active_brawl::register(state, ns)?;
    register_patch_12_1_c_pvp_surface(state, ns)?;
    register_training_grounds(state, ns)
}

/// Retail PvpInfoDocumentation.lua:1205-1214,1260-1264 and the enlistment and
/// reward-cache blocks; Forever declares byte-identical blocks. Every query
/// reads supplied SimState inputs, so both profiles share the model.
fn register_supplied_pvp_inputs(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    register_match_observations(state, ns)?;
    if !matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
        return Ok(());
    }
    crate::lua_bridge::table_set_rust_fn_static(state, ns, "SetPVP", set_pvp)?;
    crate::lua_bridge::table_set_rust_fn_static(state, ns, "TogglePVP", toggle_pvp)?;
    if ACTIVE == ClientProfile::WowForever {
        // Forever PvpInfoDocumentation.lua:1125–1131.
        crate::lua_bridge::table_set_rust_fn_static(
            state,
            ns,
            "IsWarModeActive",
            war_mode::active,
        )?;
    }
    let poi = area_poi::is_subzone_pvp_poi;
    crate::lua_bridge::table_set_rust_fn_static(state, ns, "IsSubZonePVPPOI", poi)?;
    battleground_enlistment::register(state, ns)?;
    rated_rewards::register(state, ns)?;
    rated_season::register(state, ns)?;
    reward_cache::register_random_bg(state, ns)?;
    reward_cache::register_arena(state, ns)?;
    reward_cache::register_epic_bg(state, ns)
}

fn register_match_observations(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    if !matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::WowForever | ClientProfile::Ptr
    ) {
        return Ok(());
    }
    battlefield_vehicles::register(state, ns)?;
    match_observations::register(state, ns)?;
    rated_rewards::register_additional(state, ns)
}

fn set_pvp(state: &mut LuaState) -> LuaResult<u32> {
    if crate::lua_api::globals::real::protected_globals::refuse_tainted_caller(state)? {
        return Ok(0);
    }
    let enabled = !matches!(
        crate::lua_bridge::stack_val(state, 1),
        rilua::Val::Nil | rilua::Val::Bool(false)
    );
    submit_pvp_request(state, PvpRequest::Set(enabled))
}

fn toggle_pvp(state: &mut LuaState) -> LuaResult<u32> {
    if crate::lua_api::globals::real::protected_globals::refuse_tainted_caller(state)? {
        return Ok(0);
    }
    submit_pvp_request(state, PvpRequest::Toggle)
}

fn submit_pvp_request(state: &mut LuaState, request: PvpRequest) -> LuaResult<u32> {
    let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
    if sim.pvp_request_transport.state == Some(5) {
        sim.pvp_request_transport.submitted.push(request);
    }
    Ok(0)
}

fn is_match_active(state: &mut LuaState) -> LuaResult<u32> {
    let active = crate::lua_api::methods::borrow_state(state)?.pvp_match_active;
    state.push(rilua::Val::Bool(active));
    Ok(1)
}

#[cfg(feature = "retail-12-0-0")]
fn is_match_complete(state: &mut LuaState) -> LuaResult<u32> {
    let completed = crate::lua_api::methods::borrow_state(state)?
        .pvp_catalog
        .match_completed;
    state.push(rilua::Val::Bool(completed));
    Ok(1)
}

fn register_training_grounds(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    if !crate::client_profile::ACTIVE.shares_retail_12_api() {
        // Prevent the namespace fallback from fabricating Retail-only queries.
        let removed = &["IsTrainingGroundsArena", "IsTrainingGroundsBG"];
        crate::c_api::mark_namespace_keys_removed(state, ns, removed);
        return Ok(());
    }
    table_set_rust_fn_static(state, ns, "IsTrainingGroundsArena", |state| {
        query_training_ground(state, TrainingGroundKind::Arena)
    })?;
    table_set_rust_fn_static(state, ns, "IsTrainingGroundsBG", |state| {
        query_training_ground(state, TrainingGroundKind::Battleground)
    })
}

fn read_training_dungeon_id(state: &LuaState) -> LuaResult<i32> {
    let Val::Num(id) = crate::lua_bridge::stack_val(state, 1) else {
        return Err(rilua::runtime_error("LFG dungeon ID must be a number"));
    };
    let integral = id.is_finite() && id.fract() == 0.0;
    let representable = id >= i32::MIN as f64 && id <= i32::MAX as f64;
    if !integral || !representable {
        return Err(rilua::runtime_error(
            "LFG dungeon ID must be a finite integer representable as i32",
        ));
    }
    Ok(id as i32)
}

fn query_training_ground(state: &mut LuaState, kind: TrainingGroundKind) -> LuaResult<u32> {
    let id = read_training_dungeon_id(state)?;
    let matches = {
        let sim = crate::lua_api::methods::borrow_state(state)?;
        sim.lfd_dungeons
            .iter()
            .find(|entry| entry.dungeon_id == id)
            .is_some_and(|entry| entry.training_ground_kind == Some(kind))
    };
    state.push(Val::Bool(matches));
    Ok(1)
}

fn register_patch_12_1_c_pvp_surface(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    if !crate::client_profile::ACTIVE.shares_retail_12_api() {
        return Ok(());
    }
    // 12.1.0 split the random Training Grounds join into arena/battleground calls.
    crate::c_api::mark_namespace_keys_removed(state, ns, &["JoinRandomTrainingGround"]);
    table_set_rust_fn_static(
        state,
        ns,
        "JoinRandomTrainingGroundArena",
        join_random_training_ground_arena,
    )?;
    table_set_rust_fn_static(
        state,
        ns,
        "JoinRandomTrainingGroundBattleground",
        join_random_training_ground_battleground,
    )?;
    table_set_rust_fn_static(state, ns, "CanSurrenderArena", can_surrender_arena)
}

/// Random training-ground queues occupy the single modeled battlefield slot,
/// named after the PVPUI queue option that issues them.
fn join_random_training_ground_arena(state: &mut LuaState) -> LuaResult<u32> {
    let name = "Random Training Ground Arena".to_string();
    crate::lua_api::globals::battlefield_verbs::queue_battlefield(state, 1, name)?;
    Ok(0)
}

fn join_random_training_ground_battleground(state: &mut LuaState) -> LuaResult<u32> {
    let name = "Random Training Ground".to_string();
    crate::lua_api::globals::battlefield_verbs::queue_battlefield(state, 1, name)?;
    Ok(0)
}

/// INFERRED request submission; the server outcome remains host-supplied.
#[cfg(feature = "client-retail")]
pub(crate) fn surrender_arena(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::methods::borrow_state_mut;
    use crate::lua_api::state::BattlefieldStatus;
    let mut sim = borrow_state_mut(state)?;
    if sim.world.battlefield_arena
        && sim.world.arena_surrender_allowed
        && sim.battlefield_queue.status == BattlefieldStatus::Active
    {
        sim.world.arena_surrender_requested = true;
    }
    Ok(0)
}

fn can_surrender_arena(state: &mut LuaState) -> LuaResult<u32> {
    // R88h164: the native wrapper publishes the current decision independently.
    let allowed = crate::lua_api::methods::borrow_state(state)?
        .world
        .arena_surrender_allowed;
    state.push(Val::Bool(allowed));
    Ok(1)
}

pub(crate) fn register_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    if !crate::client_profile::ACTIVE.shares_retail_12_api() {
        return Ok(builder);
    }
    builder
        .set_function("SetArenaSurrenderAllowed", supply_arena_surrender_allowed)?
        .set_function("SetBattlefieldActiveQueue", supply_active_battlefield_queue)
}

fn supply_arena_surrender_allowed(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let allowed = bool::from_stack(state, 1)?;
    crate::lua_api::methods::borrow_state_mut(state)?
        .world
        .arena_surrender_allowed = allowed;
    Ok(0)
}

// Supply the existing queue record independently of accepting a battlefield port.
fn supply_active_battlefield_queue(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::state::{BattlefieldQueue, BattlefieldStatus};
    use crate::lua_bridge::FromStack;
    let index = i32::from_stack(state, 1)?;
    let name = String::from_stack(state, 2)?;
    let remaining_ms = u32::from_stack(state, 3)?;
    let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
    let duration = std::time::Duration::from_millis(u64::from(remaining_ms));
    let expiration_deadline = sim
        .clock_elapsed()
        .checked_add(duration)
        .ok_or_else(|| rilua::runtime_error("battlefield expiration deadline overflow"))?;
    sim.world.arena_surrender_requested = false;
    sim.battlefield_queue = BattlefieldQueue {
        index,
        name,
        status: BattlefieldStatus::Active,
        expiration_deadline: Some(expiration_deadline),
        ..Default::default()
    };
    Ok(0)
}
