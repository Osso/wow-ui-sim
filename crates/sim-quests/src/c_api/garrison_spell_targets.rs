//! The garrison target queries of the spell that waits and of the item on the cursor. The codes, the order of
//! the checks and the errors are VERIFIED on Retail, PTR and Forever (clean room answers 398 and 523-E) unless
//! noted. See `docs/specs/garrison-spell-targets.md`.

use crate::c_api::c_garrison_followers::abilities::{is_temporary, is_trait};
use crate::c_api::c_garrison_followers::identity::{NO_FOLLOWER, id_argument, owned};
use crate::c_api::c_garrison_followers::model::{FollowerRow, OwnedFollower, ability};
pub use crate::c_api::c_garrison_followers::spell_effects::FollowerTarget;
use crate::c_api::c_garrison_followers::spell_effects::{
    ABILITY, DURABILITY, ITEM_LEVEL, REROLL, XP, XP_SHARE, apply,
};
use crate::c_api::helpers::register_methods;
use crate::c_api::parse_numeric_string;
use crate::lua_api::SimState;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_api::state_types::CursorInfo;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, RustFn, Val};
use sim_base::c_api::garrison_catalogue::target_spell;
use sim_base::c_api::item_spell::item_effects::selected_use_spell;
use sim_base::lua_api::globals::real::usage_errors::{plain_usage_error, usage_error};
use sim_data::garrison_followers::{Ability, TargetSpell};

/// The codes of the follower query. The client has no names for them.
mod follower_code {
    pub const SUCCESS: f64 = 0.0;
    pub const NO_SPELL: f64 = 2.0;
    pub const NEEDS_ABILITY: f64 = 8.0;
    pub const HAS_ABILITY: f64 = 10.0;
    pub const IS_TROOP: f64 = 11.0;
    pub const IS_NO_TROOP: f64 = 12.0;
    pub const FULL_DURABILITY: f64 = 13.0;
}

/// The codes of the two ability queries.
mod ability_code {
    pub const SUCCESS: f64 = 1.0;
    pub const GIVES_NONE: f64 = 2.0;
    pub const NO_SPELL: f64 = 3.0;
    pub const NO_RECORD: f64 = 5.0;
    pub const CURRENT_IS_FIXED: f64 = 6.0;
    pub const CURRENT_IS_TEMPORARY: f64 = 7.0;
    pub const NEW_IS_TEMPORARY: f64 = 8.0;
    pub const OTHER_KIND: f64 = 9.0;
    pub const OTHER_FOLLOWER_TYPE: f64 = 10.0;
    pub const HAS_ABILITY: f64 = 11.0;
}

/// An ability that no other one replaces.
const FIXED: u32 = 16;
/// INFERRED: the item level effects name no follower type. Those with a lower selector are of the followers of
/// Draenor, the others of the champions of the order halls.
const FIRST_CHAMPION_SELECTOR: u32 = 12;
const DRAENOR_FOLLOWER: u32 = 1;
const CHAMPION: u32 = 4;

type Owned = (FollowerRow, OwnedFollower);

pub fn register(state: &mut LuaState) -> LuaResult<()> {
    for (name, function) in GLOBALS {
        LuaApiMut::register_function(state, name, *function)?;
    }
    register_methods(state, "C_Garrison", CALLS)
}

const GLOBALS: &[(&str, RustFn)] = &[
    ("SpellCanTargetGarrisonFollower", spell_follower),
    (
        "SpellCanTargetGarrisonFollowerAbility",
        spell_follower_ability,
    ),
    ("SpellCanTargetGarrisonMission", spell_mission),
    (
        "ItemCanTargetGarrisonFollowerAbility",
        item_follower_ability,
    ),
    ("GetEquipmentNameFromSpell", equipment_name),
    ("GetFollowerTypeIDFromSpell", follower_type),
];

const CALLS: &[(&str, RustFn)] = &[
    ("TargetSpellHasFollowerItemLevelUpgrade", |state| {
        let spell = follower_spell(state)?;
        push_bool(
            state,
            spell.is_some_and(|spell| spell.effects.contains(&ITEM_LEVEL)),
        )
    }),
    ("TargetSpellHasFollowerTemporaryAbility", |state| {
        let given = follower_spell(state)?.and_then(|spell| given_abilities(spell).next());
        push_bool(
            state,
            given.flatten().is_some_and(|(_, row)| is_temporary(row)),
        )
    }),
    ("TargetSpellHasFollowerReroll", reroll),
    ("CanSpellTargetFollowerIDWithAddAbility", can_add_ability),
];

const ABILITY_CAST_USAGE: &str = "Usage: CastSpellOnFollowerAbility(followerID, abilityID)";

/// The spell that waits, if it is for a follower.
fn follower_spell(state: &LuaState) -> LuaResult<Option<&'static TargetSpell>> {
    Ok(waiting_spell(state)?.filter(|spell| spell.on_mission == 0))
}

fn waiting_spell(state: &LuaState) -> LuaResult<Option<&'static TargetSpell>> {
    let sim = borrow_state(state)?;
    let request = sim.pending_target_spell.request();
    Ok(request.and_then(|request| target_spell(request.spell_id)))
}

/// The abilities that the spell gives, with their records.
fn given_abilities(
    spell: &'static TargetSpell,
) -> impl Iterator<Item = Option<(u32, &'static Ability)>> {
    let effects = spell.effects.iter().zip(&spell.values);
    let given = effects.filter(|(effect, _)| **effect == ABILITY);
    given.map(|(_, &id)| ability(id).map(|row| (id, row)))
}

/// The follower of argument 1; any other value is no follower.
fn follower_of_query(state: &LuaState) -> LuaResult<Option<Owned>> {
    owned(state, id_argument(state, 1).unwrap_or(NO_FOLLOWER))
}

/// `SpellCanTargetGarrisonFollower(followerID)`. No argument raises an error.
fn spell_follower(state: &mut LuaState) -> LuaResult<u32> {
    let code = match follower_spell(state)? {
        Some(spell) => check_follower(spell, follower_of_query(state)?.as_ref()),
        None => follower_code::NO_SPELL,
    };
    push_result(state, code == follower_code::SUCCESS, code)
}

/// The first failure in the order of the effects. Without the follower only the temporary ability counts.
fn check_follower(spell: &TargetSpell, follower: Option<&Owned>) -> f64 {
    let effects = spell.effects.iter().zip(&spell.values);
    let mut codes = effects.map(|(&effect, &value)| check_effect(effect, value, follower));
    codes
        .find(|code| *code != follower_code::SUCCESS)
        .unwrap_or(follower_code::SUCCESS)
}

fn check_effect(effect: u32, value: u32, follower: Option<&Owned>) -> f64 {
    if effect == ABILITY && !ability(value).is_some_and(is_temporary) {
        return follower_code::NEEDS_ABILITY;
    }
    let Some((of, own)) = follower else {
        return follower_code::SUCCESS;
    };
    match effect {
        ABILITY if own.abilities.contains(&value) => follower_code::HAS_ABILITY,
        ITEM_LEVEL | XP | XP_SHARE if of.is_troop() => follower_code::IS_TROOP,
        DURABILITY if !of.is_troop() => follower_code::IS_NO_TROOP,
        DURABILITY if own.durability >= of.row.vitality => follower_code::FULL_DURABILITY,
        _ => follower_code::SUCCESS,
    }
}

/// `SpellCanTargetGarrisonFollowerAbility(followerID, garrAbilityID)`. The follower ID is not checked.
fn spell_follower_ability(state: &mut LuaState) -> LuaResult<u32> {
    let Some(current) = numeric(state, 2) else {
        return Err(plain_usage_error(
            state,
            "Usage: SpellCanTargetGarrisonFollowerAbility(followerID, garrAbilityID)",
        ));
    };
    let code = match follower_spell(state)? {
        Some(spell) => check_ability(Some(spell), current, follower_of_query(state)?.as_ref()),
        None => ability_code::NO_SPELL,
    };
    push_result(state, code == ability_code::SUCCESS, code)
}

fn check_ability(
    spell: Option<&'static TargetSpell>,
    current: u32,
    follower: Option<&Owned>,
) -> f64 {
    let current = ability(current);
    if current.is_some_and(|row| row.flags & FIXED != 0) {
        return ability_code::CURRENT_IS_FIXED;
    }
    if current.is_some_and(is_temporary) {
        return ability_code::CURRENT_IS_TEMPORARY;
    }
    let given = spell.into_iter().flat_map(given_abilities);
    let codes = given.map(|given| check_replacement(given, current, follower));
    codes
        .reduce(|first, next| {
            if first == ability_code::SUCCESS {
                next
            } else {
                first
            }
        })
        .unwrap_or(ability_code::GIVES_NONE)
}

fn check_replacement(
    given: Option<(u32, &Ability)>,
    current: Option<&Ability>,
    follower: Option<&Owned>,
) -> f64 {
    let Some((id, new)) = given else {
        return ability_code::NO_RECORD;
    };
    if follower.is_some_and(|(of, _)| of.row.follower_type != new.follower_type) {
        ability_code::OTHER_FOLLOWER_TYPE
    } else if follower.is_some_and(|(_, own)| own.abilities.contains(&id)) {
        ability_code::HAS_ABILITY
    } else if is_temporary(new) {
        ability_code::NEW_IS_TEMPORARY
    } else if current.is_some_and(|current| is_trait(current) != is_trait(new)) {
        ability_code::OTHER_KIND
    } else {
        ability_code::SUCCESS
    }
}

/// `SpellCanTargetGarrisonMission()`. It examines no mission.
fn spell_mission(state: &mut LuaState) -> LuaResult<u32> {
    let waits = waiting_spell(state)?.is_some_and(|spell| spell.on_mission != 0);
    push_bool(state, waits)
}

/// `ItemCanTargetGarrisonFollowerAbility(followerID, garrAbilityID)`: about the item on the cursor. It
/// returns no values without one.
fn item_follower_ability(state: &mut LuaState) -> LuaResult<u32> {
    let current = numeric(state, 2).filter(|_| numeric(state, 1).is_some());
    let Some(current) = current else {
        return Err(plain_usage_error(
            state,
            "Usage: ItemCanTargetGarrisonFollowerAbility(followerID, garrAbilityID)",
        ));
    };
    let Some(item_id) = held_item(&*borrow_state(state)?) else {
        return Ok(0);
    };
    let spell = selected_use_spell(item_id).and_then(|(spell, _)| target_spell(spell));
    let code = check_ability(spell, current, follower_of_query(state)?.as_ref());
    push_result(state, code == ability_code::SUCCESS, code)
}

/// INFERRED: an item ID from `C_Item.PickupItem` has no item object, so it is no item here.
fn held_item(sim: &SimState) -> Option<u32> {
    match sim.cursor_item {
        Some(CursorInfo::Item { item_id, .. }) => Some(item_id),
        _ => None,
    }
}

/// VERIFIED (answer 543): no argument is read, and without such a spell there is no value. INFERRED: the name is
/// the one of the ability that the spell gives.
fn equipment_name(state: &mut LuaState) -> LuaResult<u32> {
    let given = follower_spell(state)?.and_then(|spell| given_abilities(spell).next());
    let Some((_, row)) = given.flatten() else {
        return Ok(0);
    };
    let name = create_string(state, &row.name);
    state.push(name);
    Ok(1)
}

/// VERIFIED (answer 543): one number, or no value without such a spell.
fn follower_type(state: &mut LuaState) -> LuaResult<u32> {
    let Some(kind) = follower_spell(state)?.and_then(follower_type_of) else {
        return Ok(0);
    };
    state.push(Val::Num(f64::from(kind)));
    Ok(1)
}

/// INFERRED: the type in the effect, else the one of its ability or its item levels.
fn follower_type_of(spell: &TargetSpell) -> Option<u32> {
    let effect = *spell.effects.first()?;
    let (named, value) = (spell.follower_types[0], spell.values[0]);
    Some(match effect {
        _ if named != 0 => named,
        ABILITY => ability(value)?.follower_type,
        ITEM_LEVEL if value >= FIRST_CHAMPION_SELECTOR => CHAMPION,
        _ => DRAENOR_FOLLOWER,
    })
}

/// Whether the spell changes abilities at random, then the abilities and the traits. The names of the last two
/// are from the stock caller.
fn reroll(state: &mut LuaState) -> LuaResult<u32> {
    let spell = follower_spell(state)?;
    let selector = spell.and_then(|spell| {
        let index = spell.effects.iter().position(|effect| *effect == REROLL)?;
        Some(spell.values[index])
    });
    let results = [
        selector.is_some(),
        matches!(selector, Some(0 | 1)),
        matches!(selector, Some(0 | 2)),
    ];
    for result in results {
        state.push(Val::Bool(result));
    }
    Ok(3)
}

/// The conditions are UNKNOWN. INFERRED: the spell gives an ability and the follower query has no failure.
fn can_add_ability(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: C_Garrison.CanSpellTargetFollowerIDWithAddAbility(followerID)";
    let follower = owned(state, follower_argument(state, usage)?)?;
    let spell = follower_spell(state)?.filter(|spell| spell.effects.contains(&ABILITY));
    let can = spell.is_some_and(|spell| {
        follower.is_some() && check_follower(spell, follower.as_ref()) == follower_code::SUCCESS
    });
    push_bool(state, can)
}

fn follower_argument(state: &LuaState, usage: &'static str) -> LuaResult<u64> {
    let id = id_argument(state, 1).unwrap_or(NO_FOLLOWER);
    if id == NO_FOLLOWER {
        return Err(usage_error(state, 1, usage));
    }
    Ok(id)
}

/// The target of `CastSpellOnFollower(followerID)`, or none without the follower.
pub fn follower_cast_target(state: &LuaState) -> LuaResult<Option<FollowerTarget>> {
    let id = follower_argument(state, "Usage: CastSpellOnFollower(followerID)")?;
    target_of(state, id, None)
}

/// The target of `CastSpellOnFollowerAbility(followerID, abilityID)`. The ability is checked before the follower.
pub fn ability_cast_target(state: &LuaState) -> LuaResult<Option<FollowerTarget>> {
    let id = follower_argument(state, ABILITY_CAST_USAGE)?;
    let ability_id =
        numeric(state, 2).ok_or_else(|| plain_usage_error(state, ABILITY_CAST_USAGE))?;
    target_of(state, id, Some(ability_id))
}

/// The target of `CastItemSpellOnFollowerAbility(followerID, abilityID)`. The follower is checked before the
/// ability.
pub fn item_cast_target(state: &LuaState) -> LuaResult<Option<FollowerTarget>> {
    let id = follower_argument(state, ABILITY_CAST_USAGE)?;
    if target_of(state, id, None)?.is_none() {
        return Ok(None);
    }
    ability_cast_target(state)
}

fn target_of(
    state: &LuaState,
    db_id: u64,
    ability_id: Option<u32>,
) -> LuaResult<Option<FollowerTarget>> {
    let found = owned(state, db_id)?.is_some();
    Ok(found.then_some(FollowerTarget { db_id, ability_id }))
}

/// The spell that waits for a follower, if one does.
pub fn waiting_follower_spell(state: &LuaState) -> LuaResult<Option<u32>> {
    let waits = follower_spell(state)?.is_some();
    let sim = borrow_state(state)?;
    let request = sim.pending_target_spell.request().filter(|_| waits);
    Ok(request.map(|request| request.spell_id))
}

/// The effects of the cast on the follower.
pub fn apply_to_follower(
    state: &mut LuaState,
    spell_id: u32,
    target: FollowerTarget,
) -> LuaResult<()> {
    match target_spell(spell_id) {
        Some(spell) => apply(state, spell, target),
        None => Ok(()),
    }
}

fn push_bool(state: &mut LuaState, value: bool) -> LuaResult<u32> {
    state.push(Val::Bool(value));
    Ok(1)
}

fn push_result(state: &mut LuaState, success: bool, code: f64) -> LuaResult<u32> {
    state.push(Val::Bool(success));
    state.push(Val::Num(code));
    Ok(2)
}

/// A number or a numeric string. A negative number is no ID of a row.
fn numeric(state: &LuaState, index: i32) -> Option<u32> {
    let number = match stack_val(state, index) {
        Val::Num(number) => Some(number),
        Val::Str(text) => {
            let text = state.gc.string_arena.get(text)?;
            parse_numeric_string(text.data())
        }
        _ => None,
    };
    number.map(|number| number as u32)
}
