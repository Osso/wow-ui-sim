//! Cast completion, healing, and spec change logic.

use crate::lua_api::game_data::CastingState;
use crate::lua_api::globals::admin_spec::complete_specialization_change;
use crate::lua_api::globals::combat_verbs::recovery::CooldownNotice;
use crate::lua_api::script_helpers::root_dispatch_values;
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
) -> Option<CastingState> {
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
    // A listener can collect garbage: the Lua stack keeps the strings for the second event.
    let saved_top = root_dispatch_values(env.rilua_mut().state_mut(), &[], &args);
    for event in COMPLETION_EVENTS {
        let _ = env.fire_event_with_args(event, &args);
    }
    env.rilua_mut().state_mut().top = saved_top;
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
            let _ = env.announce_unit_health(&unit_id);
        }
        #[cfg(not(modern_retail_api))]
        Some(crate::lua_api::game_data::SpellEffectResult::TrackingChanged) => {
            let _ = env.fire_event(crate::c_api::classic_tracking::UPDATE_EVENT);
        }
        None => {}
    }
}

/// If a spec change was pending, apply it and send its events.
pub(crate) fn apply_spec_change(
    state: &std::rc::Rc<std::cell::RefCell<crate::lua_api::SimState>>,
    env: &crate::lua_api::WowLuaEnv,
) {
    let pending = state.borrow_mut().player.pending_spec_change.take();
    let Some(index) = pending else {
        return;
    };
    let changed = complete_specialization_change(env.rilua_mut().state_mut(), index);
    if let Err(error) = changed {
        tracing::error!(%error, "failed to publish the change of the specialization");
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

/// Ghost Wolf has a cast time.
fn change_form_after_cast(env: &crate::lua_api::WowLuaEnv, spell_id: u32) {
    use crate::lua_api::globals::real::shapeshift::cast_form_spell;
    if let Err(error) = cast_form_spell(env.rilua_mut().state_mut(), spell_id) {
        tracing::error!(%error, spell_id, "failed to change the form after the cast");
    }
}

fn mount_after_cast(env: &crate::lua_api::WowLuaEnv, spell_id: u32) {
    let mut lua = env.rilua_mut();
    if let Err(error) = crate::c_api::mount_summon::finish_mount_spell(lua.state_mut(), spell_id) {
        tracing::error!(%error, spell_id, "failed to mount after the cast");
    }
}

#[cfg(any(feature = "client-wrath", classic_client_api))]
fn craft_after_cast(env: &crate::lua_api::WowLuaEnv, cast: &CastingState) {
    use crate::lua_api::globals::real::classic_crafting::finish_cast;
    if let Err(error) = finish_cast(env.rilua_mut().state_mut(), cast.cast_id) {
        tracing::error!(%error, spell_id = cast.spell_id, "failed to craft after the cast");
    }
}

#[cfg(modern_retail_api)]
fn obliterate_after_cast(env: &crate::lua_api::WowLuaEnv, spell_id: u32) {
    use crate::c_api::c_obliterum::{OBLITERATE_SPELL, finish_cast};
    if spell_id != OBLITERATE_SPELL {
        return;
    }
    if let Err(error) = finish_cast(env.rilua_mut().state_mut()) {
        tracing::error!(%error, "failed to destroy the obliterated item");
    }
}

/// Give back the charges whose recovery ended, start the cooldowns of the completed cast, and send
/// one notice for both.
///
/// INFERRED: the cooldown of a spell with a cast time starts when the cast is complete (clean room
/// answer 147, item 6).
fn update_cooldowns(env: &crate::lua_api::WowLuaEnv, completed: Option<&CastingState>) {
    let mut notice = CooldownNotice::default();
    {
        let mut sim = env.state().borrow_mut();
        notice.recover_charges(&mut sim);
        if let Some(cast) = completed {
            notice.finish_cast(&mut sim, cast.spell_id, cast.item.as_ref());
        }
    }
    notice.publish(env.rilua_mut().state_mut());
}

/// Advance the modeled cast lifecycle. GUI and headless callers share this
/// producer; callers may tick before the deadline without completing a cast.
pub fn tick_casting(env: &crate::lua_api::WowLuaEnv) {
    if let Some(cast) = take_completed_cast(env.state()) {
        fire_cast_complete_events(env, cast.cast_id, cast.spell_id);
        start_channel_after_cast(env, cast.spell_id);
        update_cooldowns(env, Some(&cast));
        change_form_after_cast(env, cast.spell_id);
        let recipient = cast.target.as_ref().map(|target| target.guid.as_str());
        apply_spell_effect(env.state(), env, cast.spell_id, recipient);
        mount_after_cast(env, cast.spell_id);
        #[cfg(any(feature = "client-wrath", classic_client_api))]
        craft_after_cast(env, &cast);
        #[cfg(modern_retail_api)]
        obliterate_after_cast(env, cast.spell_id);
        apply_spec_change(env.state(), env);
    } else {
        update_cooldowns(env, None);
    }
    start_queued_cast(env);
}

fn start_queued_cast(env: &crate::lua_api::WowLuaEnv) {
    let mut lua = env.rilua_mut();
    let result = crate::lua_api::globals::combat_verbs::run_queued_cast(lua.state_mut());
    if let Err(error) = result {
        tracing::error!(%error, "failed to start the queued cast");
    }
}
