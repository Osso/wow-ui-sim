//! Garrison landing-page query backed by a neutral host input.

mod architect;
mod buildings;

use super::c_garrison_followers::abilities::{counters as counters_of, is_specialization};
use super::c_garrison_followers::reads::owned_of_type;
use super::garrison_catalogue;
use super::helpers::{ensure_namespace, set_table_array};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_table, table_set_static};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use std::collections::BTreeMap;

const EMPTY_GARRISON_TYPE: u32 = 0;
pub(super) const COVENANT_GARRISON_TYPE: u8 = 111;
const GARRISON_TYPE_KEY_MODULUS: f64 = 256.0;

#[derive(Clone, Debug)]
pub struct GarrisonLandingPage {
    /// Host-supplied type; no selection or lifecycle is modeled.
    pub garrison_type: Option<u32>,
    /// Host-supplied flags keyed by the low byte of the garrison type.
    pub minimap_button_records: std::collections::HashMap<u8, bool>,
    /// INFERRED host input for PlayerCondition 105386; no evaluator is modeled.
    pub player_condition_105386: bool,
    /// INFERRED to be the covenant ID; the native predicate checks for nonzero.
    pub player_state_value: u32,
    /// Host-observed WoD report availability and ownership, not a level heuristic.
    pub has_shipyard: bool,
    follower_counts: std::collections::HashMap<u32, u32>,
    invasion_available: bool,
    ability_counters: std::collections::HashMap<(u32, u32), FollowerAbilityCounter>,
    architect: Option<architect::ArchitectSnapshot>,
}

impl Default for GarrisonLandingPage {
    fn default() -> Self {
        Self {
            // INFERRED: the neutral host input starts at the empty-path type.
            garrison_type: Some(EMPTY_GARRISON_TYPE),
            minimap_button_records: std::collections::HashMap::new(),
            // INFERRED: 105386 is inactive until the host supplies its result.
            player_condition_105386: false,
            // INFERRED: the neutral player-state input is zero.
            player_state_value: 0,
            has_shipyard: false,
            follower_counts: Default::default(),
            invasion_available: false,
            ability_counters: Default::default(),
            architect: None,
        }
    }
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_Garrison")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetLandingPageGarrisonType",
        get_landing_page_garrison_type,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "IsLandingPageMinimapButtonVisible",
        is_landing_page_minimap_button_visible,
    )?;
    if crate::client_profile::ACTIVE.uses_retail_model() {
        register_wod_report(state, namespace)?;
        architect::register(state, namespace)?;
    }
    buildings::register(state, namespace)?;
    Ok(())
}

// INFERRED, R88h120: the original report consumes ownership directly.
fn register_wod_report(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    for (name, function) in [
        (
            "HasShipyard",
            has_shipyard as fn(&mut LuaState) -> LuaResult<u32>,
        ),
        ("GetNumFollowers", get_num_followers),
        ("IsInvasionAvailable", is_invasion_available),
        (
            "GetFollowerAbilityCountersForMechanicTypes",
            get_ability_counters,
        ),
    ] {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    if crate::client_profile::ACTIVE.uses_retail_model() {
        architect::register_admin(builder)?
            .set_function("SetGarrisonHasShipyard", set_shipyard)?
            .set_function("SetGarrisonFollowerCount", set_follower_count)?
            .set_function("SetGarrisonInvasionAvailable", set_invasion_available)?
            .set_function("SetGarrisonFollowerAbilityCounter", set_ability_counter)
    } else {
        Ok(builder)
    }
}

fn set_shipyard(state: &mut LuaState) -> LuaResult<u32> {
    let value = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.garrison_landing_page.has_shipyard = value;
    Ok(0)
}

fn has_shipyard(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.garrison_landing_page.has_shipyard;
    state.push(Val::Bool(value));
    Ok(1)
}

#[derive(Clone, Debug)]
struct FollowerAbilityCounter {
    icon: u32,
    is_specialization: bool,
}

fn set_follower_count(state: &mut LuaState) -> LuaResult<u32> {
    let follower_type = u32::from_stack(state, 1)?;
    let count = u32::from_stack(state, 2)?;
    borrow_state_mut(state)?
        .garrison_landing_page
        .follower_counts
        .insert(follower_type, count);
    Ok(0)
}

fn get_num_followers(state: &mut LuaState) -> LuaResult<u32> {
    let follower_type = u32::from_stack(state, 1)?;
    let owned = owned_of_type(state, follower_type)?.len() as u32;
    // A supplied count stands for a roster that is not known.
    let count = match owned {
        0 => borrow_state(state)?
            .garrison_landing_page
            .follower_count(follower_type),
        owned => owned,
    };
    state.push(Val::Num(f64::from(count)));
    Ok(1)
}

impl GarrisonLandingPage {
    pub(super) fn follower_count(&self, follower_type: u32) -> u32 {
        self.follower_counts
            .get(&follower_type)
            .copied()
            .unwrap_or(0)
    }
}

fn set_invasion_available(state: &mut LuaState) -> LuaResult<u32> {
    let available = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .garrison_landing_page
        .invasion_available = available;
    Ok(0)
}

fn is_invasion_available(state: &mut LuaState) -> LuaResult<u32> {
    let available = borrow_state(state)?
        .garrison_landing_page
        .invasion_available;
    state.push(Val::Bool(available));
    Ok(1)
}

fn set_ability_counter(state: &mut LuaState) -> LuaResult<u32> {
    let follower_type = u32::from_stack(state, 1)?;
    let mechanic = u32::from_stack(state, 2)?;
    let counter = FollowerAbilityCounter {
        icon: u32::from_stack(state, 3)?,
        is_specialization: bool::from_stack(state, 4)?,
    };
    borrow_state_mut(state)?
        .garrison_landing_page
        .ability_counters
        .insert((follower_type, mechanic), counter);
    Ok(0)
}

/// The abilities of a follower type by the mechanic that they counter. INFERRED: the first ability
/// stands for a mechanic that several ones counter.
fn catalogue_counters(follower_type: u32) -> BTreeMap<u32, FollowerAbilityCounter> {
    let mut counters = BTreeMap::new();
    let rows = garrison_catalogue::followers().into_iter();
    let abilities = rows.flat_map(|rows| &rows.abilities);
    for (id, ability) in abilities.filter(|(_, ability)| ability.follower_type == follower_type) {
        for (effect, _) in counters_of(*id) {
            let counter = counters.entry(effect.mechanic_id);
            counter.or_insert_with(|| FollowerAbilityCounter {
                icon: ability.icon,
                is_specialization: is_specialization(ability),
            });
        }
    }
    counters
}

// Original landing page :109 supplies this indexed table to mission tooltip
// threat rendering (GarrisonMissionTemplates.lua:2720–2722).
fn get_ability_counters(state: &mut LuaState) -> LuaResult<u32> {
    let follower_type = u32::from_stack(state, 1)?;
    let mut counters = catalogue_counters(follower_type);
    {
        let sim = borrow_state(state)?;
        let supplied = sim.garrison_landing_page.ability_counters.iter();
        let of_type = supplied.filter(|((kind, _), _)| *kind == follower_type);
        counters.extend(of_type.map(|((_, mechanic), counter)| (*mechanic, counter.clone())));
    }
    let result = create_table(state);
    for (mechanic, counter) in counters {
        let row = create_table(state);
        table_set_static(state, row, "icon", Val::Num(f64::from(counter.icon)));
        table_set_static(
            state,
            row,
            "isSpecialization",
            Val::Bool(counter.is_specialization),
        );
        set_table_array(state, result, i64::from(mechanic), row);
    }
    state.push(result);
    Ok(1)
}

fn get_landing_page_garrison_type(state: &mut LuaState) -> LuaResult<u32> {
    let garrison_type = borrow_state(state)?
        .garrison_landing_page
        .garrison_type
        .unwrap_or(EMPTY_GARRISON_TYPE);
    state.push(Val::Num(f64::from(garrison_type)));
    Ok(1)
}

fn is_landing_page_minimap_button_visible(state: &mut LuaState) -> LuaResult<u32> {
    let garrison_type = match stack_val(state, 1) {
        Val::Num(number) if number.is_finite() => number,
        _ => {
            return Err(runtime_error(
                "C_Garrison.IsLandingPageMinimapButtonVisible expects a finite number",
            ));
        }
    };
    let record_key = garrison_type.trunc().rem_euclid(GARRISON_TYPE_KEY_MODULUS) as u8;

    let sim_state = borrow_state(state)?;
    let landing_page = &sim_state.garrison_landing_page;
    let record_flag = landing_page
        .minimap_button_records
        .get(&record_key)
        .copied();
    let is_visible = match (record_key, record_flag) {
        (_, None) => false,
        (COVENANT_GARRISON_TYPE, Some(_)) => {
            landing_page.player_condition_105386 && landing_page.player_state_value != 0
        }
        (_, Some(state_flag)) => state_flag,
    };
    drop(sim_state);

    state.push(Val::Bool(is_visible));
    Ok(1)
}
