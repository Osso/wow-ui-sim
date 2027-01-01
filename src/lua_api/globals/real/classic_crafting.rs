use crate::c_api::classic_professions;
use crate::c_api::classic_professions::Making;
use crate::c_api::classic_professions::catalog::Recipe;
use crate::lua_api::globals::combat_verbs::{
    cast_recipe, refuse_recipe_during_cast, reserve_cast_id,
};
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_base::lua_api::globals::real::classic_crafting::making;
use sim_base::lua_api::globals::real::classic_crafting::publish_repeat_count;
use sim_items::lua_api::globals::real::classic_crafting::publish_crafted;
use sim_items::lua_api::globals::real::classic_crafting::refuse;
use sim_items::lua_api::globals::real::classic_crafting::replace_count;

/// `DoTradeSkill`. VERIFIED on Mists (clean room request 635): the reagents limit the count, and the
/// recipe whose cast runs gets the new count without another cast.
pub(super) fn craft_trade_skill(
    state: &mut LuaState,
    recipe: &'static Recipe,
    count: u32,
) -> LuaResult<()> {
    let count = count.min(classic_professions::available(
        &*borrow_state(state)?,
        recipe,
    ));
    if replace_count(state, recipe, count)? || craft(state, recipe, count, "TRADE_SKILL_UPDATE")? {
        publish_repeat_count(state);
    }
    Ok(())
}

/// Start `count` casts of the recipe, one after the other. Returns whether the first one started.
pub(super) fn craft(
    state: &mut LuaState,
    recipe: &'static Recipe,
    count: u32,
    window_event: &'static str,
) -> LuaResult<bool> {
    if refuse_recipe_during_cast(state, recipe.spell)? || refuse(state, recipe)? {
        return Ok(false);
    }
    start(state, recipe, count.saturating_sub(1), window_event)?;
    Ok(true)
}

fn start(
    state: &mut LuaState,
    recipe: &'static Recipe,
    repeats: u32,
    window_event: &'static str,
) -> LuaResult<()> {
    let cast_id = reserve_cast_id(state)?;
    borrow_state_mut(state)?.classic_professions.making = Some(Making {
        cast_id,
        recipe,
        repeats,
        window_event,
    });
    if !cast_recipe(state, cast_id, recipe.spell)? {
        finish_cast(state, cast_id)?;
    }
    Ok(())
}

/// The cast is complete: make the item, then start the next cast of the request.
pub(crate) fn finish_cast(state: &mut LuaState, cast_id: u32) -> LuaResult<()> {
    let Some(Making {
        recipe,
        window_event,
        ..
    }) = making(&*borrow_state(state)?, cast_id)
    else {
        return Ok(());
    };
    // The bags can change during the cast.
    if refuse(state, recipe)? {
        return Ok(());
    }
    let crafted = classic_professions::craft(&mut *borrow_state_mut(state)?, recipe);
    if let Some(crafted) = crafted {
        publish_crafted(state, recipe, crafted, window_event)?;
    }
    start_next(state, cast_id)
}

/// A callback of the craft can stop the repeat, start another cast, or use the reagents.
fn start_next(state: &mut LuaState, cast_id: u32) -> LuaResult<()> {
    let next = {
        let sim = borrow_state(state)?;
        making(&sim, cast_id).filter(|making| {
            making.repeats > 0
                && sim.casting.is_none()
                && classic_professions::available(&sim, making.recipe) > 0
        })
    };
    let Some(next) = next else {
        return Ok(());
    };
    if refuse(state, next.recipe)? {
        return Ok(());
    }
    start(state, next.recipe, next.repeats - 1, next.window_event)?;
    publish_repeat_count(state);
    Ok(())
}
