//! Retail guild profession requests. The simulator does not contact a guild server.

#[cfg(modern_retail_api)]
use crate::event::Event;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    #[cfg(modern_retail_api)]
    register_reply_globals(state)?;
    if !crate::client_profile::registers_retail_12_1_models() {
        return register_requests(state);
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

// Forever GuildInfoDocumentation.lua:261,272; classic :215,226. INFERRED shared request model.
fn register_requests(state: &mut LuaState) -> LuaResult<()> {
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
        let resolved = sim.world.guild_recipe_query_results.get(&query).copied();
        #[cfg(modern_retail_api)]
        {
            sim.world.active_guild_recipe = resolved.map(|recipe| (skill_line, recipe));
            // The stock list compares the reply with the recipe that this call returns, so the event comes later.
            if resolved.is_some() {
                sim.events.push(Event {
                    name: "GUILD_RECIPE_KNOWN_BY_MEMBERS".to_string(),
                    args: Vec::new(),
                });
            }
        }
        resolved
    };
    let Some(recipe) = resolved else { return Ok(0) };
    state.push(Val::Num(f64::from(recipe)));
    Ok(1)
}

#[cfg(modern_retail_api)]
fn register_reply_globals(state: &mut LuaState) -> LuaResult<()> {
    use crate::lua_bridge::table_set_rust_fn_static;
    table_set_rust_fn_static(
        state,
        state.global,
        "GetGuildRecipeInfoPostQuery",
        recipe_reply,
    )?;
    table_set_rust_fn_static(state, state.global, "GetGuildRecipeMember", recipe_member)
}

#[cfg(modern_retail_api)]
fn recipe_reply(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::methods::borrow_state;
    let reply = {
        let sim = borrow_state(state)?;
        sim.world.active_guild_recipe.map(|key| {
            let count = sim.world.guild_recipe_members.get(&key).map_or(0, Vec::len);
            (key.0, key.1, count)
        })
    };
    let Some((skill_line, recipe, count)) = reply else {
        state.push(Val::Nil);
        state.push(Val::Nil);
        state.push(Val::Num(0.0));
        return Ok(3);
    };
    state.push(Val::Num(f64::from(skill_line)));
    state.push(Val::Num(f64::from(recipe)));
    state.push(Val::Num(count as f64));
    Ok(3)
}

#[cfg(modern_retail_api)]
fn recipe_member(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::methods::{borrow_state, create_string};
    let Some(index) = u32::from_stack(state, 1)?.checked_sub(1) else {
        return Ok(0);
    };
    let member = {
        let sim = borrow_state(state)?;
        sim.world
            .active_guild_recipe
            .and_then(|key| sim.world.guild_recipe_members.get(&key))
            .and_then(|members| members.get(index as usize))
            .cloned()
    };
    let Some(member) = member else { return Ok(0) };
    for text in [
        member.display_name,
        member.full_name,
        member.class_file_name,
    ] {
        let value = create_string(state, &text);
        state.push(value);
    }
    state.push(Val::Bool(member.online));
    Ok(4)
}
