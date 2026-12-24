//! Cast completion, healing, and spec change logic.

use crate::c_api::charge_state::store_recovered_charges;
use crate::lua_api::globals::combat_verbs::recovery;
use rilua::{LuaApiMut, Val};

#[cfg(all(test, feature = "player-cast-durations"))]
#[path = "cast_completion/duration_tests.rs"]
mod duration_tests;
#[cfg(all(test, feature = "retail-12-1-0"))]
#[path = "cast_completion/input_tests.rs"]
mod input_tests;
#[cfg(all(test, feature = "retail-12-1-0"))]
#[path = "cast_completion/interrupted_tests.rs"]
mod interrupted_tests;
#[cfg(all(test, feature = "retail-12-1-0"))]
#[path = "cast_completion/tests.rs"]
mod tests;

/// Take the completed cast and its resolved recipient before dispatching callbacks.
fn take_completed_cast(
    state: &std::rc::Rc<std::cell::RefCell<crate::lua_api::SimState>>,
) -> Option<crate::lua_api::game_data::CastingState> {
    let mut s = state.borrow_mut();
    let c = s.casting.as_ref()?;
    let now = s.clock_elapsed().as_secs_f64();
    if now < c.end_time() {
        return None;
    }
    s.casting.take()
}

#[cfg(all(test, feature = "player-cast-durations"))]
fn extract_completed_cast(
    state: &std::rc::Rc<std::cell::RefCell<crate::lua_api::SimState>>,
) -> Option<(u32, u32)> {
    take_completed_cast(state).map(|cast| (cast.cast_id, cast.spell_id))
}

/// The end events of a completed cast. The Classic order is INFERRED from Mists (clean room
/// request 106, item 6). The order of Retail, PTR and Forever is not traced.
const COMPLETION_EVENTS: [&str; 2] = if crate::client_profile::ACTIVE.shares_retail_12_api() {
    ["UNIT_SPELLCAST_STOP", "UNIT_SPELLCAST_SUCCEEDED"]
} else {
    ["UNIT_SPELLCAST_SUCCEEDED", "UNIT_SPELLCAST_STOP"]
};

/// Fire `COMPLETION_EVENTS` with the identity of the cast.
pub(crate) fn fire_cast_complete_events(
    env: &crate::lua_api::WowLuaEnv,
    cast_id: u32,
    spell_id: u32,
) {
    let args = crate::lua_api::spellcast_events::build_player_cast_event_args(
        "UNIT_SPELLCAST_STOP",
        cast_id,
        spell_id,
        |text| env.lua_string(text),
    );
    for event in COMPLETION_EVENTS {
        let _ = env.fire_event_with_args(event, &args);
    }
    if crate::lua_api::globals::profession_data::get_recipe(spell_id as i32).is_some() {
        let _ = env.fire_event_with_args("UPDATE_TRADESKILL_CAST_STOPPED", &[Val::Bool(false)]);
    }
}

/// Apply spell effects (damage or healing) based on spell target type.
fn apply_spell_effect(
    state: &std::rc::Rc<std::cell::RefCell<crate::lua_api::SimState>>,
    env: &crate::lua_api::WowLuaEnv,
    spell_id: u32,
    recipient: Option<&str>,
) {
    match crate::lua_api::game_data::apply_spell_to_state(state, spell_id, recipient) {
        Some(crate::lua_api::game_data::SpellEffectResult::UnitHealthChanged(unit_id)) => {
            let _ = env.fire_event_with_args("UNIT_HEALTH", &[env.lua_string(&unit_id)]);
        }
        Some(crate::lua_api::game_data::SpellEffectResult::PlayerAurasChanged) => {
            if let Err(error) = env.fire_unit_aura_full_update("player") {
                crate::logging::eprintln_elapsed(&format!("[UNIT_AURA] payload: {error}"))
            }
        }
        None => {}
    }
}

/// If a spec change was pending, apply it and fire PLAYER_SPECIALIZATION_CHANGED.
pub(crate) fn apply_spec_change(
    state: &std::rc::Rc<std::cell::RefCell<crate::lua_api::SimState>>,
    env: &crate::lua_api::WowLuaEnv,
) {
    let changed = {
        let mut s = state.borrow_mut();
        s.player.pending_spec_change.take().map(|idx| {
            s.player.active_spec_index = idx;
            #[cfg(feature = "retail-12-0-5")]
            {
                let spec_id = crate::specializations::specs_for_class(s.player.class_index as u32)
                    .nth((idx - 1) as usize)
                    .expect("pending specialization was validated at cast initiation")
                    .id;
                s.talents.switch_to_spec(spec_id);
            }
        })
    };
    if changed.is_some() {
        let _ =
            env.fire_event_with_args("PLAYER_SPECIALIZATION_CHANGED", &[env.lua_string("player")]);
        #[cfg(feature = "retail-12-0-5")]
        if let Err(error) = env.fire_event("ACTIVE_PLAYER_SPECIALIZATION_CHANGED") {
            eprintln!("Failed to publish completed specialization refresh: {error}");
        }
    }
}

/// Some channeled spells have a cast time too (Mind Control).
fn start_channel_after_cast(env: &crate::lua_api::WowLuaEnv, spell_id: u32) {
    let mut lua = env.rilua_mut();
    let state = lua.state_mut();
    if let Err(error) = crate::lua_api::globals::combat_verbs::start_spell_channel(state, spell_id)
    {
        tracing::error!(%error, spell_id, "failed to start the channel after the cast");
    }
}

/// INFERRED: the cooldown of a spell with a cast time starts when the cast is complete (clean room
/// answer 147, item 6).
fn start_cooldowns_after_cast(env: &crate::lua_api::WowLuaEnv, spell_id: u32) {
    let started = recovery::start_spell_cooldowns(&mut env.state().borrow_mut(), spell_id);
    if started && let Err(error) = env.fire_event("SPELL_UPDATE_COOLDOWN") {
        tracing::error!(%error, spell_id, "failed to publish the cooldown after the cast");
    }
    let mut lua = env.rilua_mut();
    if let Err(error) = recovery::publish_spent_charge(lua.state_mut(), spell_id) {
        tracing::error!(%error, spell_id, "failed to publish the charge after the cast");
    }
}

fn publish_recovered_charges(env: &crate::lua_api::WowLuaEnv) {
    let recovered = store_recovered_charges(&mut env.state().borrow_mut());
    if recovered {
        recovery::publish_charges(env.rilua_mut().state_mut());
    }
}

/// Advance the modeled cast lifecycle. GUI and headless callers share this
/// producer; callers may tick before the deadline without completing a cast.
pub fn tick_casting(env: &crate::lua_api::WowLuaEnv) {
    if let Some(cast) = take_completed_cast(env.state()) {
        fire_cast_complete_events(env, cast.cast_id, cast.spell_id);
        start_channel_after_cast(env, cast.spell_id);
        start_cooldowns_after_cast(env, cast.spell_id);
        let recipient = cast.target.as_ref().map(|target| target.guid.as_str());
        apply_spell_effect(env.state(), env, cast.spell_id, recipient);
        apply_spec_change(env.state(), env);
    }
    publish_recovered_charges(env);
    start_queued_cast(env);
}

fn start_queued_cast(env: &crate::lua_api::WowLuaEnv) {
    let mut lua = env.rilua_mut();
    let result = crate::lua_api::globals::combat_verbs::run_queued_cast(lua.state_mut());
    if let Err(error) = result {
        tracing::error!(%error, "failed to start the queued cast");
    }
}
