//! State-backed shapeshift / stance globals consumed by `Blizzard_ActionBar/Shared/StanceBar.lua`.
//!
//! Modern profiles keep the live API shape below. Wrath returns its native
//! texture/name/numeric-active/numeric-castable projection; see
//! `docs/specs/wrath-action-callback-queries.md`.
//!
//! Modern API shape:
//!
//! - `GetNumShapeshiftForms()` → `state.shapeshift_forms.len()`.
//! - `GetShapeshiftForm()` → active 1-based form index, or `0` when none.
//! - `GetShapeshiftFormInfo(index)` → `(texture, isActive, isCastable, spellID)`
//!   from `state.shapeshift_forms[index-1]`.
//! - `GetShapeshiftFormCooldown(index)` → `(start, duration, enable)` from
//!   `state.shapeshift_cooldowns[index]`. Missing entries return `(0, 0, 1)`
//!   like every other cooldown global.
//! - `GetShapeshiftFormID()` → the `SpellShapeshiftForm` ID of the active form, or nil.
//! - `CastShapeshiftForm(index)` → enters or cancels the indexed form; `change_form` sends
//!   the events.
//!
//! The existing `runtime_surface_bootstrap.lua` `if ... == nil` guards on
//! shapeshift APIs are no-ops — registration here runs before the bootstrap
//! script.

use crate::c_api::mount_summon;
use crate::lua_api::globals::real::texture_result::stored_path;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, val_to_string};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::{FormChange, ShapeshiftForm, SimState};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

fn stack_i32(state: &LuaState, index: i32) -> Option<i32> {
    match stack_val(state, index) {
        Val::Num(n) => Some(n as i32),
        _ => None,
    }
}

fn form_index_to_zero_based(index: i32) -> Option<usize> {
    usize::try_from(index.checked_sub(1)?).ok()
}

const WRATH_INFO: bool = cfg!(feature = "client-wrath");

fn push_form_info(state: &mut LuaState, form: &ShapeshiftForm) -> u32 {
    let texture = stored_path(&form.texture);
    let texture = match texture.parse::<u32>() {
        Ok(icon) => Val::Num(f64::from(icon)),
        Err(_) => create_string(state, &texture),
    };
    state.push(texture);
    if WRATH_INFO {
        let name = create_string(state, &form.name);
        state.push(name);
        state.push(if form.is_active {
            Val::Num(1.0)
        } else {
            Val::Nil
        });
        let castable = form.is_active || form.is_castable;
        state.push(if castable { Val::Num(1.0) } else { Val::Nil });
    } else {
        state.push(Val::Bool(form.is_active));
        state.push(Val::Bool(form.is_castable));
        state.push(Val::Num(form.spell_id as f64));
    }
    4
}

fn push_missing_form_info(state: &mut LuaState) -> u32 {
    if WRATH_INFO {
        return 0;
    }
    state.push(Val::Nil);
    1
}

fn form_info_index(state: &LuaState) -> LuaResult<Option<i32>> {
    if !WRATH_INFO {
        return Ok(stack_i32(state, 1));
    }
    let value = stack_val(state, 1);
    let number = match value {
        Val::Num(number) => Some(number),
        Val::Str(_) => val_to_string(state, value).and_then(|s| s.trim().parse::<f64>().ok()),
        _ => None,
    }
    .filter(|number| *number != 0.0)
    .ok_or_else(|| rilua::runtime_error("Usage: GetShapeshiftFormInfo(index)"))?;
    Ok(Some(number as i32))
}

/// `GetNumShapeshiftForms()` — number of currently available stance/forms.
fn get_num_shapeshift_forms(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.shapeshift_forms.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

/// `GetShapeshiftForm([needsForm])` — active 1-based stance/form index, or `0` when no
/// form is active. VERIFIED (clean room answer 292): with a true argument also 0 for an
/// active spell without a form, such as a paladin aura.
fn get_shapeshift_form(state: &mut LuaState) -> LuaResult<u32> {
    let needs_form = !matches!(stack_val(state, 1), Val::Nil | Val::Bool(false));
    let index = {
        let sim = borrow_state(state)?;
        if needs_form && sim.active_form_id().is_none() {
            0
        } else {
            sim.active_form_index()
        }
    };
    state.push(Val::Num(index as f64));
    Ok(1)
}

fn get_shapeshift_form_id(state: &mut LuaState) -> LuaResult<u32> {
    let form = borrow_state(state)?.active_form_id();
    state.push(form.map_or(Val::Nil, |form| Val::Num(f64::from(form))));
    Ok(1)
}

/// Modern or native Wrath projection of the supplied form record.
fn get_shapeshift_form_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = form_info_index(state)? else {
        return Ok(push_missing_form_info(state));
    };
    let Some(zero_based) = form_index_to_zero_based(index) else {
        return Ok(push_missing_form_info(state));
    };
    let form = borrow_state(state)?
        .shapeshift_forms
        .get(zero_based)
        .cloned();
    let Some(form) = form else {
        return Ok(push_missing_form_info(state));
    };
    let pushed = push_form_info(state, &form);
    Ok(pushed)
}

/// `GetShapeshiftFormCooldown(index)` — `(start, duration, enable)`. Missing
/// or expired entries report `(0, 0, 1)` so the StanceBar swipe stays clear.
fn get_shapeshift_form_cooldown(state: &mut LuaState) -> LuaResult<u32> {
    let index = stack_i32(state, 1).unwrap_or(0);
    let (start, duration) = form_cooldown_times(&*borrow_state(state)?, index);
    state.push(Val::Num(start));
    state.push(Val::Num(duration));
    state.push(Val::Num(1.0));
    Ok(3)
}

fn form_cooldown_times(sim: &crate::lua_api::SimState, index: i32) -> (f64, f64) {
    #[cfg(feature = "client-wowforever")]
    {
        // VERIFIED R88h222: resolve the form's spell override and query shared cooldown state.
        // INFERRED: use the simulator's ordinary spell/GCD interval selection.
        let Some(form) = form_index_to_zero_based(index).and_then(|i| sim.shapeshift_forms.get(i))
        else {
            return (0.0, 0.0);
        };
        let spell_id = crate::c_api::c_spell::effective_player_spell(sim, form.spell_id);
        return crate::c_api::cooldown_duration::select_cooldown_duration_times(
            sim,
            spell_id,
            sim.clock_elapsed().as_secs_f64(),
            false,
        );
    }
    #[cfg(not(feature = "client-wowforever"))]
    sim.shapeshift_cooldowns
        .get(&index)
        .map_or((0.0, 0.0), |cd| (cd.start, cd.duration))
}

/// `CastShapeshiftForm(index)` enters the indexed form, or cancels it if it is active.
/// Out-of-range indexes are silent no-ops (matches Blizzard: clicking a non-existent stance is
/// harmless).
fn cast_shapeshift_form(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = stack_i32(state, 1) else {
        return Ok(0);
    };
    let Some(zero_based) = form_index_to_zero_based(index) else {
        return Ok(0);
    };
    let spell_id = borrow_state(state)?.form_spells().nth(zero_based);
    if let Some(spell_id) = spell_id
        && !cancel_active_spell(state, spell_id)?
    {
        cast_form_spell(state, spell_id)?;
    }
    Ok(0)
}

/// The entries of the player call this before a cast. True if the spell is active and its click
/// cancels it: then there is no cast, also if the client refuses to cancel a stance. Only the
/// spells of the form model, the active mount and the active auto repeat. VERIFIED on Mists and Retail
/// (clean room answer 305), and on Forever and Mists for the auto repeat (answer 335, 1d); INFERRED on
/// the other clients.
pub(crate) fn cancel_active_spell(state: &mut LuaState, spell_id: u32) -> LuaResult<bool> {
    if crate::c_api::c_spell::auto_repeat::stop_if_active(state, spell_id)? {
        return Ok(true);
    }
    if !borrow_state(state)?.click_cancels(spell_id) {
        let mount_id = mount_summon::mount_id_of_spell(&*borrow_state(state)?, spell_id);
        return mount_summon::dismiss_if_active(state, mount_id);
    }
    let auras = change_form(state, |sim| sim.cancel_form_spell(spell_id))?;
    publish_auras(state, &auras)?;
    Ok(true)
}

/// A completed cast of a form spell enters its form. Another spell changes nothing.
pub(crate) fn cast_form_spell(state: &mut LuaState, spell_id: u32) -> LuaResult<()> {
    if !borrow_state(state)?.is_form_or_prowl(spell_id) {
        return Ok(());
    }
    if borrow_state(state)?.form_ends_the_mount(spell_id) {
        mount_summon::set_player_mount(state, None)?;
    }
    let auras = change_form(state, |sim| sim.cast_form(spell_id))?;
    publish_auras(state, &auras)
}

/// The auras of the player that a change removed and whether it added one.
pub(crate) struct AuraChanges {
    pub(crate) removed: Vec<i32>,
    pub(crate) added: bool,
}

/// Run a change of the form or of the player's auras, then send the events of the form. A mount
/// ends with its aura. The caller sends `UNIT_AURA`.
pub(crate) fn change_form(
    state: &mut LuaState,
    change: impl FnOnce(&mut SimState),
) -> LuaResult<AuraChanges> {
    let (change, lost_mount) = {
        let mut sim = borrow_state_mut(state)?;
        let had_mount = mount_summon::has_mount_aura(&sim);
        let before = sim.form_state();
        change(&mut sim);
        // The buff of an unlisted form is its active state, so a change of the buffs alone can
        // change the form. Without a new form the power of the host stays.
        let change = sim.form_change_since(before);
        if change.has_new_form() {
            sim.follow_active_form();
        }
        // An aura can change the needed form or the cost of a spell.
        if change.before.auras != change.after.auras {
            sim.usability_watch.mark_dirty();
        }
        let lost_mount = had_mount && !mount_summon::has_mount_aura(&sim);
        (sim.form_change_since(change.before), lost_mount)
    };
    let auras = publish_form_change(state, &change);
    if lost_mount {
        mount_summon::set_player_mount(state, None)?;
    }
    Ok(auras)
}

/// VERIFIED on Mists and Retail (clean room answer 292), INFERRED on the other clients: the
/// power event comes first, and the bonus bar already has its new value in
/// `UPDATE_SHAPESHIFT_FORM`. INFERRED: `UPDATE_STEALTH` follows.
pub(crate) fn publish_form_change(state: &mut LuaState, change: &FormChange) -> AuraChanges {
    let FormChange { before, after } = change;
    let has_new_form = change.has_new_form();
    if change.has_power_event() {
        let player = create_string(state, "player");
        fire_named_event_state(state, "UNIT_DISPLAYPOWER", &[player]);
    }
    if has_new_form {
        fire_named_event_state(state, "UPDATE_SHAPESHIFT_FORM", &[]);
    }
    if before.is_stealthed != after.is_stealthed {
        fire_named_event_state(state, "UPDATE_STEALTH", &[]);
    }
    let is_removed = |id: &&i32| !after.auras.contains(id);
    AuraChanges {
        removed: before.auras.iter().filter(is_removed).copied().collect(),
        added: after.auras.iter().any(|id| !before.auras.contains(id)),
    }
}

pub(crate) fn publish_auras(state: &mut LuaState, changes: &AuraChanges) -> LuaResult<()> {
    use crate::c_api::unit_aura_access::{full_update_payload, removal_payload};
    let update = if changes.added {
        full_update_payload(state, "player")?
    } else if !changes.removed.is_empty() {
        removal_payload(state, &changes.removed)?
    } else {
        return Ok(());
    };
    let unit = create_string(state, "player");
    fire_named_event_state(state, "UNIT_AURA", &[unit, update]);
    Ok(())
}

/// The client sends this event at its next flush, once and only for a changed bonus bar. The
/// flush of the simulator is the next frame.
pub(crate) fn publish_bonus_bar(state: &mut LuaState) -> LuaResult<()> {
    let changed = std::mem::take(&mut borrow_state_mut(state)?.bonus_bar_changed);
    if changed {
        fire_named_event_state(state, "UPDATE_BONUS_ACTIONBAR", &[]);
    }
    Ok(())
}

// VERIFIED R88h175: require player and current form. The active record
// represents the matched effect. A paladin aura, a seal and a stance stay. The slash command
// /cancelform of every client calls this function.
fn cancel_shapeshift_form(state: &mut LuaState) -> LuaResult<u32> {
    let is_in_form = {
        let sim = borrow_state(state)?;
        sim.player.present && sim.can_cancel_form()
    };
    if is_in_form {
        leave_form(state)?;
    }
    Ok(0)
}

pub(crate) fn leave_form(state: &mut LuaState) -> LuaResult<()> {
    let auras = change_form(state, |sim| sim.set_form(None))?;
    publish_auras(state, &auras)
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetNumShapeshiftForms", get_num_shapeshift_forms)?;
    LuaApiMut::register_function(lua, "GetShapeshiftForm", get_shapeshift_form)?;
    LuaApiMut::register_function(lua, "GetShapeshiftFormID", get_shapeshift_form_id)?;
    LuaApiMut::register_function(lua, "GetShapeshiftFormInfo", get_shapeshift_form_info)?;
    LuaApiMut::register_function(
        lua,
        "GetShapeshiftFormCooldown",
        get_shapeshift_form_cooldown,
    )?;
    LuaApiMut::register_function(lua, "CastShapeshiftForm", cast_shapeshift_form)?;
    LuaApiMut::register_function(lua, "CancelShapeshiftForm", cancel_shapeshift_form)?;
    Ok(())
}
