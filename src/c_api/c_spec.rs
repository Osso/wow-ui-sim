//! C_SpecializationInfo implementation.

use crate::client_profile::ClientProfile;
use crate::lua_api::game_data::CastingState;
#[cfg(feature = "client-mists")]
use crate::lua_api::globals::real::mists_pet_specialization;
use crate::lua_api::globals::real::specialization_helpers::push_specialization_identity;
#[cfg(feature = "retail-12-1-5")]
use crate::lua_api::globals::spellbook_data;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_api::methods::table_set;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_table};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use crate::specializations;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

use super::helpers::ensure_namespace;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use super::helpers::{read_untainted_signed32_argument, read_untainted_truthy_argument};

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[derive(Debug, Clone, Default)]
pub struct PvpTalentInfoRecord {
    pub talent_id: i32,
    pub name: String,
    /// VERIFIED (R88eu): the legacy global returns an icon value or nil.
    pub icon: Option<u32>,
    pub selected: bool,
    pub available: bool,
    pub spell_id: u32,
    /// VERIFIED (R88eu): the legacy global returns an unlocked flag or nil.
    pub unlocked: Option<bool>,
    /// INFERRED R88eu: the legacy global returns tier; absent host input defaults to zero.
    pub tier: i32,
    /// INFERRED R88eu: the legacy global returns column; absent host input defaults to zero.
    pub column: i32,
    pub known: bool,
    pub granted_by_aura: bool,
    pub dependencies_unmet: bool,
    pub dependencies_unmet_reason: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct PvpTalentState {
    pub can_use: bool,
    pub failure_reason: String,
    pub has_unspent_slot: bool,
    pub has_new_talent: bool,
    /// Simulator-session lock set; native lifetime and persistence are unknown.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub locked_talent_ids: std::collections::HashSet<i32>,
    /// Selected talent of each slot, in slot order.
    #[cfg(modern_retail_api)]
    pub selected_talent_ids: Vec<Option<i32>>,
    /// Host-supplied slot unlock levels, keyed by talent slot.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub slot_unlock_levels: std::collections::HashMap<i32, i32>,
    /// Forever host-supplied PvP talent unlock levels, keyed by talent ID.
    #[cfg(feature = "client-wowforever")]
    pub talent_unlock_levels: std::collections::HashMap<i32, i32>,
    /// Forever host-supplied slot records, keyed by slot index.
    #[cfg(feature = "client-wowforever")]
    pub slot_infos:
        std::collections::HashMap<i32, super::c_tooltip_info_pvp_talent::PvpTalentSlotInput>,
    /// Host-supplied inspected talent IDs, keyed by unit token and slot.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub inspect_selected_talent_ids: std::collections::HashMap<(String, i32), i32>,
    /// Host-supplied `GetPvpTalentInfo` records; no records are seeded.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub info_by_id: std::collections::HashMap<i32, PvpTalentInfoRecord>,
}

type LuaTableRef = GcRef<Table>;
type RustLuaFn = rilua::vm::closure::RustFn;

const C_SPECIALIZATION_INFO_METHODS: &[(&str, RustLuaFn)] = &[
    ("GetSpecialization", c_spec_get_specialization),
    ("GetSpecializationInfo", c_spec_get_specialization_info),
    ("GetClassIDFromSpecID", c_spec_get_class_id_from_spec_id),
    (
        "GetNumSpecializationsForClassID",
        c_spec_get_num_specializations_for_class_id,
    ),
    ("IsInitialized", c_spec_is_initialized),
    (
        "CanPlayerUseTalentSpecUI",
        c_spec_can_player_use_talent_spec_ui,
    ),
    ("CanPlayerUseTalentUI", c_spec_can_player_use_talent_ui),
    ("GetActiveSpecGroup", c_spec_get_active_spec_group),
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    ("MatchesCurrentSpecSet", matches_current_spec_set),
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    ("GetPvpTalentInfo", get_pvp_talent_info),
    #[cfg(feature = "client-mists")]
    ("GetTalentInfo", c_spec_get_talent_info),
    ("GetSpellsDisplay", c_spec_get_spells_display),
    (
        "GetSpecializationMasterySpells",
        c_spec_get_specialization_mastery_spells,
    ),
    ("GetSpecIDs", c_spec_get_spec_ids),
    ("SetSpecialization", c_spec_set_specialization),
];

// INFERRED: preserve the existing scenario seed, not a universal native ID.
pub(crate) const DEFAULT_SPEC_ACTIVATION_SPELL_ID: u32 = 200749;
const SPEC_ACTIVATION_CAST_SECONDS: f64 = 1.5;

pub fn register_c_specialization_info(state: &mut LuaState) -> LuaResult<()> {
    // Reuse the existing global table if a workaround bootstrap already created
    // it, so its gap-filler shims (pvp talents) are not clobbered by replacing
    // the table with a fresh one.
    let t_ref = ensure_namespace(state, "C_SpecializationInfo")?;
    register_c_specialization_info_methods(state, t_ref)?;
    register_c_specialization_info_profile_methods(state, t_ref)?;
    Ok(())
}

fn register_c_specialization_info_profile_methods(
    state: &mut LuaState,
    t_ref: GcRef<Table>,
) -> LuaResult<()> {
    #[cfg(modern_retail_api)]
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        register_c_specialization_info_forever_methods(state, t_ref)?;
    }
    #[cfg(any(modern_retail_api, vanilla_client_api))]
    register_c_specialization_info_talent_info(state, t_ref)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    register_c_specialization_info_pvp_selection_methods(state, t_ref)?;
    #[cfg(modern_retail_api)]
    table_set_rust_fn_static(state, state.global, "LearnPvpTalent", learn_pvp_talent)?;
    #[cfg(feature = "retail-12-1-5")]
    register_c_specialization_info_retail_pvp_methods(state, t_ref)?;
    register_c_specialization_info_inspect_method(state, t_ref)?;
    #[cfg(modern_retail_api)]
    register_c_specialization_info_class_ids(state, t_ref)?;
    register_c_specialization_info_pvp_availability_methods(state, t_ref)?;
    #[cfg(modern_retail_api)]
    register_c_specialization_info_selection_methods(state, t_ref)?;
    #[cfg(modern_retail_api)]
    register_c_specialization_info_ptr_talent_point(state, t_ref)?;
    Ok(())
}

#[cfg(modern_retail_api)]
pub(crate) mod forever_groups;

#[cfg(modern_retail_api)]
fn register_c_specialization_info_forever_methods(
    state: &mut LuaState,
    t_ref: GcRef<Table>,
) -> LuaResult<()> {
    // Forever SpecializationInfoDocumentation.lua:90–103,394–404.
    table_set_rust_fn_static(
        state,
        t_ref,
        "GetCombatConfigIDForSpecGroup",
        combat_config_for_spec_group,
    )?;
    forever_groups::register(state, t_ref)
}

#[cfg(any(modern_retail_api, vanilla_client_api))]
fn register_c_specialization_info_talent_info(
    state: &mut LuaState,
    t_ref: GcRef<Table>,
) -> LuaResult<()> {
    #[cfg(modern_retail_api)]
    {
        #[cfg(feature = "client-wowforever")]
        let talent_info = super::forever_talents::get_talent_info;
        #[cfg(not(feature = "client-wowforever"))]
        let talent_info = super::legacy_talent_tiers::get_talent_info;
        table_set_rust_fn_static(state, t_ref, "GetTalentInfo", talent_info)?;
    }
    #[cfg(vanilla_client_api)]
    table_set_rust_fn_static(
        state,
        t_ref,
        "GetTalentInfo",
        super::classic_talents::spec_info::get_talent_info,
    )?;
    Ok(())
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn register_c_specialization_info_pvp_selection_methods(
    state: &mut LuaState,
    t_ref: GcRef<Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        t_ref,
        "GetAllSelectedPvpTalentIDs",
        get_all_selected_pvp_talent_ids,
    )?;
    table_set_rust_fn_static(
        state,
        t_ref,
        "GetInspectSelectedPvpTalent",
        get_inspect_selected_pvp_talent,
    )?;
    #[cfg(feature = "client-wowforever")]
    register_forever_pvp_methods(state, t_ref)?;
    Ok(())
}

#[cfg(feature = "client-wowforever")]
fn register_forever_pvp_methods(state: &mut LuaState, t_ref: GcRef<Table>) -> LuaResult<()> {
    super::c_tooltip_info_pvp_talent::register_slot_info(state, t_ref)?;
    table_set_rust_fn_static(
        state,
        t_ref,
        "GetPvpTalentSlotUnlockLevel",
        get_pvp_talent_slot_unlock_level,
    )?;
    table_set_rust_fn_static(
        state,
        t_ref,
        "GetPvpTalentUnlockLevel",
        get_forever_pvp_talent_unlock_level,
    )?;
    table_set_rust_fn_static(state, t_ref, "IsPvpTalentLocked", is_pvp_talent_locked)?;
    table_set_rust_fn_static(state, t_ref, "SetPvpTalentLocked", set_pvp_talent_locked)
}

#[cfg(feature = "retail-12-1-5")]
fn register_c_specialization_info_retail_pvp_methods(
    state: &mut LuaState,
    t_ref: GcRef<Table>,
) -> LuaResult<()> {
    super::c_tooltip_info_pvp_talent::register_slot_info(state, t_ref)?;
    table_set_rust_fn_static(
        state,
        t_ref,
        "GetPvpTalentSlotUnlockLevel",
        get_pvp_talent_slot_unlock_level,
    )?;
    table_set_rust_fn_static(
        state,
        t_ref,
        "GetPvpTalentAlertStatus",
        pvp_talent_alert_status,
    )?;
    table_set_rust_fn_static(
        state,
        t_ref,
        "GetPvpTalentUnlockLevel",
        get_pvp_talent_unlock_level,
    )?;
    table_set_rust_fn_static(state, t_ref, "IsPvpTalentLocked", is_pvp_talent_locked)?;
    table_set_rust_fn_static(state, t_ref, "SetPvpTalentLocked", set_pvp_talent_locked)?;
    Ok(())
}

/// `LearnPvpTalent(talentID, slotIndex)`: whether the slot has the talent now.
#[cfg(modern_retail_api)]
fn learn_pvp_talent(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let id = i32::from_stack(state, 1)?;
    let slot = u32::from_stack(state, 2)? as usize;
    let accepted = {
        let mut sim = borrow_state_mut(state)?;
        select_pvp_talent(&mut sim, id, slot)
    };
    if accepted {
        dispatch_pvp_talent_update(state)?;
    }
    state.push(Val::Bool(accepted));
    Ok(1)
}

#[cfg(modern_retail_api)]
pub(super) fn select_pvp_talent(sim: &mut crate::lua_api::SimState, id: i32, slot: usize) -> bool {
    let pvp = &sim.pvp_talents;
    let eligible = pvp.can_use && pvp.info_by_id.get(&id).is_some_and(pvp_talent_eligible);
    let Some(index) = slot.checked_sub(1) else {
        return false;
    };
    if !eligible || !slot_accepts_pvp_talent(sim, slot, id) {
        return false;
    }
    let mut selection = selected_pvp_talents(sim);
    if index >= selection.len() {
        return false;
    }
    for selected in &mut selection {
        if *selected == Some(id) {
            *selected = None;
        }
    }
    selection[index] = Some(id);
    store_selected_pvp_talents(sim, selection);
    true
}

#[cfg(feature = "retail-12-1-5")]
fn slot_accepts_pvp_talent(sim: &crate::lua_api::SimState, slot: usize, id: i32) -> bool {
    let row = sim.pvp_talent_tooltip.slots.get(&slot);
    row.is_some_and(|row| row.enabled && row.available_talent_ids.contains(&id))
}

#[cfg(feature = "client-wowforever")]
fn slot_accepts_pvp_talent(sim: &crate::lua_api::SimState, slot: usize, id: i32) -> bool {
    let slot = i32::try_from(slot).ok();
    let row = slot.and_then(|slot| sim.pvp_talents.slot_infos.get(&slot));
    row.is_some_and(|row| row.enabled && row.available_talent_ids.contains(&id))
}

/// The selection of the active group.
#[cfg(feature = "retail-12-1-5")]
pub(super) fn selected_pvp_talents(sim: &crate::lua_api::SimState) -> Vec<Option<i32>> {
    let inputs = &sim.pvp_talent_tooltip;
    let group = inputs.groups.get(&inputs.active_group_index);
    group.copied().unwrap_or_default().to_vec()
}

/// One entry for each slot up to the last supplied one.
#[cfg(feature = "client-wowforever")]
pub(super) fn selected_pvp_talents(sim: &crate::lua_api::SimState) -> Vec<Option<i32>> {
    let pvp = &sim.pvp_talents;
    let slots = pvp.slot_infos.keys().copied().max().unwrap_or(0);
    let mut selection = pvp.selected_talent_ids.clone();
    selection.resize(selection.len().max(slots.max(0) as usize), None);
    selection
}

#[cfg(modern_retail_api)]
fn store_selected_pvp_talents(sim: &mut crate::lua_api::SimState, selection: Vec<Option<i32>>) {
    #[cfg(feature = "retail-12-1-5")]
    {
        let inputs = &mut sim.pvp_talent_tooltip;
        let group = std::array::from_fn(|index| selection[index]);
        inputs.groups.insert(inputs.active_group_index, group);
    }
    for row in sim.pvp_talents.info_by_id.values_mut() {
        row.selected = selection.contains(&Some(row.talent_id));
    }
    sim.pvp_talents.selected_talent_ids = selection;
}

#[cfg(modern_retail_api)]
fn pvp_talent_eligible(row: &PvpTalentInfoRecord) -> bool {
    row.available && row.unlocked == Some(true) && !row.dependencies_unmet
}

fn register_c_specialization_info_inspect_method(
    state: &mut LuaState,
    t_ref: GcRef<Table>,
) -> LuaResult<()> {
    // Forever 70707 SpecializationInfoDocumentation.lua:121–135 (R88h132).
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        table_set_rust_fn_static(
            state,
            t_ref,
            "GetInspectSpecialization",
            get_inspect_specialization,
        )?;
    }
    Ok(())
}

#[cfg(modern_retail_api)]
fn register_c_specialization_info_class_ids(
    state: &mut LuaState,
    t_ref: GcRef<Table>,
) -> LuaResult<()> {
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        table_set_rust_fn_static(state, t_ref, "GetAllClassIDs", c_spec_get_all_class_ids)?;
    }
    Ok(())
}

fn register_c_specialization_info_pvp_availability_methods(
    state: &mut LuaState,
    t_ref: GcRef<Table>,
) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    // INFERRED shared model; SpecializationInfoDocumentation.lua:11 (Retail), :21 (Forever).
    if ACTIVE.shares_retail_12_api() {
        table_set_rust_fn_static(
            state,
            t_ref,
            "CanPlayerUsePVPTalentUI",
            can_use_pvp_talent_ui,
        )?;
    }
    if ACTIVE == ClientProfile::WowForever {
        table_set_rust_fn_static(
            state,
            t_ref,
            "GetPvpTalentAlertStatus",
            pvp_talent_alert_status,
        )?;
    }
    Ok(())
}

#[cfg(modern_retail_api)]
fn register_c_specialization_info_selection_methods(
    state: &mut LuaState,
    t_ref: GcRef<Table>,
) -> LuaResult<()> {
    #[cfg(modern_retail_api)]
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        table_set_rust_fn_static(
            state,
            t_ref,
            "IsSpecSelectionEnabled",
            c_spec_is_spec_selection_enabled,
        )?;
    }
    Ok(())
}

#[cfg(modern_retail_api)]
fn register_c_specialization_info_ptr_talent_point(
    state: &mut LuaState,
    t_ref: GcRef<Table>,
) -> LuaResult<()> {
    // Forever 70707 SpecializationInfoDocumentation.lua:330.
    #[cfg(modern_retail_api)]
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        table_set_rust_fn_static(
            state,
            t_ref,
            "HasPlayerEarnedATalentPoint",
            c_spec_has_player_earned_a_talent_point,
        )?;
    }
    Ok(())
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
const GET_PVP_TALENT_INFO_USAGE: &str =
    "Usage: local talentInfo = C_SpecializationInfo.GetPvpTalentInfo(talentID)";
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
const GET_PVP_TALENT_SLOT_UNLOCK_LEVEL_USAGE: &str =
    "Usage: local requiredLevel = C_SpecializationInfo.GetPvpTalentSlotUnlockLevel(talentIndex)";
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
const GET_PVP_TALENT_UNLOCK_LEVEL_USAGE: &str =
    "Usage: local requiredLevel = C_SpecializationInfo.GetPvpTalentUnlockLevel(talentID)";
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
const IS_PVP_TALENT_LOCKED_USAGE: &str =
    "Usage: local locked = C_SpecializationInfo.IsPvpTalentLocked(talentID)";
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
const SET_PVP_TALENT_LOCKED_USAGE: &str =
    "Usage: C_SpecializationInfo.SetPvpTalentLocked(talentID, locked)";

// VERIFIED populated-row fields; UNKNOWN missing-row public arity. R88eq eq1.
// INFERRED: Forever mirrors the Retail supplied-record path. R88eq eq1.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn get_pvp_talent_info(state: &mut LuaState) -> LuaResult<u32> {
    let talent_id =
        read_untainted_signed32_argument(state, 1, "GetPvpTalentInfo", GET_PVP_TALENT_INFO_USAGE)?;
    let record = borrow_state(state)?
        .pvp_talents
        .info_by_id
        .get(&talent_id)
        .cloned();
    let Some(record) = record else {
        return Ok(0);
    };
    push_pvp_talent_info(state, &record);
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn push_pvp_talent_info(state: &mut LuaState, record: &PvpTalentInfoRecord) {
    let result = create_table(state);
    state.push(result);
    for (key, value) in pvp_talent_info_fields(state, record) {
        table_set(state, result, key, value);
    }
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn pvp_talent_info_fields(
    state: &mut LuaState,
    record: &PvpTalentInfoRecord,
) -> [(&'static str, Val); 11] {
    let name = Val::Str(state.gc.intern_string(record.name.as_bytes()));
    let reason = record
        .dependencies_unmet_reason
        .as_ref()
        .map_or(Val::Nil, |text| {
            Val::Str(state.gc.intern_string(text.as_bytes()))
        });
    let icon = record
        .icon
        .map_or(Val::Nil, |icon| Val::Num(f64::from(icon)));
    [
        ("talentID", Val::Num(f64::from(record.talent_id))),
        ("name", name),
        ("icon", icon),
        ("selected", Val::Bool(record.selected)),
        ("available", Val::Bool(record.available)),
        ("spellID", Val::Num(f64::from(record.spell_id))),
        ("unlocked", record.unlocked.map_or(Val::Nil, Val::Bool)),
        ("known", Val::Bool(record.known)),
        ("grantedByAura", Val::Bool(record.granted_by_aura)),
        ("dependenciesUnmet", Val::Bool(record.dependencies_unmet)),
        ("dependenciesUnmetReason", reason),
    ]
}

// VERIFIED: a matching row returns its integer; a miss returns nil. R88eq eq1.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn get_pvp_talent_slot_unlock_level(state: &mut LuaState) -> LuaResult<u32> {
    let talent_index = read_untainted_signed32_argument(
        state,
        1,
        "GetPvpTalentSlotUnlockLevel",
        GET_PVP_TALENT_SLOT_UNLOCK_LEVEL_USAGE,
    )?;
    let level =
        super::c_tooltip_info_pvp_talent::slot_unlock_level(&*borrow_state(state)?, talent_index);
    state.push(level.map_or(Val::Nil, |level| Val::Num(f64::from(level))));
    Ok(1)
}

// VERIFIED row/miss results; INFERRED: catalog rows supply Retail levels. R88eq eq1.
#[cfg(feature = "retail-12-1-5")]
fn get_pvp_talent_unlock_level(state: &mut LuaState) -> LuaResult<u32> {
    let talent_id = read_untainted_signed32_argument(
        state,
        1,
        "GetPvpTalentUnlockLevel",
        GET_PVP_TALENT_UNLOCK_LEVEL_USAGE,
    )?;
    let required_level = borrow_state(state)?
        .pvp_talent_tooltip
        .catalog
        .get(&talent_id)
        .map(|record| record.level_required);
    let result = required_level.map_or(Val::Nil, |level| Val::Num(f64::from(level)));
    state.push(result);
    Ok(1)
}

// INFERRED: Forever mirrors Retail row/miss results. R88eq eq1.
#[cfg(feature = "client-wowforever")]
fn get_forever_pvp_talent_unlock_level(state: &mut LuaState) -> LuaResult<u32> {
    let talent_id = read_untainted_signed32_argument(
        state,
        1,
        "GetPvpTalentUnlockLevel",
        GET_PVP_TALENT_UNLOCK_LEVEL_USAGE,
    )?;
    let level = borrow_state(state)?
        .pvp_talents
        .talent_unlock_levels
        .get(&talent_id)
        .copied();
    state.push(level.map_or(Val::Nil, |level| Val::Num(f64::from(level))));
    Ok(1)
}

// VERIFIED: this getter publishes a Boolean. R88eq eq1.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn is_pvp_talent_locked(state: &mut LuaState) -> LuaResult<u32> {
    let talent_id = read_untainted_signed32_argument(
        state,
        1,
        "IsPvpTalentLocked",
        IS_PVP_TALENT_LOCKED_USAGE,
    )?;
    let locked = borrow_state(state)?
        .pvp_talents
        .locked_talent_ids
        .contains(&talent_id);
    state.push(Val::Bool(locked));
    Ok(1)
}

// VERIFIED: the setter normally returns no values. R88eq eq1.
// INFERRED: truthy inserts the ID; false erases it. R88eq eq1.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_pvp_talent_locked(state: &mut LuaState) -> LuaResult<u32> {
    let talent_id = read_untainted_signed32_argument(
        state,
        1,
        "SetPvpTalentLocked",
        SET_PVP_TALENT_LOCKED_USAGE,
    )?;
    let locked = read_untainted_truthy_argument(
        state,
        2,
        "C_SpecializationInfo.SetPvpTalentLocked",
        SET_PVP_TALENT_LOCKED_USAGE,
    )?;
    {
        let mut sim = borrow_state_mut(state)?;
        if locked {
            sim.pvp_talents.locked_talent_ids.insert(talent_id);
        } else {
            sim.pvp_talents.locked_talent_ids.remove(&talent_id);
        }
    }
    // INFERRED event; R88eq eq2 leaves event semantics UNKNOWN.
    dispatch_pvp_talent_update(state)
}

// VERIFIED list result; Forever uses the same host-supplied list as INFERRED. R88eq eq1.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn get_all_selected_pvp_talent_ids(state: &mut LuaState) -> LuaResult<u32> {
    let selected = borrow_state(state)?.pvp_talents.selected_talent_ids.clone();
    let result = create_table(state);
    for (index, talent_id) in selected.iter().flatten().enumerate() {
        super::helpers::set_table_array(
            state,
            result,
            index as i64 + 1,
            Val::Num(f64::from(*talent_id)),
        );
    }
    state.push(result);
    Ok(1)
}

// VERIFIED nil-or-cached-ID result; Forever mirrors the supplied cache as INFERRED. R88eq eq1.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn get_inspect_selected_pvp_talent(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let unit = String::from_stack(state, 1)?;
    let slot = i32::from_stack(state, 2)?;
    let selected = borrow_state(state)?
        .pvp_talents
        .inspect_selected_talent_ids
        .get(&(unit, slot))
        .copied();
    state.push(selected.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn register_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    let builder = builder
        .set_function("SetPvpTalentInfo", admin_set_pvp_talent_info)?
        .set_function("SetPvpTalentAlertStatus", admin_set_pvp_talent_alert_status)?
        .set_function(
            "SetPvpTalentUiAvailability",
            admin_set_pvp_talent_ui_availability,
        )?
        .set_function("SetSelectedPvpTalentIDs", admin_set_selected_pvp_talent_ids)?
        .set_function(
            "SetInspectSelectedPvpTalent",
            admin_set_inspect_selected_pvp_talent,
        )?
        .set_function("SetPvpTalentSlotInfo", admin_set_pvp_talent_slot_info)?
        .set_function(
            "SetPvpTalentSlotUnlockLevel",
            admin_set_pvp_talent_slot_unlock_level,
        )?;
    register_forever_pvp_admin(builder)
}

#[cfg(feature = "client-wowforever")]
fn register_forever_pvp_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    Ok(builder.set_function(
        "SetPvpTalentUnlockLevel",
        admin_set_forever_pvp_talent_unlock_level,
    )?)
}

#[cfg(feature = "retail-12-1-5")]
fn register_forever_pvp_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    Ok(builder)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn admin_set_pvp_talent_ui_availability(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let can_use = bool::from_stack(state, 1)?;
    let failure_reason = String::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    sim.pvp_talents.can_use = can_use;
    sim.pvp_talents.failure_reason = failure_reason;
    Ok(0)
}

// VERIFIED fields; row inputs are simulator host data. R88eq eq1.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn admin_set_pvp_talent_alert_status(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let has_unspent_slot = bool::from_stack(state, 1)?;
    let has_new_talent = bool::from_stack(state, 2)?;
    {
        let mut sim = borrow_state_mut(state)?;
        sim.pvp_talents.has_unspent_slot = has_unspent_slot;
        sim.pvp_talents.has_new_talent = has_new_talent;
    }
    // INFERRED event; R88eq eq2 leaves event semantics UNKNOWN.
    dispatch_pvp_talent_update(state)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn admin_set_pvp_talent_info(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let record = PvpTalentInfoRecord {
        talent_id: i32::from_stack(state, 1)?,
        name: String::from_stack(state, 2)?,
        icon: Option::<u32>::from_stack(state, 3)?,
        selected: bool::from_stack(state, 4)?,
        available: bool::from_stack(state, 5)?,
        spell_id: u32::from_stack(state, 6)?,
        unlocked: Option::<bool>::from_stack(state, 7)?,
        tier: Option::<i32>::from_stack(state, 12)?.unwrap_or_default(),
        column: Option::<i32>::from_stack(state, 13)?.unwrap_or_default(),
        known: bool::from_stack(state, 8)?,
        granted_by_aura: bool::from_stack(state, 9)?,
        dependencies_unmet: bool::from_stack(state, 10)?,
        dependencies_unmet_reason: Option::<String>::from_stack(state, 11)?,
    };
    let talent_id = record.talent_id;
    store_pvp_talent_info(state, talent_id, record)?;
    // INFERRED refresh event; R88eq eq2 leaves event semantics UNKNOWN.
    dispatch_pvp_talent_update(state)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn store_pvp_talent_info(
    state: &mut LuaState,
    talent_id: i32,
    record: PvpTalentInfoRecord,
) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    #[cfg(feature = "retail-12-1-5")]
    {
        // INFERRED R88h253: the supplied picker and tooltip share the base spell identity.
        sim.pvp_talent_tooltip
            .catalog
            .entry(talent_id)
            .or_default()
            .spell_id = record.spell_id;
    }
    sim.pvp_talents.info_by_id.insert(talent_id, record);
    Ok(())
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn admin_set_selected_pvp_talent_ids(state: &mut LuaState) -> LuaResult<u32> {
    let selected = read_pvp_talent_id_array(state, 1, "A_Admin.SetSelectedPvpTalentIDs")?;
    // INFERRED host input: Retail slot buttons read their selections from the active group.
    #[cfg(feature = "retail-12-1-5")]
    {
        let mut sim = borrow_state_mut(state)?;
        let group = std::array::from_fn(|position| selected.get(position).copied());
        sim.pvp_talents.selected_talent_ids = selected.into_iter().map(Some).collect();
        let active_group = sim.pvp_talent_tooltip.active_group_index;
        sim.pvp_talent_tooltip.groups.insert(active_group, group);
    }
    #[cfg(feature = "client-wowforever")]
    {
        borrow_state_mut(state)?.pvp_talents.selected_talent_ids =
            selected.into_iter().map(Some).collect();
    }
    dispatch_pvp_talent_update(state)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn read_pvp_talent_id_array(
    state: &LuaState,
    index: i32,
    admin_function: &str,
) -> LuaResult<Vec<i32>> {
    let Val::Table(input) = rilua::table_security::unwrap_secret(state, stack_val(state, index))?
    else {
        return Err(rilua::runtime_error(format!(
            "{admin_function}: expected a talent ID array"
        )));
    };
    let table = state.gc.tables.get(input).expect("live Lua table");
    (1..=table.array_len())
        .map(
            |position| match table.get(Val::Num(position as f64), &state.gc.string_arena) {
                Val::Num(id) => Ok(id as i32),
                _ => Err(rilua::runtime_error(format!(
                    "{admin_function}: talent IDs must be numbers"
                ))),
            },
        )
        .collect()
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(super) fn dispatch_pvp_talent_update(state: &mut LuaState) -> LuaResult<u32> {
    // INFERRED event; R88eq eq2 leaves event semantics UNKNOWN.
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "PLAYER_PVP_TALENT_UPDATE",
        &[],
    )?;
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn admin_set_inspect_selected_pvp_talent(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let unit = String::from_stack(state, 1)?;
    let slot = i32::from_stack(state, 2)?;
    let talent_id = i32::from_stack(state, 3)?;
    borrow_state_mut(state)?
        .pvp_talents
        .inspect_selected_talent_ids
        .insert((unit, slot), talent_id);
    // INFERRED inspect refresh event; R88eq eq2 leaves event semantics UNKNOWN.
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "INSPECT_HONOR_UPDATE",
        &[],
    )?;
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn admin_set_pvp_talent_slot_unlock_level(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let slot = i32::from_stack(state, 1)?;
    let level = i32::from_stack(state, 2)?;
    borrow_state_mut(state)?
        .pvp_talents
        .slot_unlock_levels
        .insert(slot, level);
    dispatch_pvp_talent_update(state)
}

#[cfg(feature = "client-wowforever")]
fn admin_set_forever_pvp_talent_unlock_level(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let talent_id = i32::from_stack(state, 1)?;
    let level = i32::from_stack(state, 2)?;
    borrow_state_mut(state)?
        .pvp_talents
        .talent_unlock_levels
        .insert(talent_id, level);
    dispatch_pvp_talent_update(state)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn admin_set_pvp_talent_slot_info(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let slot_index = i32::from_stack(state, 1)?;
    let slot = super::c_tooltip_info_pvp_talent::PvpTalentSlotInput {
        enabled: bool::from_stack(state, 2)?,
        level: i32::from_stack(state, 3)?,
        available_talent_ids: read_pvp_talent_id_array(state, 4, "A_Admin.SetPvpTalentSlotInfo")?,
    };
    #[cfg(feature = "retail-12-1-5")]
    {
        let slot_index = usize::try_from(slot_index).map_err(|_| {
            rilua::runtime_error("A_Admin.SetPvpTalentSlotInfo: slot index must be nonnegative")
        })?;
        borrow_state_mut(state)?
            .pvp_talent_tooltip
            .slots
            .insert(slot_index, slot);
    }
    #[cfg(feature = "client-wowforever")]
    {
        borrow_state_mut(state)?
            .pvp_talents
            .slot_infos
            .insert(slot_index, slot);
    }
    dispatch_pvp_talent_update(state)
}

fn get_inspect_specialization(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let unit = String::from_stack(state, 1)?;
    let spec = {
        let sim = borrow_state(state)?;
        let identity = crate::lua_api::globals::unit_misc::existing_guid_for_unit(&sim, &unit);
        match (&sim.inspect_specialization_cache, identity) {
            (Some((cached, spec)), Some(identity)) if *cached == identity => *spec,
            _ => 0,
        }
    };
    state.push(Val::Num(spec as f64));
    crate::lua_api::globals::real::unit_secret_predicates::finish_identity_restricted(
        state,
        &[&unit],
        1,
    )
}

fn can_use_pvp_talent_ui(state: &mut LuaState) -> LuaResult<u32> {
    let (can_use, failure_reason) = {
        let sim = borrow_state(state)?;
        (
            sim.pvp_talents.can_use,
            sim.pvp_talents.failure_reason.clone(),
        )
    };
    let reason = state.gc.intern_string(failure_reason.as_bytes());
    state.push(Val::Bool(can_use));
    state.push(Val::Str(reason));
    Ok(2)
}

// VERIFIED two Boolean results; meanings UNKNOWN. R88eq eq1.
fn pvp_talent_alert_status(state: &mut LuaState) -> LuaResult<u32> {
    let (unspent, new_talent) = {
        let sim = borrow_state(state)?;
        (
            sim.pvp_talents.has_unspent_slot,
            sim.pvp_talents.has_new_talent,
        )
    };
    state.push(Val::Bool(unspent));
    state.push(Val::Bool(new_talent));
    Ok(2)
}

fn register_c_specialization_info_methods(
    state: &mut LuaState,
    table_ref: LuaTableRef,
) -> LuaResult<()> {
    for (name, rust_fn) in C_SPECIALIZATION_INFO_METHODS {
        table_set_rust_fn_static(state, table_ref, name, *rust_fn)?;
    }
    Ok(())
}

#[cfg(modern_retail_api)]
fn c_spec_is_spec_selection_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let class_id = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    if !matches!(class_id, Val::Num(_)) {
        return Err(rilua::runtime_error("class ID must be a number"));
    }
    let enabled = borrow_state(state)?.talents.spec_selection_enabled;
    state.push(Val::Bool(enabled));
    Ok(1)
}

#[cfg(feature = "client-wowforever")]
pub(crate) fn set_has_earned_talent_point(state: &mut LuaState) -> LuaResult<u32> {
    let Val::Bool(earned) = stack_val(state, 1) else {
        return Err(rilua::runtime_error(
            "SetHasEarnedTalentPoint: expected boolean",
        ));
    };
    crate::lua_api::methods::borrow_state_mut(state)?
        .talents
        .has_earned_talent_point = earned;
    // INFERRED (R88h266): a supplied history write refreshes the micro-button;
    // the native first-award trigger and equal-state emission stay UNKNOWN.
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "PLAYER_TALENT_UPDATE",
        &[],
    )?;
    Ok(0)
}

#[cfg(modern_retail_api)]
fn c_spec_has_player_earned_a_talent_point(state: &mut LuaState) -> LuaResult<u32> {
    // Supplied lifetime history, not an inference from level or current ranks.
    let has_earned = borrow_state(state)?.talents.has_earned_talent_point;
    state.push(Val::Bool(has_earned));
    Ok(1)
}

fn c_spec_get_specialization(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(feature = "client-mists")]
    if mists_pet_specialization::is_pet_argument(state, 2) {
        return mists_pet_specialization::push_learned(state);
    }
    let active_spec_index = borrow_state(state)?.player.active_spec_index;
    state.push(Val::Num(active_spec_index as f64));
    Ok(1)
}

fn c_spec_get_specialization_info(state: &mut LuaState) -> LuaResult<u32> {
    let class_id = stack_val(state, 7);
    if cfg!(feature = "retail-12-0-0") && class_id != Val::Nil {
        match explicit_class_spec(class_id, stack_val(state, 1)) {
            Some(spec) => push_specialization_info(state, spec),
            None => push_specialization_defaults(state),
        }
        return Ok(10);
    }
    #[cfg(any(feature = "client-era", feature = "client-anniversary"))]
    if let Some(count) = super::classic_talents::spec_info::push_talent_tab(state)? {
        return Ok(count);
    }
    #[cfg(feature = "client-mists")]
    if mists_pet_specialization::is_pet_argument(state, 3) {
        let Some(spec) = mists_pet_specialization::requested(state) else {
            return Ok(0);
        };
        push_specialization_info(state, spec);
        return Ok(10);
    }
    let requested_index = match stack_val(state, 1) {
        Val::Num(n) => n as i32,
        _ => 1,
    };
    // VERIFIED on Retail (clean-room 541, 10), INFERRED on PTR and Forever: an index without a
    // specialization gives the empty tuple.
    #[cfg(modern_retail_api)]
    let spec = requested_spec(state, requested_index);
    #[cfg(not(modern_retail_api))]
    let spec = requested_or_active_spec(state, requested_index);
    let Some(spec) = spec else {
        if cfg!(modern_retail_api) {
            push_specialization_defaults(state);
            return Ok(10);
        }
        return Ok(0);
    };
    push_specialization_info(state, spec);
    Ok(10)
}

fn explicit_class_spec(class_id: Val, index: Val) -> Option<&'static specializations::SpecInfo> {
    let class_id = positive_integer(class_id)?;
    let index = positive_integer(index)?;
    specializations::specs_for_class(class_id).nth((index - 1) as usize)
}

fn positive_integer(value: Val) -> Option<u32> {
    let Val::Num(number) = value else {
        return None;
    };
    let in_range = number >= 1.0 && number <= u32::MAX as f64;
    if in_range && number.fract() == 0.0 {
        Some(number as u32)
    } else {
        None
    }
}

fn push_specialization_defaults(state: &mut LuaState) {
    for value in [
        Val::Num(0.0),
        Val::Nil,
        Val::Nil,
        Val::Nil,
        Val::Nil,
        Val::Nil,
        Val::Num(0.0),
        Val::Nil,
        Val::Num(0.0),
        Val::Bool(true),
    ] {
        state.push(value);
    }
}

#[cfg(modern_retail_api)]
fn c_spec_get_all_class_ids(state: &mut LuaState) -> LuaResult<u32> {
    let ids: Vec<u32> = super::class_catalog::selected_ids()
        .iter()
        .map(|id| *id as u32)
        .collect();
    push_number_array(state, &ids);
    Ok(1)
}

fn c_spec_get_spec_ids(state: &mut LuaState) -> LuaResult<u32> {
    let class_id = match stack_val(state, 1) {
        Val::Num(n) if n > 0.0 => n as u32,
        _ => borrow_state(state)?.player.class_index as u32,
    };
    let spec_ids: Vec<u32> = specializations::specs_for_class(class_id)
        .map(|spec| spec.id)
        .collect();
    push_number_array(state, &spec_ids);
    Ok(1)
}

/// Push a Lua array table of the given numbers onto the stack.
fn push_number_array(state: &mut LuaState, values: &[u32]) {
    let array = create_table(state);
    let Val::Table(array_ref) = array else {
        unreachable!("create_table must return a table");
    };
    for (index, value) in values.iter().copied().enumerate() {
        if let Some(table) = state.gc.tables.get_mut(array_ref) {
            let _ = table.raw_set(
                Val::Num((index + 1) as f64),
                Val::Num(value as f64),
                &state.gc.string_arena,
            );
        }
    }
    state.gc.barrier_back(array_ref);
    state.push(array);
}

fn c_spec_get_class_id_from_spec_id(state: &mut LuaState) -> LuaResult<u32> {
    let spec_id = match stack_val(state, 1) {
        Val::Num(n) => n as u32,
        _ => 0,
    };
    let class_id = specializations::spec_by_id(spec_id)
        .map(|spec| spec.class_id as f64)
        .unwrap_or(0.0);
    state.push(Val::Num(class_id));
    Ok(1)
}

fn c_spec_get_num_specializations_for_class_id(state: &mut LuaState) -> LuaResult<u32> {
    let class_id = match stack_val(state, 1) {
        Val::Num(n) => n as u32,
        _ => 0,
    };
    let count = specializations::specs_for_class(class_id).count() as f64;
    state.push(Val::Num(count));
    Ok(1)
}

fn c_spec_is_initialized(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(true));
    Ok(1)
}

/// The player levels that open the talent and the specialization window. Retail: VERIFIED tuning rows
/// (clean room answer 656, Q11), PTR as Retail. Mists: INFERRED from the value of the condition.
/// The second condition of an Evoker, a quest, is not modeled. UNKNOWN on the other clients: no level.
const TALENT_UI_LEVELS: (i32, i32) = match crate::client_profile::ACTIVE {
    ClientProfile::Retail | ClientProfile::Ptr => (10, 10),
    ClientProfile::Mists => (15, 10),
    _ => (0, 0),
};

fn push_available_from(state: &mut LuaState, level: i32) -> LuaResult<u32> {
    let player = {
        let sim = borrow_state(state)?;
        sim.player.present.then_some(sim.player.level)
    };
    let is_available = player.is_some_and(|player| player >= level);
    let reason = match player {
        Some(player) if player < level && cfg!(feature = "client-mists") => {
            "LEVEL_TOO_LOW".to_string()
        }
        Some(player) if player < level => {
            crate::global_strings::get_global_string("FEATURE_BECOMES_AVAILABLE_AT_LEVEL")
                .unwrap_or_default()
                .replace("%d", &level.to_string())
        }
        _ => String::new(),
    };
    let reason = crate::lua_api::methods::create_string(state, &reason);
    state.push(Val::Bool(is_available));
    state.push(reason);
    Ok(2)
}

fn c_spec_can_player_use_talent_spec_ui(state: &mut LuaState) -> LuaResult<u32> {
    push_available_from(state, TALENT_UI_LEVELS.1)
}

fn c_spec_can_player_use_talent_ui(state: &mut LuaState) -> LuaResult<u32> {
    push_available_from(state, TALENT_UI_LEVELS.0)
}

#[cfg(modern_retail_api)]
fn combat_config_for_spec_group(state: &mut LuaState) -> LuaResult<u32> {
    let group = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    if matches!(group, Val::Nil) {
        return Err(rilua::runtime_error(
            "Usage: local configID = C_SpecializationInfo.GetCombatConfigIDForSpecGroup(groupIndex)",
        ));
    }
    let group = crate::lua_bridge::val_to_i32(group, 1)?;
    // WM99: every accepted index other than 1 searches the secondary flag.
    let config_id = borrow_state(state)?
        .talents
        .forever
        .combat_config_id_for_group(group);
    state.push(config_id.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}

// SpecializationInfoDocumentation.lua:379 (Retail, Forever).
// INFERRED: no spec-set catalog is modeled, so the current spec's own ID is
// the active set; any other ID does not match.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn matches_current_spec_set(state: &mut LuaState) -> LuaResult<u32> {
    let supplied = crate::lua_bridge::val_to_i32(stack_val(state, 1), 1)?;
    let active = {
        let sim = borrow_state(state)?;
        specializations::specs_for_class(sim.player.class_index as u32)
            .nth((sim.player.active_spec_index.max(1) - 1) as usize)
            .map(|spec| spec.id as i32)
    };
    state.push(Val::Bool(active == Some(supplied)));
    Ok(1)
}

fn c_spec_get_active_spec_group(state: &mut LuaState) -> LuaResult<u32> {
    let group = if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever
    {
        borrow_state(state)?.talents.forever.current_group + 1
    } else if crate::client_profile::ACTIVE.uses_retail_model() {
        #[cfg(feature = "retail-12-1-5")]
        {
            borrow_state(state)?
                .pvp_talent_tooltip
                .active_group_index
                .saturating_add(1)
        }
        #[cfg(not(feature = "retail-12-1-5"))]
        {
            1
        }
    } else {
        1
    };
    state.push(Val::Num(group as f64));
    Ok(1)
}

#[cfg(feature = "client-mists")]
fn c_spec_get_talent_info(state: &mut LuaState) -> LuaResult<u32> {
    super::mists_talents::get_talent_info(state)
}

fn c_spec_get_spells_display(state: &mut LuaState) -> LuaResult<u32> {
    let spec_id = match stack_val(state, 1) {
        Val::Num(n) => n as i32,
        _ => 0,
    };
    let Some(spell_ids) = spec_display_spell_ids(state, spec_id) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    push_number_array(state, &spell_ids);
    Ok(1)
}

fn c_spec_get_specialization_mastery_spells(state: &mut LuaState) -> LuaResult<u32> {
    let requested_index = match stack_val(state, 1) {
        Val::Num(n) => n as i32,
        _ => 1,
    };
    let mastery_spell_ids = requested_or_active_spec(state, requested_index)
        .map(|spec| spec.mastery_spell_ids)
        .unwrap_or(&[]);
    push_number_array(state, mastery_spell_ids);
    Ok(1)
}

fn c_spec_set_specialization(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(feature = "client-mists")]
    if mists_pet_specialization::is_pet_argument(state, 2) {
        return mists_pet_specialization::learn(state);
    }
    let requested_index = match stack_val(state, 1) {
        Val::Num(n) => n as i32,
        _ => 0,
    };
    let can_set = player_spec_by_index(state, requested_index).is_some();
    if can_set && let Some(results) = refuse_change_in_combat(state)? {
        return Ok(results);
    }
    if can_set {
        if let Some((cast_id, spell_id)) =
            start_specialization_change(state, requested_index.max(1))?
        {
            crate::lua_api::spellcast_events::fire_player_cast_start(state, cast_id, spell_id);
        }
    }
    state.push(Val::Bool(can_set));
    Ok(1)
}

/// The error for each caller, also for secure code, and the number of results: one false, on
/// Mists none (clean-room answers 554 and 633). UNKNOWN on Era, Anniversary and Wrath: no check.
pub(crate) fn refuse_change_in_combat(state: &mut LuaState) -> LuaResult<Option<u32>> {
    let has_check = cfg!(any(modern_retail_api, feature = "client-mists"));
    if !has_check || !borrow_state(state)?.player.in_combat {
        return Ok(None);
    }
    crate::lua_api::globals::state_backed_queries::dispatch_named_game_error(
        state,
        "LE_GAME_ERR_AFFECTING_COMBAT",
        "ERR_AFFECTING_COMBAT",
    )?;
    if cfg!(feature = "client-mists") {
        return Ok(Some(0));
    }
    state.push(Val::Bool(false));
    Ok(Some(1))
}

fn start_specialization_change(
    state: &mut LuaState,
    target_index: i32,
) -> LuaResult<Option<(u32, u32)>> {
    let mut sim = borrow_state_mut(state)?;
    if sim.player.active_spec_index == target_index && sim.player.pending_spec_change.is_none() {
        return Ok(None);
    }

    sim.player.pending_spec_change = Some(target_index);
    let now = sim.clock_elapsed().as_secs_f64();
    let cast_id = sim.next_cast_id;
    sim.next_cast_id = sim.next_cast_id.wrapping_add(1);
    let spell_id = sim.player.specialization_activation_spell_id;
    sim.casting = Some(CastingState {
        spell_id,
        spell_name: "Activate Specialization".to_string(),
        icon_path: String::new(),
        start_time: now,
        duration: SPEC_ACTIVATION_CAST_SECONDS,
        cast_id,
        target: None,
        empower: None,
        delay_time: 0.0,
        item: None,
    });
    Ok(Some((cast_id, spell_id)))
}

fn requested_or_active_spec(
    state: &LuaState,
    requested_index: i32,
) -> Option<&'static specializations::SpecInfo> {
    let (class_id, active_spec_index) = {
        let sim = borrow_state(state).ok()?;
        (sim.player.class_index as u32, sim.player.active_spec_index)
    };
    let requested_spec_index = requested_index.max(1);
    specializations::specs_for_class(class_id)
        .nth((requested_spec_index - 1) as usize)
        .or_else(|| {
            let active_spec_index = active_spec_index.max(1);
            specializations::specs_for_class(class_id).nth((active_spec_index - 1) as usize)
        })
}

/// The specialization of the index; no other one takes its place.
#[cfg(modern_retail_api)]
fn requested_spec(state: &LuaState, index: i32) -> Option<&'static specializations::SpecInfo> {
    let row = usize::try_from(index).ok()?.checked_sub(1)?;
    let class_id = borrow_state(state).ok()?.player.class_index as u32;
    specializations::specs_for_class(class_id).nth(row)
}

fn player_spec_by_index(
    state: &LuaState,
    requested_index: i32,
) -> Option<&'static specializations::SpecInfo> {
    let class_id = borrow_state(state).ok()?.player.class_index as u32;
    let requested_spec_index = requested_index.max(1);
    specializations::specs_for_class(class_id).nth((requested_spec_index - 1) as usize)
}

fn push_specialization_info(state: &mut LuaState, spec: &specializations::SpecInfo) {
    push_specialization_identity(state, spec);
    state.push(Val::Num(spec.primary_stat as f64));
    state.push(Val::Num(0.0));
    state.push(Val::Nil);
    state.push(Val::Num(0.0));
    state.push(Val::Bool(true));
}

/// The class data of the clients that learn from it.
#[cfg(not(feature = "retail-12-1-5"))]
fn spec_display_spell_ids(state: &LuaState, spec_id: i32) -> Option<Vec<u32>> {
    let class_id = borrow_state(state).ok()?.player.class_index;
    crate::class_spellbook::specialization_spells(class_id, spec_id)
}

/// The paladin lines.
#[cfg(feature = "retail-12-1-5")]
fn spec_display_spell_ids(_state: &LuaState, spec_id: i32) -> Option<Vec<u32>> {
    let mut lines =
        (1..=spellbook_data::num_skill_lines()).filter_map(spellbook_data::get_skill_line);
    let line = lines.find(|line| line.spec_id == Some(spec_id))?;
    Some(line.spells.iter().map(|entry| entry.spell_id).collect())
}

pub fn player_get_timerunning_season_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = borrow_state(state)?.timerunning_season_id.unwrap_or(0);
    state.push(Val::Num(id as f64));
    Ok(1)
}

pub fn player_is_timerunning(state: &mut LuaState) -> LuaResult<u32> {
    let active = borrow_state(state)?.timerunning_season_id.is_some();
    state.push(Val::Bool(active));
    Ok(1)
}

#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;
    use rilua::LuaApiMut;

    /// Mastery spells come from the modeled ChrSpecialization data: for the
    /// default Paladin player, spec index 2 is Protection whose mastery is
    /// Divine Bulwark (76671).
    #[test]
    fn get_specialization_mastery_spells_returns_real_spell_ids() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        if cfg!(feature = "client-wowforever") {
            // Camelot ChrSpecialization.csv: Paladin (1486) and Mage (1482)
            // have no mastery spell IDs, unlike Retail Protection.
            env.exec(
                r#"
                for _, row in ipairs({{2, 1486}, {8, 1482}}) do
                    A_Admin.SetPlayerClass(row[1])
                    assert(C_SpecializationInfo.GetSpecializationInfo(1) == row[2])
                    local spells = C_SpecializationInfo.GetSpecializationMasterySpells(1)
                    assert(type(spells) == 'table' and #spells == 0)
                end
            "#,
            )
            .unwrap();
            return;
        }

        let (count, first): (i32, i32) = env
            .eval(
                r#"
                local spells = C_SpecializationInfo.GetSpecializationMasterySpells(2)
                return #spells, spells[1]
                "#,
            )
            .expect("mastery spells should be queryable");

        assert_eq!(count, 1);
        assert_eq!(first, 76671);
    }

    /// Registering the C_SpecializationInfo namespace must merge into the
    /// existing global table rather than replace it, or the gap-filler shims
    /// installed by workaround bootstraps (pvp talents) are
    /// clobbered and Blizzard code that calls them errors at runtime.
    #[test]
    fn register_preserves_existing_specialization_info_shims() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.exec(
            r#"
            C_SpecializationInfo = C_SpecializationInfo or {}
            function C_SpecializationInfo.SentinelShim()
                return "kept"
            end
            "#,
        )
        .expect("install sentinel shim");

        {
            let mut lua = env.rilua_mut();
            super::register_c_specialization_info(lua.state_mut())
                .expect("register C_SpecializationInfo");
        }

        let kept: String = env
            .eval(
                r#"return (C_SpecializationInfo.SentinelShim and C_SpecializationInfo.SentinelShim()) or "lost""#,
            )
            .expect("sentinel shim should remain callable");
        assert_eq!(
            kept, "kept",
            "c_api registration clobbered a namespace shim"
        );

        let has_getspec: String = env
            .eval(r#"return type(C_SpecializationInfo.GetSpecialization)"#)
            .expect("GetSpecialization query");
        assert_eq!(
            has_getspec, "function",
            "c_api method missing after registration"
        );
    }
}
