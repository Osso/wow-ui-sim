//! INFERRED R88cn: a flag is supplied for the current pending spell. A spell that enchants an item has the first
//! one from its effects. With no pending spell, these queries return false; native default behavior is unknown.

use crate::c_api::helpers::ensure_namespace;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::game_data::CastRequest;
#[cfg(not(feature = "client-wrath"))]
use crate::lua_api::globals::combat_verbs::reserve_cast_id;
use crate::lua_api::methods::borrow_state;
#[cfg(not(feature = "client-wrath"))]
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::table_set_rust_fn_static;
#[cfg(not(feature = "client-wrath"))]
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// The cast that waits for its target. The flags are supplied; a cast of the player has none.
#[derive(Clone, Default)]
pub(crate) struct PendingTargetSpell {
    request: Option<CastRequest>,
    /// All events of the cast have this ID, from the start of the cursor to its end (VERIFIED on Mists,
    /// clean room answer 333, B6; INFERRED on the other clients).
    cast_id: u32,
    is_enchanting: bool,
    jumps_upgrade_track: bool,
    replaces_bonus_tree: bool,
    can_target_quest: bool,
    #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
    checks_item_condition: bool,
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if ACTIVE == ClientProfile::Wrath {
        return Ok(());
    }
    let spell = ensure_namespace(state, "C_Spell")?;
    table_set_rust_fn_static(state, spell, "TargetSpellIsEnchanting", is_enchanting)?;
    table_set_rust_fn_static(
        state,
        spell,
        "TargetSpellJumpsUpgradeTrack",
        jumps_upgrade_track,
    )?;
    table_set_rust_fn_static(
        state,
        spell,
        "TargetSpellReplacesBonusTree",
        replaces_bonus_tree,
    )
}

#[cfg(not(feature = "client-wrath"))]
pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetPendingTargetSpell", set_pending_target_spell)
}

#[cfg(not(feature = "client-wrath"))]
fn set_pending_target_spell(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = u32::from_stack(state, 1)?;
    let is_enchanting = bool::from_stack(state, 2)?;
    let jumps_upgrade_track = bool::from_stack(state, 3)?;
    let replaces_bonus_tree = bool::from_stack(state, 4)?;
    #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
    let checks_item_condition = Option::<bool>::from_stack(state, 5)?.unwrap_or(false);
    let can_target_quest = Option::<bool>::from_stack(state, 6)?.unwrap_or(false);
    let cast_id = reserve_cast_id(state)?;
    replace_pending(
        state,
        PendingTargetSpell {
            request: Some(CastRequest::of_spell(spell_id)),
            cast_id,
            is_enchanting,
            jumps_upgrade_track,
            replaces_bonus_tree,
            #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
            checks_item_condition,
            can_target_quest,
        },
    )?;
    Ok(0)
}

impl PendingTargetSpell {
    pub(crate) fn of_cast(cast_id: u32, request: CastRequest, can_target_quest: bool) -> Self {
        Self {
            request: Some(request),
            cast_id,
            can_target_quest,
            ..Self::default()
        }
    }

    pub(crate) fn request(&self) -> Option<&CastRequest> {
        self.request.as_ref()
    }

    pub(crate) fn into_cast(self) -> Option<(u32, CastRequest)> {
        Some((self.cast_id, self.request?))
    }

    pub(crate) fn spell_id(&self) -> Option<i32> {
        self.request()
            .and_then(|request| i32::try_from(request.spell_id).ok())
    }

    #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
    pub(crate) fn item_condition_spell(&self) -> Option<i32> {
        self.spell_id().filter(|_| self.checks_item_condition)
    }

    /// The waiting spell if it enchants an item.
    pub(crate) fn enchanting_spell(&self) -> Option<u32> {
        let spell = self.request()?.spell_id;
        crate::spell_requirements::enchants_item(spell).then_some(spell)
    }

    pub(crate) fn can_target_quest(&self) -> bool {
        self.request.is_some() && self.can_target_quest
    }
}

// INFERRED: commit the supplied pending-target transition before notifying
// the original WorldMapActionButton's CURRENT_SPELL_CAST_CHANGED listener.
#[cfg(not(feature = "client-wrath"))]
fn replace_pending(state: &mut LuaState, pending: PendingTargetSpell) -> LuaResult<()> {
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let changed = sim.pending_target_spell.can_target_quest() != pending.can_target_quest();
        *sim.pending_target_spell = pending;
        changed
    };
    if changed {
        crate::lua_api::script_helpers::fire_named_event_state(
            state,
            "CURRENT_SPELL_CAST_CHANGED",
            &[Val::Bool(false)],
        );
    }
    Ok(())
}

fn is_enchanting(state: &mut LuaState) -> LuaResult<u32> {
    push_pending_flag(state, |pending| {
        pending.is_enchanting || pending.enchanting_spell().is_some()
    })
}

fn jumps_upgrade_track(state: &mut LuaState) -> LuaResult<u32> {
    push_pending_flag(state, |pending| pending.jumps_upgrade_track)
}

fn replaces_bonus_tree(state: &mut LuaState) -> LuaResult<u32> {
    push_pending_flag(state, |pending| pending.replaces_bonus_tree)
}

// Forever SpellDocumentation.lua:1050; Retail's existing publication uses the same observation.
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
pub(super) fn checks_item_condition(state: &mut LuaState) -> LuaResult<u32> {
    push_pending_flag(state, |pending| pending.checks_item_condition)
}

fn push_pending_flag(
    state: &mut LuaState,
    select: impl FnOnce(&PendingTargetSpell) -> bool,
) -> LuaResult<u32> {
    let selected = {
        let sim = borrow_state(state)?;
        let pending = &sim.pending_target_spell;
        pending.request.is_some() && select(pending)
    };
    state.push(Val::Bool(selected));
    Ok(1)
}
