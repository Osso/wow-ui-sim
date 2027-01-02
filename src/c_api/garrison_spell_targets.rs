//! The casts on garrison followers. VERIFIED (clean room answer 523-E): the errors and the results. INFERRED: the
//! spells have no cast time, so the follower changes at once.

use crate::lua_api::game_data::CastItem;
use crate::lua_api::globals::combat_verbs::cast_item_spell;
use crate::lua_api::globals::combat_verbs::targeting_cursor::cast_waiting;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state_types::CursorInfo;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val};
use sim_base::c_api::item_spell::item_effects::selected_use_spell;
use sim_base::lua_api::globals::inventory_verbs::cancel_cursor_payload;
use sim_quests::c_api::garrison_spell_targets::{
    FollowerTarget, ability_cast_target, apply_to_follower, follower_cast_target, item_cast_target,
    waiting_follower_spell,
};

const CALLS: &[(&str, RustFn)] = &[
    ("CastSpellOnFollower", |state| {
        let target = follower_cast_target(state)?;
        cast_on(state, target)
    }),
    ("CastSpellOnFollowerAbility", |state| {
        let target = ability_cast_target(state)?;
        cast_on(state, target)
    }),
    ("CastItemSpellOnFollowerAbility", cast_item),
];

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    sim_quests::c_api::garrison_spell_targets::register(state)?;
    super::helpers::register_methods(state, "C_Garrison", CALLS)
}

/// No values without the follower, and false if no spell waits for one.
fn cast_on(state: &mut LuaState, target: Option<FollowerTarget>) -> LuaResult<u32> {
    let Some(target) = target else {
        return Ok(0);
    };
    let spell_id = waiting_follower_spell(state)?;
    if let Some(spell_id) = spell_id {
        cast_waiting(state, None)?;
        apply_to_follower(state, spell_id, target)?;
    }
    state.push(Val::Bool(spell_id.is_some()));
    Ok(1)
}

/// The use spell of the item on the cursor. The item leaves the cursor although the cast fails.
fn cast_item(state: &mut LuaState) -> LuaResult<u32> {
    let Some(target) = item_cast_target(state)? else {
        return Ok(0);
    };
    let held = match &borrow_state(state)?.cursor_item {
        Some(CursorInfo::Item {
            item_id,
            owned_identity,
            ..
        }) => CastItem {
            item_id: *item_id,
            identity: *owned_identity,
        },
        _ => return Ok(0),
    };
    let spell = selected_use_spell(held.item_id);
    cancel_cursor_payload(state)?;
    let Some((spell_id, _)) = spell else {
        state.push(Val::Bool(false));
        return Ok(1);
    };
    cast_item_spell(state, spell_id, held, None)?;
    cast_on(state, Some(target))
}
