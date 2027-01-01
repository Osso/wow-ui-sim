//! State supplied by the simulator for addon restriction queries.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const INACTIVE: u8 = 0;
const ACTIVATING: u8 = 1;
pub const ACTIVE_STATE: u8 = 2;
const CHALLENGE_MODE: usize = 2;
pub(crate) const MAP: usize = 4;
pub const CHAT: usize = 5;
const FORCED_CVARS: [&str; 6] = [
    "addonCombatRestrictionsForced",
    "addonEncounterRestrictionsForced",
    "addonChallengeModeRestrictionsForced",
    "addonPvPMatchRestrictionsForced",
    "addonMapRestrictionsForced",
    "addonChatRestrictionsForced",
];

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever",
    feature = "retail-12-0-0"
))]
pub(crate) fn restriction_kind_active(sim: &crate::lua_api::state::SimState, kind: usize) -> bool {
    sim.restricted_actions[kind] == ACTIVE_STATE
}

impl crate::lua_api::state::SimState {
    /// `C_ChatInfo.InChatMessagingLockdown`. INFERRED: it is the restriction state "Chat".
    pub fn chat_messaging_lockdown(&self) -> bool {
        self.restricted_actions[CHAT] == ACTIVE_STATE
    }
}

/// Holds until the next change of an encounter, a challenge or a PvP match.
#[cfg(chat_lockdown_api)]
pub fn set_chat(state: &mut LuaState, active: bool) -> LuaResult<()> {
    set_restriction(state, CHAT, active)
}

pub fn supported() -> bool {
    matches!(
        ACTIVE,
        ClientProfile::Retail
            | ClientProfile::Ptr
            | ClientProfile::WowForever
            | ClientProfile::Mists
            | ClientProfile::Era
            | ClientProfile::Anniversary
    )
}

pub(crate) fn initial_states(cvars: &crate::cvars::CVarStorage) -> [u8; 6] {
    std::array::from_fn(|kind| {
        if supported() && cvars.get_bool(FORCED_CVARS[kind]) {
            ACTIVE_STATE
        } else {
            INACTIVE
        }
    })
}

/// An instance map activates the Map restriction (answer 644). Its map flag 512, which frees a
/// map, is not modeled: `A_Admin.SetRestrictionContext` supplies it.
pub fn follow_instance(state: &mut LuaState) -> LuaResult<()> {
    let matches = {
        let sim = borrow_state(state)?;
        sim.world.in_instance && sim.world.instance_type != "none"
    };
    set_map_condition(state, matches)
}

pub fn set_map_condition(state: &mut LuaState, matches: bool) -> LuaResult<()> {
    if !supported() {
        return Ok(());
    }
    borrow_state_mut(state)?.restriction_map_matches = matches;
    set_restriction(state, MAP, matches)?;
    recompute_chat(state)
}

/// The setting `addonChatRestrictionsEnabled` of the client has no CVar registration. INFERRED
/// (clean-room answer 648): it is on at start, so only a stored `0` switches it off.
pub(crate) fn chat_restrictions_enabled(sim: &crate::lua_api::state::SimState) -> bool {
    sim.cvars
        .get_entry("addonChatRestrictionsEnabled")
        .as_deref()
        != Some("0")
}

fn recompute_chat(state: &mut LuaState) -> LuaResult<()> {
    let chat = {
        let sim = borrow_state(state)?;
        chat_restrictions_enabled(&sim)
            && sim.restriction_chat_client_flag
            && sim.restriction_map_matches
            && [1, 2, 3]
                .iter()
                .any(|&kind| sim.restricted_actions[kind] == ACTIVE_STATE)
    };
    borrow_state_mut(state)?.restricted_actions_natural[CHAT] = chat;
    recompute_restriction(state, CHAT)
}

pub fn apply_host_event(state: &mut LuaState, event: &str) -> LuaResult<()> {
    let transition = match event {
        "ENCOUNTER_START" => Some((1, true)),
        "ENCOUNTER_END" => Some((1, false)),
        "PVP_MATCH_ACTIVE" => Some((3, true)),
        "PVP_MATCH_COMPLETE" | "PVP_MATCH_INACTIVE" => Some((3, false)),
        _ => None,
    };
    if let Some((kind, active)) = transition {
        set_restriction(state, kind, active)?;
    }
    Ok(())
}

pub fn set_challenge_mode(state: &mut LuaState, active: bool) -> LuaResult<()> {
    set_restriction(state, CHALLENGE_MODE, active)
}

pub fn set_restriction(state: &mut LuaState, kind: usize, active: bool) -> LuaResult<()> {
    if !supported() {
        return Ok(());
    }
    borrow_state_mut(state)?.restricted_actions_natural[kind] = active;
    recompute_restriction(state, kind)?;
    if (1..=3).contains(&kind) {
        recompute_chat(state)?;
    }
    Ok(())
}

pub fn update_forced_cvar(state: &mut LuaState, name: &str) -> LuaResult<()> {
    if !supported() {
        return Ok(());
    }
    if name.eq_ignore_ascii_case("addonChatRestrictionsEnabled") {
        return recompute_chat(state);
    }
    if let Some(kind) = FORCED_CVARS
        .iter()
        .position(|cvar| cvar.eq_ignore_ascii_case(name))
    {
        recompute_restriction(state, kind)?;
        if (1..=3).contains(&kind) {
            recompute_chat(state)?;
        }
    }
    Ok(())
}

fn recompute_restriction(state: &mut LuaState, kind: usize) -> LuaResult<()> {
    let (old, active) = {
        let sim = borrow_state(state)?;
        (
            sim.restricted_actions[kind],
            sim.restricted_actions_natural[kind] || sim.cvars.get_bool(FORCED_CVARS[kind]),
        )
    };
    if old == ACTIVATING || (old == ACTIVE_STATE) == active {
        return Ok(());
    }
    let next = if active { ACTIVATING } else { INACTIVE };
    let outer_dispatch = {
        let mut sim = borrow_state_mut(state)?;
        sim.restricted_actions[kind] = next;
        std::mem::replace(&mut sim.restricted_actions_dispatching, true)
    };
    let dispatched = dispatch_event_now(
        state,
        "ADDON_RESTRICTION_STATE_CHANGED",
        &[Val::Num(kind as f64), Val::Num(f64::from(next))],
    );
    borrow_state_mut(state)?.restricted_actions_dispatching = outer_dispatch;
    dispatched?;
    if active && borrow_state(state)?.restricted_actions[kind] == ACTIVATING {
        borrow_state_mut(state)?.restricted_actions[kind] = ACTIVE_STATE;
    }
    Ok(())
}
