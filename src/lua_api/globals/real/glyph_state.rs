//! State-backed glyph cursor globals consumed by
//! `Blizzard_ActionBar/Shared/SpellFlyout.lua`'s
//! `SpellFlyoutPopupButtonMixin:UpdateGlyphState` and the spellbook glyph
//! attach flow. All read from / write to `state.glyph: GlyphState`.
//!
//! - `HasPendingGlyphCast()`        → `glyph.pending_glyph_name.is_some()`.
//! - `HasAttachedGlyph(spellID)`    → `glyph.attached_glyphs.contains_key`.
//! - `IsPendingGlyphRemoval()`      → `glyph.pending_glyph_removal`.
//! - `GetCurrentGlyphNameForSpell(spellID)` → name from `attached_glyphs`.
//! - `GetPendingGlyphName()`        → `glyph.pending_glyph_name`.
//! - `AttachGlyphToSpell(spellID)`  → moves the pending glyph onto the
//!   spell. Removal pending → erases an existing entry. No-op when no
//!   glyph is on the cursor. Always clears the pending state.
//! - `IsSpellValidForPendingGlyph(spellID)` → true while a glyph is on
//!   the cursor. The simulator does not model per-spec glyph compatibility
//!   tables; matching live behavior would require glyph metadata we don't
//!   have, so any spell is considered valid as long as a glyph is pending.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::SimState;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

fn stack_i32(state: &LuaState, index: i32) -> Option<i32> {
    match stack_val(state, index) {
        Val::Num(n) => Some(n as i32),
        _ => None,
    }
}

fn has_pending_glyph_cast(state: &mut LuaState) -> LuaResult<u32> {
    let pending = borrow_state(state)?.glyph.pending_glyph_name.is_some();
    state.push(Val::Bool(pending));
    Ok(1)
}

fn has_attached_glyph(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = stack_i32(state, 1);
    let attached = match spell_id {
        Some(id) => borrow_state(state)?.glyph.attached_glyphs.contains_key(&id),
        None => false,
    };
    state.push(Val::Bool(attached));
    Ok(1)
}

fn is_pending_glyph_removal(state: &mut LuaState) -> LuaResult<u32> {
    let removal = borrow_state(state)?.glyph.pending_glyph_removal;
    state.push(Val::Bool(removal));
    Ok(1)
}

fn get_current_glyph_name_for_spell(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = stack_i32(state, 1);
    let name = spell_id.and_then(|id| {
        borrow_state(state)
            .ok()
            .and_then(|sim| sim.glyph.attached_glyphs.get(&id).cloned())
    });
    push_optional_string(state, name.as_deref());
    Ok(1)
}

fn get_pending_glyph_name(state: &mut LuaState) -> LuaResult<u32> {
    let name = borrow_state(state)?.glyph.pending_glyph_name.clone();
    push_optional_string(state, name.as_deref());
    Ok(1)
}

fn is_spell_valid_for_pending_glyph(state: &mut LuaState) -> LuaResult<u32> {
    let pending = borrow_state(state)?.glyph.pending_glyph_name.is_some();
    state.push(Val::Bool(pending));
    Ok(1)
}

/// `AttachGlyphToSpell(spellID)` — consumes the cursor glyph.
///
/// VERIFIED on Retail, PTR and Forever (clean-room 412): `ACTIVATE_GLYPH` with the spell ID fires
/// inside this call, before the server confirms the glyph. INFERRED: also for a removal, and the
/// glyph is still pending then, because `SpellFlyout.lua` and `Blizzard_SpellBookItem.lua` read
/// `HasPendingGlyphCast` and `IsPendingGlyphRemoval` in answer to the event.
fn attach_glyph_to_spell(state: &mut LuaState) -> LuaResult<u32> {
    let Some(spell_id) = stack_i32(state, 1) else {
        return Ok(0);
    };
    if borrow_state(state)?.glyph.pending_glyph_name.is_none() {
        return Ok(0);
    }
    let spell_arg = Val::Num(spell_id as f64);
    if ACTIVE.shares_retail_12_api() {
        fire_named_event_state(state, "ACTIVATE_GLYPH", &[spell_arg]);
    }
    let change = store_pending_glyph(&mut *borrow_state_mut(state)?, spell_id);
    // On Mists the argument of these events is a socket number (VERIFIED, clean-room 412), and this
    // call has no socket. UNKNOWN on the older clients.
    let sends_change = matches!(
        ACTIVE,
        ClientProfile::Wrath | ClientProfile::Era | ClientProfile::Anniversary
    );
    if let Some(event) = change.filter(|_| sends_change) {
        fire_named_event_state(state, event, &[spell_arg]);
    }
    Ok(0)
}

/// Clear the pending state, change the glyph of the spell, and name the change.
fn store_pending_glyph(sim: &mut SimState, spell_id: i32) -> Option<&'static str> {
    let name = sim.glyph.pending_glyph_name.take()?;
    if std::mem::take(&mut sim.glyph.pending_glyph_removal) {
        sim.glyph.attached_glyphs.remove(&spell_id);
        return Some("GLYPH_REMOVED");
    }
    sim.glyph.attached_glyphs.insert(spell_id, name);
    Some("GLYPH_ADDED")
}

fn push_optional_string(state: &mut LuaState, value: Option<&str>) {
    match value {
        Some(s) => {
            let v = create_string(state, s);
            state.push(v);
        }
        None => state.push(Val::Nil),
    }
}

#[cfg(feature = "retail-12-1-5")]
fn is_casting_glyph(state: &mut LuaState) -> LuaResult<u32> {
    let casting = {
        let sim = borrow_state(state)?;
        let now = sim.clock_elapsed().as_secs_f64();
        sim.player.present
            && sim.casting.as_ref().is_some_and(|cast| {
                now < cast.end_time() && sim.glyph.glyph_cast_spells.contains(&cast.spell_id)
            })
    };
    state.push(Val::Bool(casting));
    Ok(1)
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(feature = "retail-12-1-5")]
    LuaApiMut::register_function(lua, "IsCastingGlyph", is_casting_glyph)?;
    LuaApiMut::register_function(lua, "HasPendingGlyphCast", has_pending_glyph_cast)?;
    LuaApiMut::register_function(lua, "HasAttachedGlyph", has_attached_glyph)?;
    LuaApiMut::register_function(lua, "IsPendingGlyphRemoval", is_pending_glyph_removal)?;
    LuaApiMut::register_function(
        lua,
        "GetCurrentGlyphNameForSpell",
        get_current_glyph_name_for_spell,
    )?;
    LuaApiMut::register_function(lua, "GetPendingGlyphName", get_pending_glyph_name)?;
    LuaApiMut::register_function(lua, "AttachGlyphToSpell", attach_glyph_to_spell)?;
    LuaApiMut::register_function(
        lua,
        "IsSpellValidForPendingGlyph",
        is_spell_valid_for_pending_glyph,
    )?;
    Ok(())
}
