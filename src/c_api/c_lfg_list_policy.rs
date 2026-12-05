//! Explicit host endgame-edit policy, without invented native eligibility thresholds.
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::{HashMap, HashSet};

/// INFERRED: unset policy denies eligibility and marks no restricted activities.
#[derive(Debug, Default)]
pub struct EndgameEditPolicy {
    pub player_valid: bool,
    authenticated: bool,
    category_authentication: HashMap<u32, bool>,
    pub restricted_activities: std::collections::HashSet<u32>,
    pub listing_requirements: ListingRequirements,
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let ns = super::ensure_namespace(state, "C_LFGList")?;
    table_set_rust_fn_static(state, ns, "IsPlayerValidForEndgameFieldEdits", |s| {
        let valid = borrow_state(s)?.lfg_endgame_policy.player_valid;
        s.push(Val::Bool(valid));
        Ok(1)
    })?;
    table_set_rust_fn_static(state, ns, "ListingUsesEndgameEditRestrictions", |s| {
        let activity = u32::from_stack(s, 1)?;
        let restricted = borrow_state(s)?
            .lfg_endgame_policy
            .restricted_activities
            .contains(&activity);
        s.push(Val::Bool(restricted));
        Ok(1)
    })?;
    if enabled() {
        register_listing_requirements(state, ns)?;
        table_set_rust_fn_static(state, ns, "IsPlayerAuthenticatedForLFG", authentication)?;
    }
    Ok(())
}

fn register_listing_requirements(
    state: &mut LuaState,
    ns: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    for (name, method) in [
        ("CanActiveEntryUseAutoAccept", auto_accept as rilua::RustFn),
        ("ValidateRequiredDungeonScore", validate_dungeon_score),
        ("ValidateRequiredPvpRatingForActivity", validate_pvp_rating),
    ] {
        table_set_rust_fn_static(state, ns, name, method)?;
    }
    if ACTIVE == ClientProfile::Retail {
        table_set_rust_fn_static(state, ns, "IsCurrentlyApplying", currently_applying)?;
    }
    Ok(())
}

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct ListingRequirements {
    auto_accept_activities: HashSet<u32>,
    dungeon_score_cap: Option<u32>,
    pvp_rating_caps: HashMap<u32, u32>,
}

fn enabled() -> bool {
    matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    if enabled() {
        builder
            .set_function("SetLfgListingRequirements", supply_requirements)?
            .set_function("SetLfgAuthentication", supply_authentication)
    } else {
        Ok(builder)
    }
}

fn authentication(state: &mut LuaState) -> LuaResult<u32> {
    let category = Option::<u32>::from_stack(state, 1)?;
    let authenticated = {
        let sim = borrow_state(state)?;
        let policy = &sim.lfg_endgame_policy;
        category
            .and_then(|id| policy.category_authentication.get(&id).copied())
            .unwrap_or(policy.authenticated)
    };
    state.push(Val::Bool(authenticated));
    Ok(1)
}

fn supply_authentication(state: &mut LuaState) -> LuaResult<u32> {
    let authenticated = bool::from_stack(state, 1)?;
    let category = Option::<u32>::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    let policy = &mut sim.lfg_endgame_policy;
    if let Some(id) = category {
        policy.category_authentication.insert(id, authenticated);
    } else {
        policy.authenticated = authenticated;
    }
    Ok(0)
}

fn supply_requirements(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let requirements =
        serde_json::from_str(&json).map_err(|error| rilua::runtime_error(error.to_string()))?;
    borrow_state_mut(state)?
        .lfg_endgame_policy
        .listing_requirements = requirements;
    Ok(0)
}

fn auto_accept(state: &mut LuaState) -> LuaResult<u32> {
    let allowed = {
        let sim = borrow_state(state)?;
        sim.lfg_active_entry.as_ref().is_some_and(|entry| {
            !entry.activity_ids.is_empty()
                && entry.activity_ids.iter().all(|id| {
                    sim.lfg_endgame_policy
                        .listing_requirements
                        .auto_accept_activities
                        .contains(id)
                })
        })
    };
    state.push(Val::Bool(allowed));
    Ok(1)
}

fn valid_requirement(value: f64, cap: Option<u32>) -> bool {
    value.is_finite()
        && value.fract() == 0.0
        && value >= 0.0
        && (value == 0.0 || cap.is_some_and(|cap| value <= f64::from(cap)))
}

fn validate_dungeon_score(state: &mut LuaState) -> LuaResult<u32> {
    let score = f64::from_stack(state, 1)?;
    let cap = borrow_state(state)?
        .lfg_endgame_policy
        .listing_requirements
        .dungeon_score_cap;
    state.push(Val::Bool(valid_requirement(score, cap)));
    Ok(1)
}

fn validate_pvp_rating(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let rating = f64::from_stack(state, 2)?;
    let cap = borrow_state(state)?
        .lfg_endgame_policy
        .listing_requirements
        .pvp_rating_caps
        .get(&id)
        .copied();
    state.push(Val::Bool(valid_requirement(rating, cap)));
    Ok(1)
}

fn currently_applying(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?
        .lfg_applications
        .iter()
        .any(|application| {
            matches!(application.status.as_str(), "applied" | "invited")
                || application.pending_status.as_deref() == Some("applied")
        });
    state.push(Val::Bool(value));
    Ok(1)
}
