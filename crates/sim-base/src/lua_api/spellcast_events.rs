//! Shared modeled player-cast payload; GUID spelling is simulator-specific.
use rilua::Val;
use rilua::vm::state::LuaState;

use crate::client_profile::{ACTIVE, ClientProfile};

use super::methods::create_string;
use super::script_helpers::fire_named_event_state;

pub fn cast_guid(cast_id: u32) -> String {
    format!("Cast-Sim-{cast_id}")
}

pub fn player_cast_args(state: &mut LuaState, cast_id: u32, spell_id: u32) -> [Val; 4] {
    let guid = create_string(state, &cast_guid(cast_id));
    [
        create_string(state, "player"),
        cast_value(state, spell_id, guid),
        cast_value(state, spell_id, Val::Num(spell_id as f64)),
        Val::Num(cast_id as f64),
    ]
}

/// An event value about a cast of the player: secret for a spell that the client flags so. The unit
/// and the cast bar ID stay public (`docs/specs/spell-secrecy.md`).
pub fn cast_value(state: &mut LuaState, spell_id: u32, value: Val) -> Val {
    if super::globals::utility_system_spell::own_cast_is_secret(spell_id) {
        super::globals::real::unit_secret_predicates::secret_copy(state, value)
    } else {
        value
    }
}

/// The name and rank that the 3.3.5 cast queries and events give. The rank is empty for a spell
/// without a subtext.
pub fn spell_name_and_rank(spell_id: u32) -> Option<(&'static str, &'static str)> {
    let name = crate::spell_lookup::get_spell_name(spell_id)?;
    let rank = crate::spells::get_spell(spell_id).map_or("", |spell| spell.subtext);
    Some((name, rank))
}

pub fn build_player_cast_event_args(
    state: &mut LuaState,
    event: &str,
    cast_id: u32,
    spell_id: u32,
) -> Vec<Val> {
    let channel_event = matches!(
        event,
        "UNIT_SPELLCAST_CHANNEL_START"
            | "UNIT_SPELLCAST_CHANNEL_UPDATE"
            | "UNIT_SPELLCAST_CHANNEL_STOP"
    );
    if ACTIVE != ClientProfile::Wrath {
        let mut args = player_cast_args(state, cast_id, spell_id);
        // VERIFIED on Mists (clean room request 106), INFERRED on Era and Anniversary.
        if channel_event && !ACTIVE.shares_retail_12_api() {
            args[1] = Val::Nil;
        }
        // VERIFIED on Mists and Retail (clean room answer 333, B6), INFERRED on the other clients.
        // The payload of `UnitDocumentation.lua` has no cast bar ID.
        if matches!(
            event,
            "UNIT_SPELLCAST_RETICLE_CLEAR" | "UNIT_SPELLCAST_RETICLE_TARGET"
        ) {
            args[1] = Val::Nil;
            return args[..3].to_vec();
        }
        return args.to_vec();
    }
    let Some((name, rank)) = spell_name_and_rank(spell_id) else {
        return vec![create_string(state, "player")];
    };
    let cast_count = if channel_event { 0 } else { cast_id };
    vec![
        create_string(state, "player"),
        create_string(state, name),
        create_string(state, rank),
        Val::Num(cast_count as f64),
    ]
}

/// The client asks the server for a cast. The payload of the six clients with a documentation is
/// unit, target name, cast GUID, spell ID (VERIFIED, `UnitDocumentation.lua`). INFERRED: Wrath
/// sends unit, name, rank, target name, cast count. A cast without a target GUID gives nil
/// (VERIFIED on Mists and Retail, clean room answer 117; INFERRED elsewhere).
pub(crate) fn fire_player_cast_sent(
    state: &mut LuaState,
    cast_id: u32,
    spell_id: u32,
    target_name: Option<&str>,
) {
    let event = "UNIT_SPELLCAST_SENT";
    let mut args = build_player_cast_event_args(state, event, cast_id, spell_id);
    let target = target_name.map_or(Val::Nil, |name| create_string(state, name));
    let target = cast_value(state, spell_id, target);
    if ACTIVE != ClientProfile::Wrath {
        args = vec![args[0], target, args[1], args[2]];
    } else if args.len() > 1 {
        args.insert(3, target);
    }
    fire_named_event_state(state, event, &args);
}

pub fn announce_cast_heal(state: &mut LuaState) {
    super::globals::real::heal_prediction::announce_own_heal(state)
        .expect("registered cast producer has simulator state");
}

pub fn fire_player_cast_start(state: &mut LuaState, cast_id: u32, spell_id: u32) {
    // A replacement callback can supersede this producer before it publishes START.
    if !is_current_cast(state, cast_id) {
        return;
    }
    crate::lua_api::channeling::cancel_for_cast(state)
        .expect("registered cast producer has simulator state");
    if !is_current_cast(state, cast_id) {
        return;
    }
    fire_player_cast_event(state, "UNIT_SPELLCAST_START", cast_id, spell_id);
    announce_cast_heal(state);
}

fn is_current_cast(state: &LuaState, cast_id: u32) -> bool {
    super::methods::borrow_state(state)
        .expect("registered cast producer has simulator state")
        .casting
        .as_ref()
        .is_some_and(|cast| cast.cast_id == cast_id)
}

/// Discard a deferred specialization only when its owning cast is replaced or cancelled.
pub fn clear_replaced_specialization(sim: &mut super::SimState) {
    if sim
        .casting
        .as_ref()
        .is_some_and(|cast| cast.spell_id == sim.player.specialization_activation_spell_id)
    {
        sim.player.pending_spec_change = None;
    }
}

pub fn fire_player_cast_event(state: &mut LuaState, event: &str, cast_id: u32, spell_id: u32) {
    let args = build_player_cast_event_args(state, event, cast_id, spell_id);
    fire_named_event_state(state, event, &args);
    if event == "UNIT_SPELLCAST_STOP" {
        announce_cast_heal(state);
    }
}
