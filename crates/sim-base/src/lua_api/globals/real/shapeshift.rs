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
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::create_string;
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::FormChange;
use crate::lua_api::state::SimState;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// The entries of the player call this before a cast. True if the spell is active and its click
/// cancels it: then there is no cast, also if the client refuses to cancel a stance. Only the
/// spells of the form model, the active mount and the active auto repeat. VERIFIED on Mists and Retail
/// (clean room answer 305), and on Forever and Mists for the auto repeat (answer 335, 1d); INFERRED on
/// the other clients.
pub fn cancel_active_spell(state: &mut LuaState, spell_id: u32) -> LuaResult<bool> {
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
pub fn cast_form_spell(state: &mut LuaState, spell_id: u32) -> LuaResult<()> {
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
pub struct AuraChanges {
    pub removed: Vec<i32>,
    pub added: bool,
}

/// Run a change of the form or of the player's auras, then send the events of the form. A mount
/// ends with its aura. The caller sends `UNIT_AURA`.
pub fn change_form(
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

pub fn publish_auras(state: &mut LuaState, changes: &AuraChanges) -> LuaResult<()> {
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

pub fn leave_form(state: &mut LuaState) -> LuaResult<()> {
    let auras = change_form(state, |sim| sim.set_form(None))?;
    publish_auras(state, &auras)
}
