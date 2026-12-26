//! Combat / cast verbs that mutate `SimState.casting`.
//!
//! Migrates action/cast globals off `GLOBAL_NIL_STUBS` onto the existing cast
//! pipeline so the simulator can exercise spell-in-flight UI:
//!
//! - `AttackTarget()`         — starts an "Auto Attack" cast marker
//! - `StopAttack()`           — clears the Auto Attack marker
//! - `CastSpell(id [, unit])`         — legacy signature, forwards to CastSpellByID
//! - `CastSpell(slot, bookType)`      — legacy spellbook signature
//! - `CastSpellByID(id [, unit])`     — starts/executes the spell
//! - `CastSpellByName(name [, unit])` — resolves and starts/executes the spell
//! - `SpellTargetUnit(unit)`  — no-op when no cast pending; consumes the
//!   pending cast target when one exists
//! - `SpellIsTargeting()`     — false until the sim models spell targeting
//! - `SpellStopCasting()`     — clears the active cast marker and reports
//!   whether anything was interrupted
//! - `SpellCancelQueuedSpell()` — drops the cast that waits for its cooldown
//! - `SpellCanTargetItem()`   — false until item-targeting cursor exists
//! - `SpellCanTargetItemID()` — false until item-targeting cursor exists
//! - `SpellStopTargeting()`   — cancels Forever's pending pet move-to command;
//!   spell-targeting cursors remain unmodeled
//! - `UseAction(slot [, unit])` — cast/execute the spell in an action bar slot
//! - `ActionButtonDown(id)` / `ActionButtonUp(id)` — main bar key dispatch
//! - `MultiActionButtonDown(barName, id)` / `MultiActionButtonUp(...)` —
//!   multi-bar key dispatch into the bar's `actionButtons` table
//! - `ExtraActionButtonKey(id, isDown)` — extra action bar key dispatch
//! - `TryUseActionButton(button, checkingFromDown)` — fires the action bound
//!   to a button during a key down, mirroring SecureActionButton_OnClick
//!
//! Registered from `register_tail_globals` in `register.rs` — runs after
//! `missing_surface` so the real Rust bodies overwrite any pre-existing
//! stub_nil entries that slipped through the stubs pass.

use crate::c_api::action_macros::find_mount_spell;
use crate::c_api::action_usability::may_cast;
use crate::lua_api::SimState;
use crate::lua_api::env::WowLuaAppData;
use crate::lua_api::game_data::{
    self, CastTargetSnapshot, CastingState, SpellEffectResult, SpellTargetType,
};
use crate::lua_api::globals::spellbook_data;
use crate::lua_api::globals::state_backed_queries::dispatch_game_error;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, call_function_state, create_string, extract_frame_id,
    table_get, val_to_string,
};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_bridge::{FromStack, stack_val};
use crate::widget::AttributeValue;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaApiMut, LuaResult, Val};
use sim_input::TargetInfo;

#[cfg(not(feature = "client-wrath"))]
pub(crate) mod pet_cast;
pub(crate) mod recovery;
mod refusal;

use recovery::CooldownNotice;

const BUTTON_STATE_PUSHED: &str = "PUSHED";
const BUTTON_STATE_NORMAL: &str = "NORMAL";

const AUTO_ATTACK_NAME: &str = "Auto Attack";
const DEFAULT_ICON: &str = "Interface/Icons/INV_Misc_QuestionMark";

fn spell_name(spell_id: u32) -> String {
    crate::spell_lookup::get_spell_name(spell_id)
        .or_else(|| crate::spell_lookup::item_spell_name(spell_id))
        .map_or_else(|| format!("Spell {spell_id}"), str::to_string)
}

fn spell_icon(spell_id: u32) -> String {
    crate::spell_lookup::get_spell(spell_id)
        .and_then(|spell| crate::manifest_interface_data::get_texture_path(spell.icon_file_data_id))
        .unwrap_or(DEFAULT_ICON)
        .to_string()
}

fn start_cast(
    state: &mut LuaState,
    spell_id: u32,
    spell_name: &str,
    icon_path: &str,
    duration: f64,
) -> Option<u32> {
    let mut cast = cast_payload(spell_id, spell_name, icon_path, duration);
    cast.cast_id = reserve_cast_id(state).ok()?;
    publish_cast(state, cast)
}

fn reserve_cast_id(state: &LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let cast_id = sim.next_cast_id;
    sim.next_cast_id = cast_id.wrapping_add(1);
    Ok(cast_id)
}

fn cast_payload(spell_id: u32, name: &str, icon: &str, duration: f64) -> CastingState {
    CastingState {
        spell_id,
        spell_name: name.to_owned(),
        icon_path: icon.to_owned(),
        start_time: 0.0,
        duration,
        cast_id: 0,
        target: None,
        empower: None,
        delay_time: 0.0,
    }
}

fn publish_cast(state: &mut LuaState, mut cast: CastingState) -> Option<u32> {
    let mut st = borrow_state_mut(state).ok()?;
    let cast_id = cast.cast_id;
    crate::lua_api::spellcast_events::clear_replaced_specialization(&mut st);
    cast.start_time = st.clock_elapsed().as_secs_f64();
    st.casting = Some(cast);
    drop(st);
    if let Err(error) = crate::lua_api::channeling::cancel_for_cast(state) {
        tracing::error!(%error, "failed to cancel replaced channel");
        return None;
    }
    Some(cast_id)
}

fn clear_cast_if_named(state: &mut LuaState, expected_name: &str) {
    let Ok(mut st) = borrow_state_mut(state) else {
        return;
    };
    if st
        .casting
        .as_ref()
        .is_some_and(|c| c.spell_name == expected_name)
    {
        st.casting = None;
    }
}

/// `AttackTarget()` — engage auto-attack on the current target.
fn attack_target(state: &mut LuaState) -> LuaResult<u32> {
    let _ = start_cast(state, 0, AUTO_ATTACK_NAME, DEFAULT_ICON, f64::INFINITY);
    Ok(0)
}

/// VERIFIED: StartAttack is declared in Retail PlayerScriptDocumentation.lua:1583
/// and Forever :1817. INFERRED: resolve a live hostile before engaging the marker.
fn start_attack(state: &mut LuaState) -> LuaResult<u32> {
    let target = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let exact = Option::<bool>::from_stack(state, 2)?.unwrap_or(false);
    let candidate = {
        let sim = borrow_state(state)?;
        let token = if target.is_empty() || target == "0" {
            "target"
        } else {
            &target
        };
        super::targeting_verbs::resolve_unit_snapshot(&sim, token)
            .or_else(|| find_enemy_by_attack_name(&sim, &target, exact))
            .filter(|unit| unit.is_enemy && unit.health > 0)
    };
    let Some(candidate) = candidate else {
        return Ok(0);
    };
    start_attack_on(state, candidate)
}

fn start_attack_on(state: &mut LuaState, candidate: TargetInfo) -> LuaResult<u32> {
    let cast_id = start_cast(state, 0, AUTO_ATTACK_NAME, DEFAULT_ICON, f64::INFINITY);
    let mut sim = borrow_state_mut(state)?;
    if let Some(cast) = sim
        .casting
        .as_mut()
        .filter(|cast| Some(cast.cast_id) == cast_id)
    {
        cast.target = Some(crate::lua_api::game_data::CastTargetSnapshot {
            guid: candidate.guid,
            name: candidate.name,
            is_player: candidate.is_player,
        });
    }
    Ok(0)
}

fn find_enemy_by_attack_name(
    sim: &crate::lua_api::SimState,
    name: &str,
    exact: bool,
) -> Option<TargetInfo> {
    if name.is_empty() {
        return None;
    }
    let name = name.to_ascii_lowercase();
    sim.enemy_pool
        .iter()
        .find(|unit| {
            let candidate = unit.name.to_ascii_lowercase();
            candidate == name || (!exact && candidate.starts_with(&name))
        })
        .cloned()
}

/// `StopAttack()` — drop the auto-attack marker if present.
fn stop_attack(state: &mut LuaState) -> LuaResult<u32> {
    clear_cast_if_named(state, AUTO_ATTACK_NAME);
    Ok(0)
}

fn stack_u32(state: &mut LuaState, index: i32) -> Option<u32> {
    match stack_val(state, index) {
        Val::Num(n) => Some(n as u32),
        _ => None,
    }
}

/// The spell that the text of a cast names. Mists, Wrath, Era and Anniversary find only
/// spells of the player's book. Forever also searches the catalogue, which names spells
/// outside `known_spells`.
#[cfg(not(feature = "retail-12-1-5"))]
fn resolve_spell_id_by_name(state: &LuaState, name: &str) -> Option<u32> {
    let known = known_spell_by_name(state, name);
    if !crate::client_profile::ACTIVE.shares_retail_12_api() {
        return known;
    }
    known.or_else(|| {
        spellbook_data::find_catalogue_spell(spellbook_data::catalogue_for_lua(state), name)
    })
}

/// The spell that a macro names: only a spell that the player knows (clean room answers 241
/// section 4 and 243 section 4), in a book or as a collected mount (answer 248). One leading
/// `!` is not part of the name.
pub(crate) fn known_macro_spell(state: &LuaState, text: &str) -> Option<u32> {
    let name = text.strip_prefix('!').unwrap_or(text);
    #[cfg(modern_retail_api)]
    let in_books = crate::c_api::action_macros::find_known_spell(state, text);
    #[cfg(not(modern_retail_api))]
    let in_books = known_spell_by_name(state, name);
    in_books.or_else(|| find_mount_spell(&*borrow_state(state).ok()?, name))
}

/// The known spell of `Name` or `Name(subtext)`.
#[cfg(not(feature = "retail-12-1-5"))]
fn known_spell_by_name(state: &LuaState, name: &str) -> Option<u32> {
    #[cfg(feature = "client-wrath")]
    return super::real::wrath_spell_slots::spell_id_for_text(state, name);
    #[cfg(any(
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wowforever"
    ))]
    return super::real::known_spell_names::known_spell_for_text(state, name);
}

/// The spell queries by name: the player's book, then the pet book. With spell ranks, a name
/// gives the highest known rank and `Name(Rank N)` gives that rank if it is known. Retail and
/// PTR use the lookup of the macros (VERIFIED, answer 285 part 4).
pub(crate) fn known_rank_by_name(state: &LuaState, name: &str) -> Option<u32> {
    #[cfg(feature = "retail-12-1-5")]
    return known_macro_spell(state, name);
    #[cfg(not(feature = "retail-12-1-5"))]
    known_spell_by_name(state, name).or_else(|| pet_spell_by_name(state, name))
}

/// A cast does not read the pet book, because the player does not cast a pet spell. On Wrath
/// the slot records of [`known_spell_by_name`] hold the pet book.
#[cfg(not(feature = "retail-12-1-5"))]
fn pet_spell_by_name(state: &LuaState, name: &str) -> Option<u32> {
    #[cfg(any(
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wowforever"
    ))]
    return super::real::known_spell_names::pet_spell_for_text(state, name);
    #[cfg(feature = "client-wrath")]
    {
        let _ = (state, name);
        None
    }
}

/// [`known_rank_by_name`] for a Lua argument. A number gives `None`.
#[cfg(not(feature = "retail-12-0-0"))]
pub(crate) fn known_rank_argument(state: &LuaState, index: i32) -> Option<u32> {
    let name = crate::lua_api::methods::val_to_string(state, stack_val(state, index))?;
    known_rank_by_name(state, &name)
}

fn spell_can_execute_now(
    state: &LuaState,
    spell_id: u32,
    recipient: Option<&TargetInfo>,
) -> LuaResult<bool> {
    let st = borrow_state(state)?;
    // A `FUTURESPELL` is not castable, neither by slot nor by ID.
    if spellbook_data::is_future_spell(spellbook_data::player_catalogue(&st), spell_id) {
        return Ok(false);
    }
    if st.missing_form(spell_id).is_some() {
        return Ok(false);
    }
    let target_type = game_data::spell_target_type(spell_id);
    if let Some(unit) = recipient {
        return Ok(match target_type {
            SpellTargetType::Harmful => unit.is_enemy && unit.health > 0,
            SpellTargetType::Helpful => !unit.is_enemy && unit.health > 0,
            SpellTargetType::SelfOnly => true,
        });
    }
    Ok(target_type != SpellTargetType::Harmful
        || st.current_target.as_ref().is_some_and(|unit| unit.is_enemy))
}

fn start_instant_spell_cooldowns(state: &mut LuaState, spell_id: u32) -> LuaResult<()> {
    let mut notice = CooldownNotice::default();
    {
        let mut sim = borrow_state_mut(state)?;
        notice.start_global_cooldown(&mut sim, spell_id);
        notice.start_spell_cooldowns(&mut sim, spell_id);
    }
    notice.publish(state);
    Ok(())
}

/// Cast on the unit of the token, not on the current target. INFERRED: a unit for which `UnitExists`
/// is false is a bad target, and a spell that needs no target unit is cast anyway.
pub(crate) fn execute_spell_on_unit(
    state: &mut LuaState,
    spell_id: u32,
    token: &str,
) -> LuaResult<()> {
    let token = super::unit_misc::normalize_unit_token(token);
    // The cast keeps the unit, not the pointer: `mouseover` is read once.
    let token = super::unit_api::resolve_mouseover(&*borrow_state(state)?, &token).to_owned();
    let target_type = game_data::spell_target_type(spell_id);
    let target = super::targeting_verbs::cast_target_for_unit(
        &*borrow_state(state)?,
        &token,
        target_type == SpellTargetType::Harmful,
    );
    let Some(mut target) = target else {
        if target_type == SpellTargetType::SelfOnly {
            return execute_spell(state, spell_id, None);
        }
        return refuse_cast(state, spell_id, "UNIT_SPELLCAST_FAILED");
    };
    target.name = super::group_queries::unit_name_for(state, &token)?;
    execute_spell(state, spell_id, Some(&target))
}

/// Cast on the unit, or on the current target without a unit.
fn execute_spell_on_optional_unit(
    state: &mut LuaState,
    spell_id: u32,
    unit: Option<&str>,
) -> LuaResult<()> {
    match unit {
        Some(unit) if !unit.is_empty() => execute_spell_on_unit(state, spell_id, unit),
        _ => execute_spell(state, spell_id, None),
    }
}

/// The player clicks or names a spell: cancel it if it is active, or else cast it.
pub(crate) fn cancel_or_cast_spell(
    state: &mut LuaState,
    spell_id: u32,
    unit: Option<&str>,
) -> LuaResult<()> {
    if super::real::shapeshift::cancel_active_spell(state, spell_id)? {
        return Ok(());
    }
    execute_spell_on_optional_unit(state, spell_id, unit)
}

/// An ID that the client does not have casts nothing and sends no event (INFERRED). A spell of
/// the client without a simulator record is cast with its own cast time.
fn execute_spell(
    state: &mut LuaState,
    spell_id: u32,
    recipient: Option<&TargetInfo>,
) -> LuaResult<()> {
    if let Some(skill_line_id) = spellbook_data::profession_skill_line_for_spell(spell_id) {
        return open_spell_profession(state, spell_id, skill_line_id);
    }
    if !crate::spell_lookup::spell_exists(spell_id) {
        return Ok(());
    }

    if !spell_can_execute_now(state, spell_id, recipient)? {
        crate::logging::eprintln_elapsed(&format!(
            "[spellcast] BLOCKED spell_id={spell_id} reason=spell_can_execute_now_false"
        ));
        refuse_cast(state, spell_id, "UNIT_SPELLCAST_FAILED")?;
        return report_missing_form(state, spell_id);
    }

    #[cfg(feature = "client-wowforever")]
    if crate::c_api::c_spell::auto_repeat::start_auto_repeat_if_capable(state, spell_id)? {
        return Ok(());
    }
    // UNKNOWN: native can also queue the cast (clean room answer 119, item 1). INFERRED: the player
    // sees "Another action is in progress", and the running cast continues.
    if spell_cast_in_progress(&*borrow_state(state)?) {
        return refuse_cast(state, spell_id, "UNIT_SPELLCAST_FAILED_QUIET");
    }
    if !spell_is_ready(&*borrow_state(state)?, spell_id, recipient) {
        return queue_or_refuse_cast(state, spell_id, recipient);
    }
    let cast_id = send_cast(state, spell_id, recipient)?;
    if start_timed_spell_cast(state, cast_id, spell_id, recipient)? {
        return Ok(());
    }
    execute_instant_spell(state, cast_id, spell_id, recipient)
}

/// VERIFIED text on Mists and Retail (clean room answer 305). INFERRED: the error follows the
/// event of the cast and has the number of the other spell errors.
fn report_missing_form(state: &mut LuaState, spell_id: u32) -> LuaResult<()> {
    let Some(form) = borrow_state(state)?.missing_form(spell_id) else {
        return Ok(());
    };
    let format = crate::c_api::global_val(state, "SPELL_FAILED_ONLY_SHAPESHIFT");
    let text = val_to_string(state, format).unwrap_or_default();
    let message = create_string(state, &text.replacen("%s", form, 1));
    dispatch_game_error(state, "LE_GAME_ERR_SPELL_FAILED_S", message)
}

fn spell_is_ready(sim: &SimState, spell_id: u32, recipient: Option<&TargetInfo>) -> bool {
    let target = recipient.or_else(|| current_target_for(sim, spell_id));
    refusal::cast_is_ready(sim, spell_id, target)
}

/// Keep the cast until its cooldown is over if that is soon, or refuse it. VERIFIED: the cast checks
/// of Retail and Mists consider the queue window (clean room answer 147, item 1). INFERRED: one cast
/// waits, the last one, and it sends its events when it starts.
fn queue_or_refuse_cast(
    state: &mut LuaState,
    spell_id: u32,
    recipient: Option<&TargetInfo>,
) -> LuaResult<()> {
    let can_wait = {
        let sim = borrow_state(state)?;
        let target = recipient.or_else(|| current_target_for(&sim, spell_id));
        refusal::cast_can_wait(&sim, spell_id, target)
    };
    if !can_wait {
        return refuse_cast(state, spell_id, "UNIT_SPELLCAST_FAILED");
    }
    borrow_state_mut(state)?.queued_cast = Some((spell_id, recipient.cloned()));
    Ok(())
}

/// Start the queued cast when its cooldown is over.
pub(crate) fn run_queued_cast(state: &mut LuaState) -> LuaResult<()> {
    let is_due = {
        let sim = borrow_state(state)?;
        !spell_cast_in_progress(&sim)
            && sim
                .queued_cast
                .as_ref()
                .is_some_and(|(spell_id, _)| refusal::remaining_cooldown(&sim, *spell_id) <= 0.0)
    };
    if !is_due {
        return Ok(());
    }
    let queued = borrow_state_mut(state)?.queued_cast.take();
    let Some((spell_id, recipient)) = queued else {
        return Ok(());
    };
    execute_spell(state, spell_id, recipient.as_ref())
}

/// `SpellCancelQueuedSpell()`, for the `/cancelqueuedspell` command.
#[cfg(not(feature = "client-wrath"))]
fn spell_cancel_queued_spell(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.queued_cast = None;
    Ok(0)
}

/// A channel does not count: a new cast ends it. The Auto Attack marker is not a spell.
fn spell_cast_in_progress(sim: &SimState) -> bool {
    let now = sim.clock_elapsed().as_secs_f64();
    sim.casting
        .as_ref()
        .is_some_and(|cast| cast.spell_id != 0 && now < cast.end_time())
}

/// A local refusal sends no SENT. VERIFIED (clean room answer 119): a spell in progress gives
/// FAILED_QUIET, an ordinary failure FAILED. INFERRED: the event has the ID of the refused attempt.
fn refuse_cast(state: &mut LuaState, spell_id: u32, event: &str) -> LuaResult<()> {
    let cast_id = reserve_cast_id(state)?;
    crate::lua_api::spellcast_events::fire_player_cast_event(state, event, cast_id, spell_id);
    Ok(())
}

fn execute_instant_spell(
    state: &mut LuaState,
    cast_id: u32,
    spell_id: u32,
    recipient: Option<&TargetInfo>,
) -> LuaResult<()> {
    crate::logging::eprintln_elapsed(&format!("[spellcast] INSTANT spell_id={spell_id}"));
    // INFERRED: before the channel, as after a cast time (clean room request 106, item 6).
    crate::lua_api::spellcast_events::fire_player_cast_event(
        state,
        "UNIT_SPELLCAST_SUCCEEDED",
        cast_id,
        spell_id,
    );
    start_spell_channel(state, spell_id)?;
    start_instant_spell_cooldowns(state, spell_id)?;
    super::real::shapeshift::cast_form_spell(state, spell_id)?;
    dispatch_instant_spell_effect(state, spell_id, recipient.map(|unit| unit.guid.as_str()))
}

/// Reserve the ID that all events of the cast carry, and publish the request to the server.
fn send_cast(
    state: &mut LuaState,
    spell_id: u32,
    recipient: Option<&TargetInfo>,
) -> LuaResult<u32> {
    let cast_id = reserve_cast_id(state)?;
    let target_name = match recipient {
        Some(unit) => Some(unit.name.clone()),
        None => current_target_for(&*borrow_state(state)?, spell_id).map(|unit| unit.name.clone()),
    };
    crate::lua_api::spellcast_events::fire_player_cast_sent(
        state,
        cast_id,
        spell_id,
        target_name.as_deref(),
    );
    Ok(cast_id)
}

/// The current target if it is a valid target of the spell. UNKNOWN: the native SENT name for a
/// helpful spell that falls back to the player.
fn current_target_for(sim: &SimState, spell_id: u32) -> Option<&TargetInfo> {
    let wants_enemy = match game_data::spell_target_type(spell_id) {
        SpellTargetType::Harmful => true,
        SpellTargetType::Helpful => false,
        SpellTargetType::SelfOnly => return None,
    };
    sim.current_target
        .as_ref()
        .filter(|unit| unit.is_enemy == wants_enemy)
}

fn open_spell_profession(state: &mut LuaState, spell_id: u32, skill_line: i32) -> LuaResult<()> {
    crate::logging::eprintln_elapsed(&format!(
        "[spellcast] REDIRECT spell_id={spell_id} profession_skill_line={skill_line}"
    ));
    super::missing_surface::professions::open_trade_skill_for_skill_line(state, skill_line)?;
    Ok(())
}

fn start_timed_spell_cast(
    state: &mut LuaState,
    cast_id: u32,
    spell_id: u32,
    recipient: Option<&TargetInfo>,
) -> LuaResult<bool> {
    let cast_time_ms = crate::spell_cast_times::cast_time_ms(spell_id);
    if cast_time_ms <= 0 {
        return Ok(false);
    }

    let spell_name = spell_name(spell_id);
    let mut cast = timed_cast_payload(spell_id, &spell_name, cast_time_ms, recipient);
    cast.cast_id = cast_id;
    let mut notice = CooldownNotice::default();
    notice.start_global_cooldown(&mut *borrow_state_mut(state)?, spell_id);
    let Some(cast_id) = publish_cast(state, cast) else {
        return Ok(false);
    };
    crate::logging::eprintln_elapsed(&format!(
        "[spellcast] START spell_id={spell_id} name={spell_name} duration_ms={cast_time_ms}"
    ));
    crate::lua_api::spellcast_events::fire_player_cast_start(state, cast_id, spell_id);
    notice.publish(state);
    Ok(true)
}

/// Start the channel of a spell that has one: at once, or after its cast time.
pub(crate) fn start_spell_channel(state: &mut LuaState, spell_id: u32) -> LuaResult<()> {
    let Some(millis) = crate::spell_channel_times::channel_time_ms(spell_id) else {
        return Ok(());
    };
    let duration = f64::from(millis) / 1000.0;
    let mut channel = cast_payload(
        spell_id,
        &spell_name(spell_id),
        &spell_icon(spell_id),
        duration,
    );
    channel.start_time = borrow_state(state)?.clock_elapsed().as_secs_f64();
    crate::lua_api::channeling::replace(state, channel)
}

fn timed_cast_payload(
    spell_id: u32,
    name: &str,
    millis: i32,
    recipient: Option<&TargetInfo>,
) -> CastingState {
    let mut cast = cast_payload(
        spell_id,
        name,
        &spell_icon(spell_id),
        f64::from(millis) / 1000.0,
    );
    cast.target = recipient.map(|unit| CastTargetSnapshot {
        guid: unit.guid.clone(),
        name: unit.name.clone(),
        is_player: unit.is_player,
    });
    cast
}

fn dispatch_instant_spell_effect(
    state: &mut LuaState,
    spell_id: u32,
    recipient: Option<&str>,
) -> LuaResult<()> {
    let Some(app_data) = state.app_data::<WowLuaAppData>().cloned() else {
        return Ok(());
    };
    match game_data::apply_spell_to_state(&app_data.sim_state, spell_id, recipient) {
        Some(SpellEffectResult::UnitHealthChanged(unit_id)) => {
            let unit = create_string(state, &unit_id);
            fire_named_event_state(state, "UNIT_HEALTH", &[unit]);
        }
        #[cfg(not(modern_retail_api))]
        Some(SpellEffectResult::TrackingChanged) => {
            let event = crate::c_api::classic_tracking::UPDATE_EVENT;
            fire_named_event_state(state, event, &[]);
        }
        None => {}
    }
    Ok(())
}

fn read_action_slot(state: &mut LuaState, button: Val) -> Option<u32> {
    if let Val::Num(n) = table_get(state, button, "action") {
        return Some(n as u32);
    }
    let id = extract_frame_id(state, button)?;
    let sim = borrow_state(state).ok()?;
    match sim.widgets.get(id)?.attributes.get("action")? {
        AttributeValue::Number(n) => Some(*n as u32),
        _ => None,
    }
}

fn lookup_method(state: &mut LuaState, button: Val, name: &str) -> Val {
    let key = create_string(state, name);
    state.gettable(button, key).unwrap_or(Val::Nil)
}

fn current_button_state(state: &mut LuaState, button: Val) -> Option<String> {
    let getter = lookup_method(state, button, "GetButtonState");
    if !matches!(getter, Val::Function(_)) {
        return None;
    }
    let result = call_function_state(state, getter, &[button]).ok()?;
    let Val::Str(str_ref) = result else {
        return None;
    };
    let bytes = state.gc.string_arena.get(str_ref)?.data().to_vec();
    String::from_utf8(bytes).ok()
}

fn set_button_state(state: &mut LuaState, button: Val, target: &str) {
    let setter = lookup_method(state, button, "SetButtonState");
    if !matches!(setter, Val::Function(_)) {
        return;
    }
    let target_val = create_string(state, target);
    let _ = call_function_state(state, setter, &[button, target_val]);
}

fn dispatch_action_for_button(state: &mut LuaState, button: Val) -> LuaResult<bool> {
    let Some(slot) = read_action_slot(state, button) else {
        return Ok(false);
    };
    dispatch_action_slot(state, slot, None, None)
}

fn dispatch_action_slot(
    state: &mut LuaState,
    slot: u32,
    unit: Option<&str>,
    mouse_button: Option<String>,
) -> LuaResult<bool> {
    if dispatch_placed_macro(state, slot, mouse_button)? {
        return Ok(true);
    }
    dispatch_nonmacro_action_slot(state, slot, unit)
}

// INFERRED (R88h234 on Retail, all clients): use the existing macro-body executor. The tooltip is independent.
fn dispatch_placed_macro(
    state: &mut LuaState,
    slot: u32,
    mouse_button: Option<String>,
) -> LuaResult<bool> {
    let body = {
        let sim = borrow_state(state)?;
        crate::c_api::action_macros::macro_at_action_slot(&sim, slot)
            .map(|entry| entry.body.clone())
    };
    let Some(body) = body else {
        return Ok(false);
    };
    super::spell_macro_verbs::execute_macro_text(state, &body, mouse_button)?;
    Ok(true)
}

fn dispatch_nonmacro_action_slot(
    state: &mut LuaState,
    slot: u32,
    unit: Option<&str>,
) -> LuaResult<bool> {
    use crate::lua_api::state_types::CollectionAction;
    let (collection, spell_id) = {
        let sim = borrow_state(state)?;
        (
            sim.action_collections.get(&slot).cloned(),
            sim.action_bars.get(&slot).copied(),
        )
    };
    match collection {
        #[cfg(feature = "retail-12-1-5")]
        Some(CollectionAction::BattlePet(guid)) => {
            return crate::c_api::c_pet_journal::activate_owned_pet(state, guid);
        }
        Some(CollectionAction::EquipmentSet(id)) => {
            return crate::c_api::item_spell::use_equipment_set_by_id(state, id);
        }
        Some(CollectionAction::Mount { mount_id, .. }) => {
            // INFERRED R88h226: action identity is the journal mount ID.
            return crate::lua_api::globals::font_strings_collection::mount_journal::summon_mount_by_id(state, mount_id);
        }
        _ => {}
    }
    let Some(spell_id) = spell_id else {
        return Ok(false);
    };
    if may_cast(&*borrow_state(state)?, spell_id) {
        cancel_or_cast_spell(state, spell_id, unit)?;
    }
    Ok(true)
}

fn lookup_bar_button(state: &mut LuaState, bar_name: &str, id: u32) -> Val {
    let bar = LuaApiMut::get_global_val(state, bar_name);
    let buttons = table_get(state, bar, "actionButtons");
    let Val::Table(buttons_ref) = buttons else {
        return Val::Nil;
    };
    integer_table_entry(state, buttons_ref, id as i64)
}

fn integer_table_entry(
    state: &LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<Table>,
    key: i64,
) -> Val {
    state
        .gc
        .tables
        .get(table_ref)
        .map(|t| t.get_int(key))
        .unwrap_or(Val::Nil)
}

/// `CastSpellByID(spellId [, unit [, tryToggleSpell]])` — set `SimState.casting` to the spell.
/// See [`may_cast`]. Only a true third argument of Retail can cancel an active spell; Mists always
/// casts (VERIFIED, clean room answer 305). INFERRED: PTR and Forever do as Retail, the others as
/// Mists.
pub(crate) fn cast_spell_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let Some(spell_id) = stack_u32(state, 1) else {
        return Ok(0);
    };
    let unit = Option::<String>::from_stack(state, 2)?;
    if !may_cast(&*borrow_state(state)?, spell_id) {
        return Ok(0);
    }
    let can_cancel = crate::client_profile::ACTIVE.shares_retail_12_api()
        && matches!(stack_val(state, 3), Val::Bool(true));
    if can_cancel {
        cancel_or_cast_spell(state, spell_id, unit.as_deref())?;
    } else {
        execute_spell_on_optional_unit(state, spell_id, unit.as_deref())?;
    }
    Ok(0)
}

/// `CastSpell(spellId [, unit])` or `CastSpell(slot, bookType)` — legacy entry. INFERRED: a slot
/// of the book cancels an active spell, as an action button does.
fn cast_spell(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(feature = "client-wrath")]
    {
        let spell = super::real::wrath_spell_slots::spell_id_argument(state, "CastSpell")?;
        if let Some(spell_id) = spell {
            cancel_or_cast_spell(state, spell_id, None)?;
        }
        Ok(0)
    }
    #[cfg(not(feature = "client-wrath"))]
    cast_modern_spell(state)
}

#[cfg(not(feature = "client-wrath"))]
fn cast_modern_spell(state: &mut LuaState) -> LuaResult<u32> {
    let Some(first_arg) = stack_u32(state, 1) else {
        return Ok(0);
    };

    if super::real::pet_spell_book::is_pet_book(state, 2) {
        return super::real::pet_spell_book::cast_from_book(state);
    }
    if let Some(book_type) = Option::<String>::from_stack(state, 2)?
        && is_spellbook_book_type(&book_type)
    {
        if let Some(spell_id) = spell_id_for_spellbook_slot(state, first_arg) {
            cancel_or_cast_spell(state, spell_id, None)?;
        }
        return Ok(0);
    }

    let unit = Option::<String>::from_stack(state, 2)?;
    execute_spell_on_optional_unit(state, first_arg, unit.as_deref())?;
    Ok(0)
}

#[cfg(not(feature = "client-wrath"))]
pub(super) fn is_spellbook_book_type(book_type: &str) -> bool {
    matches!(book_type, "spell" | "professions")
}

#[cfg(not(feature = "client-wrath"))]
pub(super) fn spell_id_for_spellbook_slot(state: &LuaState, slot: u32) -> Option<u32> {
    #[cfg(any(feature = "client-era", feature = "client-anniversary"))]
    return super::real::classic_spellbook::spell_in_slot(state, slot);
    #[cfg(not(any(feature = "client-era", feature = "client-anniversary")))]
    catalogue_spell_in_slot(state, slot)
}

#[cfg(not(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wrath"
)))]
fn catalogue_spell_in_slot(state: &LuaState, slot: u32) -> Option<u32> {
    let slot = i32::try_from(slot).ok()?;
    spellbook_data::player_slot(state, slot).map(|(_, entry, _)| entry.spell_id)
}

/// The spell that `CastSpellByName` casts. VERIFIED (Retail, answer 248 section 4): the lookup of
/// the macros, so only a known spell, also of a mount. INFERRED: PTR does the same, and the other
/// clients find a known mount too.
fn castable_spell_by_name(state: &LuaState, name: &str) -> Option<u32> {
    #[cfg(feature = "retail-12-1-5")]
    return known_macro_spell(state, name);
    #[cfg(not(feature = "retail-12-1-5"))]
    resolve_spell_id_by_name(state, name)
        .or_else(|| find_mount_spell(&*borrow_state(state).ok()?, name))
}

/// `CastSpellByName(name [, unit])` — set `SimState.casting` to the named spell. A name without
/// a spell casts nothing; on Classic also a name or rank that the player does not know (clean
/// room request 105). The name of an active spell cancels it, but `!Name` always casts (VERIFIED on
/// Mists and Retail, clean room answer 305).
pub(crate) fn cast_spell_by_name(state: &mut LuaState) -> LuaResult<u32> {
    let Some(name) = Option::<String>::from_stack(state, 1)? else {
        return Ok(0);
    };
    // VERIFIED (R88h174, Forever): CastSpellByName does not use the numeric
    // existence-query route for the original bare action string.
    if name.is_empty() || name.trim().parse::<f64>().is_ok() {
        return Ok(0);
    }
    let forced_name = name.strip_prefix('!');
    let Some(spell_id) = castable_spell_by_name(state, forced_name.unwrap_or(&name)) else {
        return Ok(0);
    };
    let unit = Option::<String>::from_stack(state, 2)?;
    if forced_name.is_some() {
        execute_spell_on_optional_unit(state, spell_id, unit.as_deref())?;
    } else {
        cancel_or_cast_spell(state, spell_id, unit.as_deref())?;
    }
    Ok(0)
}

/// `SpellTargetUnit(unit)` — consume the pending cast target when a cast
/// is in flight. Silent no-op otherwise, matching retail behaviour where
/// `SpellTargetUnit` is only meaningful for a pending spell.
fn spell_target_unit(state: &mut LuaState) -> LuaResult<u32> {
    let Ok(st) = borrow_state_mut(state) else {
        return Ok(0);
    };
    if st.casting.is_none() {
        return Ok(0);
    }
    drop(st);
    let _ = Option::<String>::from_stack(state, 1);
    Ok(0)
}

/// `SpellIsTargeting()` — targeting cursor is not modeled yet.
fn spell_is_targeting(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

/// On the Classic clients the Auto Attack marker is not a cast. INFERRED: native auto
/// attack has no cast bar and `/stopcasting` does not end it.
pub(crate) fn can_stop_casting(cast: &CastingState) -> bool {
    crate::client_profile::ACTIVE.shares_retail_12_api() || cast.spell_id != 0
}

/// `SpellStopCasting()` — cancel the active cast or channel.
fn spell_stop_casting(state: &mut LuaState) -> LuaResult<u32> {
    let cast = borrow_state_mut(state)?
        .casting
        .take_if(|cast| can_stop_casting(cast));
    if let Some(cast) = &cast {
        crate::lua_api::spellcast_events::fire_player_cast_canceled(
            state,
            cast.cast_id,
            cast.spell_id,
        )?;
    }
    // INFERRED on the Classic clients: the native client waits for the server before it sends
    // CHANNEL_STOP. The simulator has no server delay, so the channel ends here.
    let stopped = cast.is_some() || crate::lua_api::channeling::stop(state, false)?;
    state.push(Val::Bool(stopped));
    Ok(1)
}

/// `SpellCanTargetItem()` — item-targeting cursor is not modeled yet.
fn spell_can_target_item(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

/// `SpellCanTargetItemID()` — item-targeting cursor is not modeled yet.
fn spell_can_target_item_id(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

/// Pet move-to has its own pending state, although Back/Escape use this verb
/// to cancel targeting. Other profiles preserve their existing empty return.
fn spell_stop_targeting(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    crate::c_api::target_spell::clear_pending(state)?;
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
        let stopped = crate::c_api::pet_orders::cancel_move_to(state)?;
        state.push(Val::Bool(stopped));
        return Ok(1);
    }
    Ok(0)
}

fn use_action(state: &mut LuaState) -> LuaResult<u32> {
    let Some(slot) = stack_u32(state, 1) else {
        crate::logging::eprintln_elapsed("[spellcast] UseAction ignored reason=missing_slot");
        return Ok(0);
    };
    let unit = super::real::macro_mutations::stack_string(state, 2);
    let mouse_button = super::real::macro_mutations::stack_string(state, 3);
    dispatch_action_slot(state, slot, unit.as_deref(), mouse_button)?;
    Ok(0)
}

/// `TryUseActionButton(button, checkingFromDown)` — fire the bound action when
/// `checkingFromDown` is truthy. Returns true if the slot resolved to a known
/// spell and the cast pipeline was invoked.
fn try_use_action_button(state: &mut LuaState) -> LuaResult<u32> {
    let button = stack_val(state, 1);
    let checking_from_down = matches!(stack_val(state, 2), Val::Bool(true));
    let used = if checking_from_down {
        dispatch_action_for_button(state, button)?
    } else {
        false
    };
    state.push(Val::Bool(used));
    Ok(1)
}

fn press_button_and_fire(state: &mut LuaState, button: Val) -> LuaResult<()> {
    if matches!(button, Val::Nil) {
        return Ok(());
    }
    let was_normal = current_button_state(state, button).as_deref() == Some(BUTTON_STATE_NORMAL);
    if was_normal {
        set_button_state(state, button, BUTTON_STATE_PUSHED);
    }
    let _ = dispatch_action_for_button(state, button)?;
    Ok(())
}

fn release_button_if_pushed(state: &mut LuaState, button: Val) -> LuaResult<()> {
    if matches!(button, Val::Nil) {
        return Ok(());
    }
    let was_pushed = current_button_state(state, button).as_deref() == Some(BUTTON_STATE_PUSHED);
    if !was_pushed {
        return Ok(());
    }
    set_button_state(state, button, BUTTON_STATE_NORMAL);
    Ok(())
}

fn action_button_down(state: &mut LuaState) -> LuaResult<u32> {
    let Some(id) = stack_u32(state, 1) else {
        return Ok(0);
    };
    let button = LuaApiMut::get_global_val(state, &format!("ActionButton{id}"));
    press_button_and_fire(state, button)?;
    Ok(0)
}

fn action_button_up(state: &mut LuaState) -> LuaResult<u32> {
    let Some(id) = stack_u32(state, 1) else {
        return Ok(0);
    };
    let button = LuaApiMut::get_global_val(state, &format!("ActionButton{id}"));
    release_button_if_pushed(state, button)?;
    Ok(0)
}

fn multi_bar_button_from_stack(state: &mut LuaState) -> LuaResult<Option<Val>> {
    let Some(bar_name) = Option::<String>::from_stack(state, 1)? else {
        return Ok(None);
    };
    let Some(id) = stack_u32(state, 2) else {
        return Ok(None);
    };
    Ok(Some(lookup_bar_button(state, &bar_name, id)))
}

fn multi_action_button_down(state: &mut LuaState) -> LuaResult<u32> {
    let Some(button) = multi_bar_button_from_stack(state)? else {
        return Ok(0);
    };
    press_button_and_fire(state, button)?;
    Ok(0)
}

fn multi_action_button_up(state: &mut LuaState) -> LuaResult<u32> {
    let Some(button) = multi_bar_button_from_stack(state)? else {
        return Ok(0);
    };
    release_button_if_pushed(state, button)?;
    Ok(0)
}

fn extra_action_button_key(state: &mut LuaState) -> LuaResult<u32> {
    let Some(id) = stack_u32(state, 1) else {
        return Ok(0);
    };
    let is_down = matches!(stack_val(state, 2), Val::Bool(true));
    let button = LuaApiMut::get_global_val(state, &format!("ExtraActionButton{id}"));
    if is_down {
        press_button_and_fire(state, button)?;
    } else {
        release_button_if_pushed(state, button)?;
    }
    Ok(0)
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    register_attack_commands(lua)?;
    LuaApiMut::register_function(lua, "CastSpell", cast_spell)?;
    LuaApiMut::register_function(lua, "CastSpellByID", cast_spell_by_id)?;
    LuaApiMut::register_function(lua, "CastSpellByName", cast_spell_by_name)?;
    LuaApiMut::register_function(lua, "UseAction", use_action)?;
    LuaApiMut::register_function(lua, "ActionButtonDown", action_button_down)?;
    LuaApiMut::register_function(lua, "ActionButtonUp", action_button_up)?;
    LuaApiMut::register_function(lua, "MultiActionButtonDown", multi_action_button_down)?;
    LuaApiMut::register_function(lua, "MultiActionButtonUp", multi_action_button_up)?;
    LuaApiMut::register_function(lua, "ExtraActionButtonKey", extra_action_button_key)?;
    LuaApiMut::register_function(lua, "TryUseActionButton", try_use_action_button)?;
    LuaApiMut::register_function(lua, "SpellTargetUnit", spell_target_unit)?;
    LuaApiMut::register_function(lua, "SpellIsTargeting", spell_is_targeting)?;
    register_spell_target_queries(lua)?;
    LuaApiMut::register_function(lua, "SpellCanTargetItem", spell_can_target_item)?;
    LuaApiMut::register_function(lua, "SpellCanTargetItemID", spell_can_target_item_id)?;
    LuaApiMut::register_function(lua, "SpellStopCasting", spell_stop_casting)?;
    #[cfg(not(feature = "client-wrath"))]
    LuaApiMut::register_function(lua, "SpellCancelQueuedSpell", spell_cancel_queued_spell)?;
    LuaApiMut::register_function(lua, "SpellStopTargeting", spell_stop_targeting)?;
    Ok(())
}

fn register_attack_commands(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "AttackTarget", attack_target)?;
    LuaApiMut::register_function(lua, "StopAttack", stop_attack)?;
    // Wrath callers: FrameXML/ChatFrame.lua:1019 and Bindings.xml:590.
    if has_mainline_combat_commands() || cfg!(feature = "client-wrath") {
        LuaApiMut::register_function(lua, "StartAttack", start_attack)?;
    }
    Ok(())
}

fn register_spell_target_queries(lua: &mut rilua::Lua) -> crate::Result<()> {
    if has_mainline_combat_commands() {
        LuaApiMut::register_function(
            lua,
            "SpellCanTargetQuest",
            crate::lua_api::globals::real::quest_spell_target::can_target_quest,
        )?;
    }
    Ok(())
}

fn has_mainline_combat_commands() -> bool {
    use crate::client_profile::ACTIVE;
    ACTIVE.shares_retail_12_api()
}
