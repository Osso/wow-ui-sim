//! Retail guild profession requests. The simulator does not contact a guild server.

use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
        return register_forever(state);
    }
    if !crate::client_profile::is_active_retail_12_1_5() {
        return Ok(());
    }
    use crate::c_api::register_namespace_function_from_r88y as publish;
    // Retail GuildInfoDocumentation.lua:237–263.
    publish(
        state,
        "C_GuildInfo",
        "QueryGuildMemberRecipes",
        request_member_recipes,
    )?;
    publish(
        state,
        "C_GuildInfo",
        "QueryGuildMembersForRecipe",
        request_recipe_members,
    )
}

// Forever GuildInfoDocumentation.lua:261,272. INFERRED shared request model.
fn register_forever(state: &mut LuaState) -> LuaResult<()> {
    use crate::lua_bridge::table_set_rust_fn_static;
    let table = crate::c_api::ensure_namespace(state, "C_GuildInfo")?;
    table_set_rust_fn_static(
        state,
        table,
        "QueryGuildMemberRecipes",
        request_member_recipes,
    )?;
    table_set_rust_fn_static(
        state,
        table,
        "QueryGuildMembersForRecipe",
        request_recipe_members,
    )
}

fn request_member_recipes(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    let skill_line = i32::from_stack(state, 2)?;
    borrow_state_mut(state)?
        .world
        .guild_recipe_member_requests
        .push((guid, skill_line));
    Ok(0)
}

fn request_recipe_members(state: &mut LuaState) -> LuaResult<u32> {
    let skill_line = i32::from_stack(state, 1)?;
    let recipe = i32::from_stack(state, 2)?;
    let level = Option::<i32>::from_stack(state, 3)?;
    let query = (skill_line, recipe, level);
    let resolved = {
        let mut sim = borrow_state_mut(state)?;
        sim.world.guild_recipe_requests.push(query);
        sim.world.guild_recipe_query_results.get(&query).copied()
    };
    let Some(recipe) = resolved else { return Ok(0) };
    state.push(Val::Num(f64::from(recipe)));
    Ok(1)
}
