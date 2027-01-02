//! Whether the waiting spell, or the item on the cursor, can target a garrison follower or a mission.
//! VERIFIED on Retail, PTR and Forever (clean room answer 398). Contract:
//! `docs/specs/garrison-spell-targets.md`.
//!
//! No spell that waits here targets a follower or a mission: the client spell table has no bit for them.
//! So each result is the one without an applicable spell, and no follower ID changes it.

use crate::c_api::c_garrison_followers::identity::{NO_FOLLOWER, id_argument, owned};
use crate::c_api::helpers::register_methods;
use crate::c_api::parse_numeric_string;
use crate::lua_api::SimState;
use crate::lua_api::globals::inventory_verbs::cancel_cursor_payload;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state_types::CursorInfo;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, RustFn, Val};
use sim_base::lua_api::globals::real::usage_errors::{plain_usage_error, usage_error};

/// The reason codes of the client. It has no names for them.
const NO_FOLLOWER_SPELL: f64 = 2.0;
const NO_FOLLOWER_SPELL_FOR_ABILITY: f64 = 3.0;
const SPELL_GIVES_NO_ABILITY: f64 = 2.0;

pub fn register(state: &mut LuaState) -> LuaResult<()> {
    LuaApiMut::register_function(state, "SpellCanTargetGarrisonFollower", spell_follower)?;
    LuaApiMut::register_function(
        state,
        "SpellCanTargetGarrisonFollowerAbility",
        spell_follower_ability,
    )?;
    LuaApiMut::register_function(state, "SpellCanTargetGarrisonMission", spell_mission)?;
    LuaApiMut::register_function(
        state,
        "ItemCanTargetGarrisonFollowerAbility",
        item_follower_ability,
    )?;
    // VERIFIED (answer 543): no argument is read, and without such a spell there is no value.
    for name in ["GetEquipmentNameFromSpell", "GetFollowerTypeIDFromSpell"] {
        LuaApiMut::register_function(state, name, |_| Ok(0))?;
    }
    register_methods(state, "C_Garrison", CALLS)
}

/// VERIFIED (answer 523-E): the results without an applicable spell, the errors and their order.
const CALLS: &[(&str, RustFn)] = &[
    ("TargetSpellHasFollowerItemLevelUpgrade", spell_mission),
    ("TargetSpellHasFollowerTemporaryAbility", spell_mission),
    ("TargetSpellHasFollowerReroll", |state| {
        for _ in 0..3 {
            state.push(Val::Bool(false));
        }
        Ok(3)
    }),
    ("CanSpellTargetFollowerIDWithAddAbility", |state| {
        let usage = "Usage: C_Garrison.CanSpellTargetFollowerIDWithAddAbility(followerID)";
        follower_argument(state, usage)?;
        state.push(Val::Bool(false));
        Ok(1)
    }),
    ("CastSpellOnFollower", |state| {
        let id = follower_argument(state, "Usage: CastSpellOnFollower(followerID)")?;
        cast_on(state, id)
    }),
    ("CastSpellOnFollowerAbility", |state| {
        let id = follower_argument(state, ABILITY_CAST_USAGE)?;
        ability_argument(state)?;
        cast_on(state, id)
    }),
    ("CastItemSpellOnFollowerAbility", cast_item_spell),
];

const ABILITY_CAST_USAGE: &str = "Usage: CastSpellOnFollowerAbility(followerID, abilityID)";

fn follower_argument(state: &LuaState, usage: &'static str) -> LuaResult<u64> {
    let id = id_argument(state, 1).unwrap_or(NO_FOLLOWER);
    if id == NO_FOLLOWER {
        return Err(usage_error(state, 1, usage));
    }
    Ok(id)
}

fn ability_argument(state: &LuaState) -> LuaResult<()> {
    if is_numeric(state, 2) {
        return Ok(());
    }
    Err(plain_usage_error(state, ABILITY_CAST_USAGE))
}

/// No values without the follower.
fn cast_on(state: &mut LuaState, follower: u64) -> LuaResult<u32> {
    if owned(state, follower)?.is_none() {
        return Ok(0);
    }
    state.push(Val::Bool(false));
    Ok(1)
}

/// The item leaves the cursor although the cast fails.
fn cast_item_spell(state: &mut LuaState) -> LuaResult<u32> {
    let id = follower_argument(state, ABILITY_CAST_USAGE)?;
    if owned(state, id)?.is_none() {
        return Ok(0);
    }
    ability_argument(state)?;
    if !holds_item(&*borrow_state(state)?) {
        return Ok(0);
    }
    cancel_cursor_payload(state)?;
    state.push(Val::Bool(false));
    Ok(1)
}

/// `SpellCanTargetGarrisonFollower(followerID)`. No argument raises an error.
fn spell_follower(state: &mut LuaState) -> LuaResult<u32> {
    refuse(state, NO_FOLLOWER_SPELL)
}

/// `SpellCanTargetGarrisonFollowerAbility(followerID, garrAbilityID)`. The follower ID is not checked.
fn spell_follower_ability(state: &mut LuaState) -> LuaResult<u32> {
    if !is_numeric(state, 2) {
        return Err(plain_usage_error(
            state,
            "Usage: SpellCanTargetGarrisonFollowerAbility(followerID, garrAbilityID)",
        ));
    }
    refuse(state, NO_FOLLOWER_SPELL_FOR_ABILITY)
}

/// `SpellCanTargetGarrisonMission()`, and the questions about the effects of the waiting spell.
fn spell_mission(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

/// `ItemCanTargetGarrisonFollowerAbility(followerID, garrAbilityID)`: about the item on the cursor. It
/// returns no values without one.
fn item_follower_ability(state: &mut LuaState) -> LuaResult<u32> {
    if !(is_numeric(state, 1) && is_numeric(state, 2)) {
        return Err(plain_usage_error(
            state,
            "Usage: ItemCanTargetGarrisonFollowerAbility(followerID, garrAbilityID)",
        ));
    }
    if !holds_item(&*borrow_state(state)?) {
        return Ok(0);
    }
    refuse(state, SPELL_GIVES_NO_ABILITY)
}

/// INFERRED: an item ID from `C_Item.PickupItem` has no item object, so it is no item here.
fn holds_item(sim: &SimState) -> bool {
    matches!(sim.cursor_item, Some(CursorInfo::Item { .. }))
}

fn refuse(state: &mut LuaState, reason: f64) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    state.push(Val::Num(reason));
    Ok(2)
}

/// A number or a numeric string.
fn is_numeric(state: &LuaState, index: i32) -> bool {
    match stack_val(state, index) {
        Val::Num(_) => true,
        Val::Str(text) => {
            let text = state.gc.string_arena.get(text);
            text.is_some_and(|text| parse_numeric_string(text.data()).is_some())
        }
        _ => false,
    }
}
