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
//! - `SpellTargetUnit(unit)`, `SpellCanTargetUnit(unit)`, `SpellIsTargeting()`,
//!   `SpellStopTargeting()` — the cast that waits for a unit (`targeting_cursor`)
//! - `SpellStopCasting()`     — clears the active cast marker and reports
//!   whether anything was interrupted
//! - `SpellCancelQueuedSpell()` — drops the cast that waits for its cooldown or the running cast
//! - `SpellCanTargetItem()`, `SpellCanTargetItemID()` — whether the waiting cast takes an item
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

#[cfg(not(collections_api))]
use crate::c_api::action_macros::find_mount_spell;
use crate::c_api::action_spell_range::default_unit;
use crate::c_api::action_usability::{may_cast_by_id, may_cast_from_slot};
use crate::c_api::c_spell::auto_repeat;
use crate::c_api::item_spell::item_cast::cooldown_error;
use crate::c_api::mount_summon;
use crate::c_api::spell_overrides::replacement;
use crate::lua_api::SimState;
use crate::lua_api::env::WowLuaAppData;
use crate::lua_api::frame::methods::text_attribute_event::unit_event::is_unit_token;
use crate::lua_api::frame::methods::widgets::update_health_bars;
use crate::lua_api::game_data::{
    self, CastItem, CastRequest, CastTargetSnapshot, CastingState, QueuedCast, SpellEffectResult,
    SpellTargetType, WithoutRecipient,
};
use crate::lua_api::globals::real::shapeshift::leave_form;
use crate::lua_api::globals::spellbook_data;
use crate::lua_api::globals::state_backed_queries::{
    dispatch_formatted_game_error, dispatch_named_game_error,
};
use crate::lua_api::globals::targeting_verbs::unit_record;
use crate::lua_api::globals::unit_api::tokens_of_unit;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, call_function_state, create_string, extract_frame_id,
    table_get, val_to_string,
};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::FormRefusal;
use crate::lua_bridge::{FromStack, stack_val};
use crate::peaceful_spells::is_peaceful_spell;
use crate::widget::AttributeValue;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaApiMut, LuaResult, Val};
use sim_input::TargetInfo;
use std::borrow::Cow;

#[cfg(not(feature = "client-wrath"))]
pub(crate) mod pet_cast;
pub(crate) mod recovery;
mod refusal;
pub(crate) mod targeting_cursor;

use recovery::CooldownNotice;
use targeting_cursor::TargetCheck;

const BUTTON_STATE_PUSHED: &str = "PUSHED";
const BUTTON_STATE_NORMAL: &str = "NORMAL";

const AUTO_ATTACK_NAME: &str = "Auto Attack";
const DEFAULT_ICON: &str = "Interface/Icons/INV_Misc_QuestionMark";

fn spell_name(spell_id: u32) -> String {
    crate::spell_lookup::get_spell_name(spell_id)
        .filter(|name| !name.is_empty())
        .map_or_else(|| format!("Spell {spell_id}"), str::to_string)
}

fn spell_icon(spell_id: u32) -> String {
    crate::spell_lookup::get_spell_icon(spell_id)
        .and_then(crate::manifest_interface_data::get_texture_path)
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

pub(crate) fn reserve_cast_id(state: &LuaState) -> LuaResult<u32> {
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
        item: None,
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

/// The spell that a macro names: only a spell that the player knows (clean room answers 241
/// section 4 and 243 section 4), also of a collected mount (answer 248). One leading `!` is not
/// part of the name.
pub(crate) fn known_macro_spell(state: &LuaState, text: &str) -> Option<u32> {
    #[cfg(modern_retail_api)]
    return crate::c_api::action_macros::find_known_spell(state, text);
    #[cfg(not(modern_retail_api))]
    castable_spell_by_name(state, text.strip_prefix('!').unwrap_or(text))
}

/// The known spell of `Name` or `Name(subtext)`.
#[cfg(not(modern_retail_api))]
fn known_spell_by_name(state: &LuaState, name: &str) -> Option<u32> {
    #[cfg(feature = "client-wrath")]
    return super::real::wrath_spell_slots::spell_id_for_text(state, name);
    #[cfg(classic_client_api)]
    return super::real::known_spell_names::known_spell_for_text(state, name);
}

/// The spell queries by name: the player's book, then the pet book. With spell ranks, a name
/// gives the highest known rank and `Name(Rank N)` gives that rank if it is known. Retail,
/// PTR and Forever use the lookup of the macros (VERIFIED, answers 285 part 4 and 363).
pub(crate) fn known_rank_by_name(state: &LuaState, name: &str) -> Option<u32> {
    #[cfg(modern_retail_api)]
    return known_macro_spell(state, name);
    #[cfg(not(modern_retail_api))]
    known_spell_by_name(state, name).or_else(|| pet_spell_by_name(state, name))
}

/// A cast does not read the pet book, because the player does not cast a pet spell. On Wrath
/// the slot records of [`known_spell_by_name`] hold the pet book.
#[cfg(not(modern_retail_api))]
fn pet_spell_by_name(state: &LuaState, name: &str) -> Option<u32> {
    #[cfg(classic_client_api)]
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

/// A `FUTURESPELL` is not castable, neither by slot nor by ID.
fn is_future_spell(sim: &SimState, spell_id: u32) -> bool {
    spellbook_data::is_future_spell(spellbook_data::player_catalogue(sim), spell_id)
}

fn spell_is_blocked(sim: &SimState, spell_id: u32) -> bool {
    is_future_spell(sim, spell_id) || sim.blocking_form(spell_id).is_some()
}

/// VERIFIED on Retail, PTR, Forever and Mists (clean room answer 500, 3): the form that the spell does not fit
/// ends after the checks of the range, the cooldown, the power and the movement, so a refused cast keeps it.
fn leave_unfit_form(state: &mut LuaState, spell_id: u32) -> LuaResult<()> {
    let leaves_form = borrow_state(state)?.leaves_form_for(spell_id);
    if leaves_form {
        leave_form(state)?;
    }
    Ok(())
}

fn refuse_blocked_cast(state: &mut LuaState, spell_id: u32) -> LuaResult<bool> {
    if !spell_is_blocked(&*borrow_state(state)?, spell_id) {
        return Ok(false);
    }
    crate::logging::eprintln_elapsed(&format!("[spellcast] BLOCKED spell_id={spell_id}"));
    report_form_refusal(state, spell_id)?;
    refuse_cast(state, spell_id, "UNIT_SPELLCAST_FAILED")?;
    Ok(true)
}

/// Refuse a cast without a fitting unit. One that needs the targeting cursor goes on.
fn refuse_target(state: &mut LuaState, spell_id: u32, target: TargetCheck) -> LuaResult<bool> {
    if matches!(target, TargetCheck::Fits | TargetCheck::NeedsCursor) {
        return Ok(false);
    }
    crate::logging::eprintln_elapsed(&format!("[spellcast] BLOCKED spell_id={spell_id}"));
    targeting_cursor::report_target_error(state, target)?;
    refuse_cast(state, spell_id, "UNIT_SPELLCAST_FAILED")?;
    Ok(true)
}

fn start_instant_spell_cooldowns(state: &mut LuaState, request: &CastRequest) -> LuaResult<()> {
    let mut notice = CooldownNotice::default();
    {
        let mut sim = borrow_state_mut(state)?;
        notice.start_global_cooldown(&mut sim, request);
        notice.finish_cast(&mut sim, request.spell_id, request.item.as_ref());
    }
    notice.publish(state);
    Ok(())
}

pub(crate) fn execute_spell_on_unit(
    state: &mut LuaState,
    spell_id: u32,
    token: &str,
) -> LuaResult<()> {
    execute_on_unit(state, CastRequest::of_spell(spell_id), token)
}

/// Cast on the unit of the token that the caller gave, not on the current target. A token without a
/// unit fails, `none` gives no unit, and a text that is no token casts nothing (clean room answer 333,
/// B4; the last is INFERRED). A spell with an empty target mask is sent without a unit (VERIFIED on
/// Retail, PTR, Forever and Mists, answer 331, A3; INFERRED on the other clients).
fn execute_on_unit(state: &mut LuaState, mut request: CastRequest, token: &str) -> LuaResult<()> {
    let spell_id = request.spell_id;
    if !game_data::spell_names_unit(spell_id) {
        return execute_spell(state, &request);
    }
    let token = super::unit_misc::normalize_unit_token(token);
    request.recipient = named_recipient(state, spell_id, &token)?;
    if request.recipient.is_none() {
        if !targeting_cursor::HAS_CURSOR {
            return refuse_cast(state, spell_id, "UNIT_SPELLCAST_FAILED");
        }
        request.without_recipient = match &*token {
            "none" => WithoutRecipient::IgnoresTarget,
            text if is_unit_token(text) => WithoutRecipient::Fails,
            _ => return Ok(()),
        };
    }
    execute_spell(state, &request)
}

/// Cast on the unit of [`selected_unit`]. Without one, the cast core decides between an error and the
/// targeting cursor.
fn execute_on_selected_unit(state: &mut LuaState, mut request: CastRequest) -> LuaResult<()> {
    let spell_id = request.spell_id;
    if let Some(unit) = selected_unit(state, spell_id)?
        && game_data::spell_names_unit(spell_id)
    {
        request.recipient = named_recipient(state, spell_id, unit)?;
    }
    execute_spell(state, &request)
}

/// The unit of the token for a cast of the spell, with its name.
fn named_recipient(
    state: &mut LuaState,
    spell_id: u32,
    token: &str,
) -> LuaResult<Option<TargetInfo>> {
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
        return Ok(None);
    };
    if let Some(name) = super::group_queries::unit_name_for(state, &token)? {
        target.name = name;
    }
    Ok(Some(target))
}

/// Cast a spell on an item that the caller holds, such as the pending item of a forge.
#[cfg(modern_retail_api)]
pub(crate) fn execute_spell_on_held_item(state: &mut LuaState, spell_id: u32) -> LuaResult<()> {
    let request = CastRequest {
        without_recipient: WithoutRecipient::HasItem,
        ..CastRequest::of_spell(spell_id)
    };
    execute_spell(state, &request)
}

/// The cast core, below the entries that cancel an active spell. INFERRED: a cast by name, by ID and
/// from the book casts the replacing spell, as an action slot does.
pub(crate) fn execute_spell_on_optional_unit(
    state: &mut LuaState,
    spell_id: u32,
    unit: Option<&str>,
) -> LuaResult<()> {
    let spell_id = replacement(&*borrow_state(state)?, spell_id);
    execute_on_optional_unit(state, CastRequest::of_spell(spell_id), unit)
}

/// Cast on the unit, or on the one of [`selected_unit`].
fn execute_on_optional_unit(
    state: &mut LuaState,
    request: CastRequest,
    unit: Option<&str>,
) -> LuaResult<()> {
    match unit {
        Some(unit) if !unit.is_empty() => execute_on_unit(state, request, unit),
        _ => execute_on_selected_unit(state, request),
    }
}

/// The unit of a cast without a named unit (clean room answer 328, B): the player with the self-cast
/// key, else the target. If the spell needs a friend and the target is none, `autoSelfCast` gives it to
/// the player. The order after the first unit is VERIFIED on Retail, Mists, PTR and Forever. The first
/// unit is VERIFIED for `UseAction` and `CastSpellByName` on Retail; INFERRED for them on the other
/// clients, for `CastSpellByID` and for items. INFERRED on Era and Anniversary. UNKNOWN on Wrath, where
/// the setting is not read.
/// `None`: the cast goes on without a selected unit.
fn selected_unit(state: &mut LuaState, spell_id: u32) -> LuaResult<Option<&'static str>> {
    let first = default_unit(state, spell_id)?;
    if first == "player" {
        return Ok(Some(first));
    }
    let reads_setting =
        crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath;
    if !reads_setting || !game_data::spell_needs_friend(spell_id) {
        return Ok(None);
    }
    let sim = borrow_state(state)?;
    // A friend that the spell does not accept keeps the cast, which then waits for another unit.
    let keeps_target = unit_record(&sim, "target")
        .is_some_and(|unit| !unit.is_enemy || game_data::spell_accepts(spell_id, &unit));
    let to_player = !keeps_target
        && sim.cvars.get_bool("autoSelfCast")
        && unit_record(&sim, "player")
            .is_some_and(|player| game_data::spell_accepts(spell_id, &player));
    Ok(Some(if to_player { "player" } else { "target" }))
}

/// The optional unit token of a use. A string or a number is a token; the other types, as the
/// `onSelf` flag of old callers, name no unit.
pub(crate) fn read_unit_argument(state: &LuaState, index: i32) -> Option<String> {
    match stack_val(state, index) {
        Val::Num(number) => Some(number.to_string()),
        value => val_to_string(state, value),
    }
}

/// Cast the use spell of an item. The player does not have to know the spell.
pub(crate) fn cast_item_spell(
    state: &mut LuaState,
    spell_id: u32,
    item: CastItem,
    unit: Option<&str>,
) -> LuaResult<()> {
    let request = CastRequest {
        item: Some(item),
        ..CastRequest::of_spell(spell_id)
    };
    execute_on_optional_unit(state, request, unit)
}

/// The player clicks or names a spell: cancel it if it is active, or else cast it.
pub(crate) fn cancel_or_cast_spell(
    state: &mut LuaState,
    spell_id: u32,
    unit: Option<&str>,
) -> LuaResult<()> {
    let shown = replacement(&*borrow_state(state)?, spell_id);
    if super::real::shapeshift::cancel_active_spell(state, shown)? {
        return Ok(());
    }
    execute_spell_on_optional_unit(state, shown, unit)
}

/// An ID that the client does not have casts nothing and sends no event (INFERRED). Each
/// spell of the client is cast with its own cast time.
fn execute_spell(state: &mut LuaState, request: &CastRequest) -> LuaResult<()> {
    let spell_id = request.spell_id;
    if let Some(skill_line_id) = spellbook_data::profession_skill_line_for_spell(spell_id) {
        return open_spell_profession(state, spell_id, skill_line_id);
    }
    if !crate::spell_lookup::spell_exists(spell_id) {
        return Ok(());
    }

    let ends_here = if targeting_cursor::HAS_CURSOR {
        ends_before_send(state, request)?
    } else {
        ends_before_send_on_wrath(state, request)?
    };
    if ends_here {
        return Ok(());
    }
    leave_unfit_form(state, spell_id)?;
    let cast_id = reserve_cast_id(state)?;
    send_cast(state, cast_id, request)?;
    receive_sent_cast(state, cast_id, request.clone())
}

/// Whether a running cast refuses the cast of a recipe.
#[cfg(any(feature = "client-wrath", classic_client_api))]
pub(crate) fn refuse_recipe_during_cast(state: &mut LuaState, spell_id: u32) -> LuaResult<bool> {
    let is_busy = spell_cast_in_progress(&*borrow_state(state)?);
    if is_busy {
        refuse_cast(state, spell_id, "UNIT_SPELLCAST_FAILED_QUIET")?;
    }
    Ok(is_busy)
}

/// Send the cast of a recipe. Returns whether its cast time runs now; without one it is complete.
#[cfg(any(feature = "client-wrath", classic_client_api))]
pub(crate) fn cast_recipe(state: &mut LuaState, cast_id: u32, spell_id: u32) -> LuaResult<bool> {
    let request = CastRequest {
        without_recipient: WithoutRecipient::IgnoresTarget,
        ..CastRequest::of_spell(spell_id)
    };
    send_cast(state, cast_id, &request)?;
    if start_timed_spell_cast(state, cast_id, &request)? {
        return Ok(true);
    }
    let event = "UNIT_SPELLCAST_SUCCEEDED";
    crate::lua_api::spellcast_events::fire_player_cast_event(state, event, cast_id, spell_id);
    Ok(false)
}

/// An auto repeat only starts here: its shots are not modelled. VERIFIED on Retail, PTR, Forever and
/// Mists (clean room answer 335, 1a): `START_AUTOREPEAT_SPELL` comes after the send. INFERRED: its global
/// cooldown starts after that.
fn run_sent_cast(state: &mut LuaState, cast_id: u32, request: &CastRequest) -> LuaResult<()> {
    if auto_repeat::can_repeat(request.spell_id) {
        auto_repeat::start_auto_repeat(state, request.spell_id)?;
        let mut notice = CooldownNotice::default();
        notice.start_global_cooldown(&mut *borrow_state_mut(state)?, request);
        notice.publish(state);
        return Ok(());
    }
    if start_timed_spell_cast(state, cast_id, request)? {
        return Ok(());
    }
    execute_instant_spell(state, cast_id, request)
}

/// Whether the cast is refused, queued or waits for a unit. The order is VERIFIED on Forever and Mists
/// (clean room answer 335, 1a) for the quiet end of the same spell, the end of the old cursor, the other
/// checks and the unit; on Retail and PTR only for the last three. INFERRED: the order of the other
/// checks, the place of the repeated item, and all of it on Era and Anniversary.
fn ends_before_send(state: &mut LuaState, request: &CastRequest) -> LuaResult<bool> {
    let spell_id = request.spell_id;
    let ends_quietly = {
        let sim = borrow_state(state)?;
        is_repeated_item_cast(&sim, request) || targeting_cursor::keeps_same_spell(&sim, request)
    };
    if ends_quietly {
        return Ok(true);
    }
    targeting_cursor::cancel(state)?;
    if refuse_blocked_cast(state, spell_id)?
        || refuse_unready(state, request)?
        || refuse_in_combat(state, spell_id)?
    {
        return Ok(true);
    }
    let target = targeting_cursor::check_target(&*borrow_state(state)?, request);
    if refuse_target(state, spell_id, target)? {
        return Ok(true);
    }
    if target == TargetCheck::NeedsCursor {
        targeting_cursor::start(state, request)?;
        return Ok(true);
    }
    refuse_during_long_cast(state, request)
}

/// The refusal of the server during another cast. The client itself sends the cast (VERIFIED on Forever
/// and Mists, clean room answer 335, 1b). INFERRED: the server does not send SENT for it.
fn refuse_during_long_cast(state: &mut LuaState, request: &CastRequest) -> LuaResult<bool> {
    let refused = running_cast_refuses(&*borrow_state(state)?, request);
    if refused {
        refuse_cast(state, request.spell_id, "UNIT_SPELLCAST_FAILED_QUIET")?;
    }
    Ok(refused)
}

/// INFERRED: an item does not wait for the running cast, as it does not wait for its cooldown.
fn running_cast_refuses(sim: &SimState, request: &CastRequest) -> bool {
    if starts_at_once(request.spell_id) {
        return false;
    }
    let remaining = refusal::remaining_cast(sim);
    remaining > 0.0 && (request.item.is_some() || !refusal::fits_queue(sim, remaining))
}

/// INFERRED: an auto repeat does not wait for a cast or a cooldown.
fn starts_at_once(spell_id: u32) -> bool {
    auto_repeat::can_repeat(spell_id)
}

/// The server part of a sent cast. INFERRED (clean room answer 335, 2): the server keeps it until its
/// cooldown and the running cast are over, and refuses it during a longer cast.
fn receive_sent_cast(state: &mut LuaState, cast_id: u32, request: CastRequest) -> LuaResult<()> {
    let (is_refused, waits) = {
        let sim = borrow_state(state)?;
        let cooldown = refusal::remaining_cooldown(&sim, &request);
        let is_busy = cooldown > 0.0 || spell_cast_in_progress(&sim);
        (
            running_cast_refuses(&sim, &request),
            is_busy && !starts_at_once(request.spell_id),
        )
    };
    if is_refused {
        let event = "UNIT_SPELLCAST_FAILED_QUIET";
        return fail_cast(state, cast_id, request.spell_id, event);
    }
    if waits {
        return queue_sent_cast(state, cast_id, request);
    }
    run_sent_cast(state, cast_id, &request)
}

/// Keep a sent cast with the unit that it has now. INFERRED: one cast waits, the last one.
fn queue_sent_cast(state: &mut LuaState, cast_id: u32, mut request: CastRequest) -> LuaResult<()> {
    drop_queued_cast(state)?;
    let unit = target_of(&*borrow_state(state)?, &request).map(Cow::into_owned);
    request.recipient = unit;
    borrow_state_mut(state)?.queued_cast = Some(QueuedCast {
        request,
        sent_id: Some(cast_id),
    });
    Ok(())
}

/// INFERRED: a sent cast that leaves the queue ends with FAILED_QUIET. The stock `/castsequence` waits
/// for an end event of each sent cast.
fn drop_queued_cast(state: &mut LuaState) -> LuaResult<()> {
    let dropped = borrow_state_mut(state)?.queued_cast.take();
    let Some(QueuedCast {
        request,
        sent_id: Some(cast_id),
    }) = dropped
    else {
        return Ok(());
    };
    fail_cast(
        state,
        cast_id,
        request.spell_id,
        "UNIT_SPELLCAST_FAILED_QUIET",
    )
}

/// The order of the checks on Wrath is UNKNOWN: the unit comes before the running cast.
fn ends_before_send_on_wrath(state: &mut LuaState, request: &CastRequest) -> LuaResult<bool> {
    let spell_id = request.spell_id;
    let target = targeting_cursor::check_target(&*borrow_state(state)?, request);
    Ok(refuse_blocked_cast(state, spell_id)?
        || refuse_target(state, spell_id, target)?
        || refuse_in_combat(state, spell_id)?
        || refuse_during_cast(state, request)?
        || refuse_unready(state, request)?
        || queue_unsent_cast(state, request)?)
}

fn refuse_during_cast(state: &mut LuaState, request: &CastRequest) -> LuaResult<bool> {
    if is_repeated_item_cast(&*borrow_state(state)?, request) {
        return Ok(true);
    }
    // UNKNOWN: native can also queue the cast (clean room answer 119, item 1). INFERRED: the player
    // sees "Another action is in progress", and the running cast continues.
    if !spell_cast_in_progress(&*borrow_state(state)?) {
        return Ok(false);
    }
    refuse_cast(state, request.spell_id, "UNIT_SPELLCAST_FAILED_QUIET")?;
    Ok(true)
}

/// VERIFIED on Mists and Retail: the text (clean room answer 305), and the error before the event of
/// the cast (answer 306, A). INFERRED: it has the number of the other spell errors.
fn report_form_refusal(state: &mut LuaState, spell_id: u32) -> LuaResult<()> {
    let refusal = borrow_state(state)?.blocking_form(spell_id);
    match refusal {
        Some(FormRefusal::Needs(forms)) => dispatch_formatted_game_error(
            state,
            "LE_GAME_ERR_SPELL_FAILED_S",
            "SPELL_FAILED_ONLY_SHAPESHIFT",
            ("%s", forms),
        ),
        Some(FormRefusal::InForm) => dispatch_named_game_error(
            state,
            "LE_GAME_ERR_SPELL_FAILED_S",
            "SPELL_FAILED_NOT_SHAPESHIFT",
        ),
        None => Ok(()),
    }
}

fn combat_stops(sim: &SimState, spell_id: u32) -> bool {
    sim.player.in_combat && is_peaceful_spell(spell_id)
}

/// VERIFIED on Retail and Mists (clean room answer 306, A and B): the error, then the event of the
/// cast, without `UNIT_SPELLCAST_SENT`. INFERRED on the other clients.
fn refuse_in_combat(state: &mut LuaState, spell_id: u32) -> LuaResult<bool> {
    let refused = combat_stops(&*borrow_state(state)?, spell_id);
    if refused {
        dispatch_named_game_error(
            state,
            "LE_GAME_ERR_SPELL_FAILED_S",
            "SPELL_FAILED_AFFECTING_COMBAT",
        )?;
        refuse_cast(state, spell_id, "UNIT_SPELLCAST_FAILED")?;
    }
    Ok(refused)
}

/// A second use of an item while its spell is cast ends silently. VERIFIED on Mists (clean room
/// answer 306, A); INFERRED on the other clients.
fn is_repeated_item_cast(sim: &SimState, request: &CastRequest) -> bool {
    let running = sim.casting.as_ref().map(|cast| cast.spell_id);
    request.item.is_some() && running == Some(request.spell_id)
}

fn spell_is_ready(sim: &SimState, request: &CastRequest) -> bool {
    refusal::cast_is_ready(sim, request, target_of(sim, request).as_deref())
}

fn target_of<'a>(sim: &'a SimState, request: &'a CastRequest) -> Option<Cow<'a, TargetInfo>> {
    let reads_target = request.without_recipient == WithoutRecipient::UsesTarget;
    let target = || current_target_for(sim, request.spell_id).filter(|_| reads_target);
    let recipient = request.recipient.as_ref().map(Cow::Borrowed);
    recipient.or_else(target)
}

/// Refuse a cast that the range, a cooldown or the power stops, and that the queue does not take.
/// VERIFIED: the cast checks of Retail and Mists consider the queue window (clean room answer 147,
/// item 1).
fn refuse_unready(state: &mut LuaState, request: &CastRequest) -> LuaResult<bool> {
    let goes_on = {
        let sim = borrow_state(state)?;
        spell_is_ready(&sim, request)
            || refusal::cast_can_wait(&sim, request, target_of(&sim, request).as_deref())
    };
    if !goes_on && !repeat_waits_quietly(&*borrow_state(state)?, request) {
        report_item_cooldown(state, request)?;
        refuse_cast(state, request.spell_id, "UNIT_SPELLCAST_FAILED")?;
    }
    Ok(!goes_on)
}

/// The active auto repeat goes on without an event if its cooldown stops a second cast. VERIFIED on
/// Mists (clean room answer 335); INFERRED on Era and Anniversary, and that it is an ordinary refusal
/// on Retail, PTR and Forever.
fn repeat_waits_quietly(sim: &SimState, request: &CastRequest) -> bool {
    crate::client_profile::ACTIVE.is_classic()
        && sim.ranged_slot.active_repeat_spell == Some(request.spell_id)
        && !refusal::cooldown_fits_queue(sim, request)
}

/// Wrath keeps the cast until its cooldown is over. INFERRED: one cast waits, the last one, and it
/// sends its events when it starts.
fn queue_unsent_cast(state: &mut LuaState, request: &CastRequest) -> LuaResult<bool> {
    let waits = !spell_is_ready(&*borrow_state(state)?, request);
    if waits {
        borrow_state_mut(state)?.queued_cast = Some(QueuedCast {
            request: request.clone(),
            sent_id: None,
        });
    }
    Ok(waits)
}

/// VERIFIED (clean room answer 306, A): the error comes before the event of the cast. UNKNOWN: the
/// error of a spell without an item.
fn report_item_cooldown(state: &mut LuaState, request: &CastRequest) -> LuaResult<()> {
    let waits = refusal::remaining_cooldown(&*borrow_state(state)?, request) > 0.0;
    let Some(item) = request.item.as_ref().filter(|_| waits) else {
        return Ok(());
    };
    let error = cooldown_error(item, request.spell_id);
    dispatch_named_game_error(
        state,
        &format!("LE_GAME_ERR_{error}"),
        &format!("ERR_{error}"),
    )
}

/// Start the queued cast when its cooldown and the running cast are over.
pub(crate) fn run_queued_cast(state: &mut LuaState) -> LuaResult<()> {
    let is_due = {
        let sim = borrow_state(state)?;
        !spell_cast_in_progress(&sim)
            && sim
                .queued_cast
                .as_ref()
                .is_some_and(|cast| refusal::remaining_cooldown(&sim, &cast.request) <= 0.0)
    };
    if !is_due {
        return Ok(());
    }
    let queued = borrow_state_mut(state)?.queued_cast.take();
    match queued {
        Some(QueuedCast {
            request,
            sent_id: Some(cast_id),
        }) => start_waiting_cast(state, cast_id, &request),
        Some(QueuedCast { request, .. }) => execute_spell(state, &request),
        None => Ok(()),
    }
}

/// INFERRED: the server refuses a sent cast if its form, its power, its range or combat stops it now.
fn start_waiting_cast(state: &mut LuaState, cast_id: u32, request: &CastRequest) -> LuaResult<()> {
    let spell_id = request.spell_id;
    let is_stopped = {
        let sim = borrow_state(state)?;
        spell_is_blocked(&sim, spell_id)
            || combat_stops(&sim, spell_id)
            || !spell_is_ready(&sim, request)
    };
    if is_stopped {
        return fail_cast(state, cast_id, spell_id, "UNIT_SPELLCAST_FAILED");
    }
    run_sent_cast(state, cast_id, request)
}

/// `SpellCancelQueuedSpell()`, for the `/cancelqueuedspell` command.
#[cfg(not(feature = "client-wrath"))]
fn spell_cancel_queued_spell(state: &mut LuaState) -> LuaResult<u32> {
    drop_queued_cast(state)?;
    Ok(0)
}

fn spell_cast_in_progress(sim: &SimState) -> bool {
    refusal::remaining_cast(sim) > 0.0
}

/// A local refusal sends no SENT. VERIFIED (clean room answer 119): a spell in progress gives
/// FAILED_QUIET, an ordinary failure FAILED. INFERRED: the event has the ID of the refused attempt.
/// VERIFIED (answer 331, B3): `CURRENT_SPELL_CAST_CHANGED` follows an ordinary failure, but not for some
/// Retail spells with a special attribute, which is UNKNOWN. VERIFIED on Forever and Mists (answer 335,
/// 1d): the failure of the active auto repeat stops it. INFERRED: a quiet one does not, and the stop is
/// the last event.
fn refuse_cast(state: &mut LuaState, spell_id: u32, event: &str) -> LuaResult<()> {
    let cast_id = reserve_cast_id(state)?;
    fail_cast(state, cast_id, spell_id, event)
}

fn fail_cast(state: &mut LuaState, cast_id: u32, spell_id: u32, event: &str) -> LuaResult<()> {
    crate::lua_api::spellcast_events::fire_player_cast_event(state, event, cast_id, spell_id);
    if targeting_cursor::HAS_CURSOR && event == "UNIT_SPELLCAST_FAILED" {
        targeting_cursor::fire_current_cast_changed(state, false)?;
        auto_repeat::stop_if_active(state, spell_id)?;
    }
    Ok(())
}

fn execute_instant_spell(
    state: &mut LuaState,
    cast_id: u32,
    request: &CastRequest,
) -> LuaResult<()> {
    let spell_id = request.spell_id;
    crate::logging::eprintln_elapsed(&format!("[spellcast] INSTANT spell_id={spell_id}"));
    // INFERRED: before the channel, as after a cast time (clean room request 106, item 6).
    crate::lua_api::spellcast_events::fire_player_cast_event(
        state,
        "UNIT_SPELLCAST_SUCCEEDED",
        cast_id,
        spell_id,
    );
    start_spell_channel(state, spell_id)?;
    start_instant_spell_cooldowns(state, request)?;
    super::real::shapeshift::cast_form_spell(state, spell_id)?;
    let recipient = request.recipient.as_ref().map(|unit| unit.guid.as_str());
    dispatch_instant_spell_effect(state, spell_id, recipient)?;
    mount_summon::finish_mount_spell(state, spell_id)
}

/// Publish the request to the server. All events of the cast carry `cast_id`.
fn send_cast(state: &mut LuaState, cast_id: u32, request: &CastRequest) -> LuaResult<()> {
    let target_name = target_of(&*borrow_state(state)?, request).map(|unit| unit.name.clone());
    crate::lua_api::spellcast_events::fire_player_cast_sent(
        state,
        cast_id,
        request.spell_id,
        target_name.as_deref(),
    );
    Ok(())
}

/// The current target if it is a valid target of the spell. A cast on Wrath goes on with a dead friend
/// (UNKNOWN there), so only the reaction counts.
fn current_target_for(sim: &SimState, spell_id: u32) -> Option<Cow<'_, TargetInfo>> {
    let is_valid = if targeting_cursor::HAS_CURSOR {
        game_data::spell_can_have
    } else {
        game_data::spell_has_reaction
    };
    unit_record(sim, "target").filter(|unit| is_valid(spell_id, unit))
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
    request: &CastRequest,
) -> LuaResult<bool> {
    let spell_id = request.spell_id;
    let cast_time_ms =
        crate::spell_cast_times::player_cast_time_ms(&*borrow_state(state)?, spell_id);
    if cast_time_ms <= 0 {
        return Ok(false);
    }

    let spell_name = spell_name(spell_id);
    let cast = timed_cast_payload(cast_id, request, &spell_name, cast_time_ms);
    let mut notice = CooldownNotice::default();
    notice.start_global_cooldown(&mut *borrow_state_mut(state)?, request);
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
    cast_id: u32,
    request: &CastRequest,
    name: &str,
    millis: i32,
) -> CastingState {
    let icon = spell_icon(request.spell_id);
    let seconds = f64::from(millis) / 1000.0;
    let mut cast = cast_payload(request.spell_id, name, &icon, seconds);
    cast.cast_id = cast_id;
    cast.item = request.item.clone();
    cast.target = request.recipient.as_ref().map(|unit| CastTargetSnapshot {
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
            update_health_bars(state, &unit_id)?;
            let tokens = tokens_of_unit(&*borrow_state(state)?, &unit_id);
            for token in tokens {
                let unit = create_string(state, &token);
                fire_named_event_state(state, "UNIT_HEALTH", &[unit]);
            }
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

fn lookup_method(state: &mut LuaState, button: Val, name: &str) -> LuaResult<Val> {
    let key = create_string(state, name);
    state.gettable(button, key)
}

fn button_state_is(state: &mut LuaState, button: Val, expected: &str) -> LuaResult<bool> {
    let getter = lookup_method(state, button, "GetButtonState")?;
    if !matches!(getter, Val::Function(_)) {
        return Ok(false);
    }
    let current = call_function_state(state, getter, &[button])?;
    Ok(val_to_string(state, current).as_deref() == Some(expected))
}

fn set_button_state(state: &mut LuaState, button: Val, target: &str) -> LuaResult<()> {
    let setter = lookup_method(state, button, "SetButtonState")?;
    if matches!(setter, Val::Function(_)) {
        let target_val = create_string(state, target);
        call_function_state(state, setter, &[button, target_val])?;
    }
    Ok(())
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
    let (body, macro_id) = {
        let sim = borrow_state(state)?;
        let entry = crate::c_api::action_macros::macro_at_action_slot(&sim, slot);
        let Some(entry) = entry else {
            return Ok(false);
        };
        (entry.body.clone(), sim.action_macros.get(&slot).copied())
    };
    super::spell_macro_verbs::execute_macro_text(state, &body, macro_id, mouse_button)?;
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
            crate::c_api::spell_overrides::slot_spell(&sim, slot),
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
        // VERIFIED on Retail (clean room answer 307, C), INFERRED on PTR and Forever: the function
        // of `SummonByID`. The other clients have no mount action, only the spell of the mount.
        Some(CollectionAction::Mount { mount_id, .. }) => {
            mount_summon::summon_by_id(state, mount_id)?;
            return Ok(true);
        }
        // INFERRED: an action button uses the item as its name does.
        Some(CollectionAction::Item(item_id)) => {
            crate::c_api::item_spell::use_item_by_id(state, item_id, unit)?;
            return Ok(true);
        }
        #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
        Some(CollectionAction::Toy(item_id)) => {
            crate::lua_api::globals::font_strings_collection::toy_box::use_owned_toy(
                state, item_id,
            )?;
            return Ok(true);
        }
        _ => {}
    }
    let Some(spell_id) = spell_id else {
        return Ok(false);
    };
    if may_cast_from_slot(&*borrow_state(state)?, spell_id) {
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
/// See [`may_cast_by_id`]. Only a true third argument of Retail can cancel an active spell; Mists
/// always casts (VERIFIED, clean room answer 305). INFERRED: PTR and Forever do as Retail, the
/// others as Mists, and the cancel comes before the test of the book, which has no mount.
pub(crate) fn cast_spell_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let Some(spell_id) = stack_u32(state, 1) else {
        return Ok(0);
    };
    let unit = Option::<String>::from_stack(state, 2)?;
    let can_cancel = crate::client_profile::ACTIVE.shares_retail_12_api()
        && matches!(stack_val(state, 3), Val::Bool(true));
    let shown = replacement(&*borrow_state(state)?, spell_id);
    if can_cancel && super::real::shapeshift::cancel_active_spell(state, shown)? {
        return Ok(0);
    }
    if may_cast_by_id(&*borrow_state(state)?, spell_id) {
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

/// The spell that `CastSpellByName` casts. VERIFIED (Retail, answers 248 section 4 and 303): the
/// lookup of the macros, so only a known spell, also of a mount, and no recipe. INFERRED: PTR and
/// Forever do the same, and the other clients find a collected mount too.
fn castable_spell_by_name(state: &LuaState, name: &str) -> Option<u32> {
    #[cfg(modern_retail_api)]
    return known_macro_spell(state, name);
    #[cfg(not(modern_retail_api))]
    {
        let known = known_spell_by_name(state, name);
        #[cfg(not(collections_api))]
        let known = known.or_else(|| find_mount_spell(&*borrow_state(state).ok()?, name));
        known
    }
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

/// On the Classic clients the Auto Attack marker is not a cast. INFERRED: native auto
/// attack has no cast bar and `/stopcasting` does not end it.
pub(crate) fn can_stop_casting(cast: &CastingState) -> bool {
    crate::client_profile::ACTIVE.shares_retail_12_api() || cast.spell_id != 0
}

/// `SpellStopCasting()` — cancel the active cast or channel.
fn spell_stop_casting(state: &mut LuaState) -> LuaResult<u32> {
    let cast = {
        let mut sim = borrow_state_mut(state)?;
        crate::lua_api::spellcast_events::clear_replaced_specialization(&mut sim);
        sim.casting.take_if(|cast| can_stop_casting(cast))
    };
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
    if button_state_is(state, button, BUTTON_STATE_NORMAL)? {
        set_button_state(state, button, BUTTON_STATE_PUSHED)?;
    }
    let _ = dispatch_action_for_button(state, button)?;
    Ok(())
}

fn release_button_if_pushed(state: &mut LuaState, button: Val) -> LuaResult<()> {
    if matches!(button, Val::Nil) {
        return Ok(());
    }
    if button_state_is(state, button, BUTTON_STATE_PUSHED)? {
        set_button_state(state, button, BUTTON_STATE_NORMAL)?;
    }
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
    #[cfg(modern_retail_api)]
    crate::lua_api::channeling::release::register(lua)?;
    LuaApiMut::register_function(lua, "ActionButtonDown", action_button_down)?;
    LuaApiMut::register_function(lua, "ActionButtonUp", action_button_up)?;
    LuaApiMut::register_function(lua, "MultiActionButtonDown", multi_action_button_down)?;
    LuaApiMut::register_function(lua, "MultiActionButtonUp", multi_action_button_up)?;
    LuaApiMut::register_function(lua, "ExtraActionButtonKey", extra_action_button_key)?;
    LuaApiMut::register_function(lua, "TryUseActionButton", try_use_action_button)?;
    LuaApiMut::register_function(
        lua,
        "SpellCanTargetItem",
        targeting_cursor::spell_can_target_item,
    )?;
    register_spell_target_queries(lua)?;
    LuaApiMut::register_function(
        lua,
        "SpellCanTargetItemID",
        targeting_cursor::spell_can_target_item_id,
    )?;
    LuaApiMut::register_function(lua, "SpellTargetItem", targeting_cursor::spell_target_item)?;
    LuaApiMut::register_function(lua, "SpellStopCasting", spell_stop_casting)?;
    #[cfg(not(feature = "client-wrath"))]
    LuaApiMut::register_function(lua, "SpellCancelQueuedSpell", spell_cancel_queued_spell)?;
    Ok(())
}

fn register_attack_commands(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "AttackTarget", attack_target)?;
    LuaApiMut::register_function(lua, "StopAttack", stop_attack)?;
    LuaApiMut::register_function(lua, "StartAttack", start_attack)?;
    Ok(())
}

fn register_spell_target_queries(lua: &mut rilua::Lua) -> crate::Result<()> {
    use targeting_cursor as cursor;
    LuaApiMut::register_function(lua, "SpellTargetUnit", cursor::spell_target_unit)?;
    LuaApiMut::register_function(lua, "SpellIsTargeting", cursor::spell_is_targeting)?;
    LuaApiMut::register_function(lua, "SpellStopTargeting", cursor::spell_stop_targeting)?;
    // The wowless data (`data/products/*/apis.yaml`, commit 31323819d8) have the name for the six
    // clients; Wrath has no data and no vendor caller.
    if cursor::HAS_CURSOR {
        LuaApiMut::register_function(lua, "SpellCanTargetUnit", cursor::spell_can_target_unit)?;
    }
    if has_mainline_combat_commands() {
        super::real::quest_spell_target::register(lua)?;
    }
    Ok(())
}

fn has_mainline_combat_commands() -> bool {
    use crate::client_profile::ACTIVE;
    ACTIVE.shares_retail_12_api()
}
