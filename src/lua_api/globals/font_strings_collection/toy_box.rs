//! C_ToyBox namespace.

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::{borrow_state, create_string, create_string_static};
use crate::lua_bridge::{FromStack, IntoStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

use super::set_global_val;

fn push_toy_info(state: &mut LuaState, tid: f64, name: &str, icon: f64, fanfare: bool) -> u32 {
    let name_val = create_string(state, name);
    state.push(Val::Num(tid));
    state.push(name_val);
    state.push(Val::Num(icon));
    state.push(Val::Bool(false));
    state.push(Val::Bool(fanfare));
    state.push(Val::Num(1.0));
    6
}

fn toy_get_total_displayed(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.world.toys.len() as i32;
    count.into_stack(state)
}

fn toy_get_learned_displayed(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?
        .world
        .toys
        .iter()
        .filter(|toy| toy.is_collected)
        .count() as i32;
    count.into_stack(state)
}

fn toy_get_num_toys(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.world.toys.len() as i32;
    count.into_stack(state)
}

#[cfg(not(collections_api))]
fn toy_get_num_filtered(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.world.toys.len() as i32;
    count.into_stack(state)
}

#[cfg(not(collections_api))]
fn toy_get_from_index(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let item_id = {
        let st = borrow_state(state)?;
        let toy_index = (index - 1) as usize;
        st.world.toys.get(toy_index).map(|toy| toy.item_id as i32)
    };
    match item_id {
        Some(item_id) => item_id.into_stack(state),
        None => (-1i32).into_stack(state),
    }
}

fn toy_get_info(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = u32::from_stack(state, 1)?;
    let info = {
        let st = borrow_state(state)?;
        st.world
            .toys
            .iter()
            .find(|t| t.item_id == item_id)
            .map(|toy| {
                (
                    toy.item_id as f64,
                    toy.name.clone(),
                    toy.icon as f64,
                    st.world.toy_fanfare.needs_fanfare(item_id),
                )
            })
        // Known gap (retail-ui84-toy): the repo has no Toy DB2/catalog
        // data, so only the seeded toy list (`state_defaults::default_toys`)
        // can answer here. Publishing identity for any `get_item` hit would
        // turn non-toy items (e.g. ordinary Hearthstone 6948) into toys.
        // IDs outside the seeded list keep the empty miss below.
    };
    let Some((tid, name, icon, fanfare)) = info else {
        let empty_name = create_string_static(state, "");
        state.push(Val::Num(0.0));
        state.push(empty_name);
        state.push(Val::Num(0.0));
        state.push(Val::Bool(false));
        state.push(Val::Bool(false));
        state.push(Val::Num(0.0));
        return Ok(6);
    };
    Ok(push_toy_info(state, tid, &name, icon, fanfare))
}

fn toy_is_usable(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = i32::from_stack(state, 1)?;
    let usable = borrow_state(state)?
        .world
        .toys
        .iter()
        .find(|t| t.item_id == item_id as u32)
        .map(|t| t.is_usable)
        .unwrap_or(false);
    usable.into_stack(state)
}

fn player_has_toy(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = i32::from_stack(state, 1)?;
    let has_toy = borrow_state(state)?
        .world
        .toys
        .iter()
        .find(|t| t.item_id == item_id as u32)
        .map(|t| t.is_collected)
        .unwrap_or(false);
    has_toy.into_stack(state)
}

fn use_toy(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = i32::from_stack(state, 1)? as u32;
    let can_use = owned_toy_is_usable(state, item_id)?;
    #[cfg(feature = "retail-12-1-5")]
    {
        if can_use && borrow_state(state)?.player.present {
            submit_toy_use(state, item_id)?;
        }
        Ok(0)
    }
    #[cfg(not(feature = "retail-12-1-5"))]
    can_use.into_stack(state)
}

fn owned_toy_is_usable(state: &LuaState, item_id: u32) -> LuaResult<bool> {
    Ok(borrow_state(state)?
        .world
        .toys
        .iter()
        .any(|toy| toy.item_id == item_id && toy.is_collected && toy.is_usable))
}

/// The toy of an action button.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn use_owned_toy(state: &mut LuaState, item_id: u32) -> LuaResult<()> {
    if owned_toy_is_usable(state, item_id)? && borrow_state(state)?.player.present {
        submit_toy_use(state, item_id)?;
    }
    Ok(())
}

/// Send the request, and cast the use spell of a toy that the player has. INFERRED: the cast is the
/// cast of an item that is in no bag.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn submit_toy_use(state: &mut LuaState, item_id: u32) -> LuaResult<u32> {
    borrow_state_mut(state)?.world.last_toy_use_request = Some(item_id);
    if owned_toy_is_usable(state, item_id)? {
        crate::c_api::item_spell::item_cast::cast_toy(state, item_id)?;
    }
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn use_toy_by_name(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let id = resolve_toy_name(state, &name)?;
    // INFERRED for Forever: the named action uses the existing toy eligibility rule.
    #[cfg(feature = "client-wowforever")]
    if !owned_toy_is_usable(state, id)? || !borrow_state(state)?.player.present {
        return Ok(0);
    }
    submit_toy_use(state, id)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn resolve_toy_name(state: &LuaState, name: &str) -> LuaResult<u32> {
    use crate::c_api::item_descriptor::parse_bounded_item_link;
    if name.contains("|Hitem:") {
        return Ok(parse_bounded_item_link(name).map_or(0, |link| link.descriptor.item_id));
    }
    let sim = borrow_state(state)?;
    Ok(sim
        .world
        .toys
        .iter()
        .find(|toy| toy.name.eq_ignore_ascii_case(name))
        .map_or(0, |toy| toy.item_id))
}

fn toy_get_link(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = i32::from_stack(state, 1)?;
    let link = {
        let st = borrow_state(state)?;
        st.world
            .toys
            .iter()
            .find(|t| t.item_id == item_id as u32)
            .and_then(|toy| toy_item_link(&st, toy.item_id, &toy.name))
    };
    match link {
        Some(s) => create_string(state, &s).into_stack(state),
        None => Val::Nil.into_stack(state),
    }
}

// R88h261 VERIFIED older ordinary Toy Box path calls the shared item-link
// formatter. Exact target descriptor and hotfix overrides remain UNKNOWN.
fn toy_item_link(sim: &crate::lua_api::SimState, item_id: u32, name: &str) -> Option<String> {
    use crate::client_profile::ACTIVE;
    if ACTIVE.uses_retail_model() {
        // Preserve the represented toy context; do not invent player fields.
        return crate::c_api::item_spell::item_link_with_fields(
            sim,
            item_id,
            &[0, 0, 0, 0, 0, 0, 0, 1, 0],
        );
    }
    Some(format!(
        "|cff0070dd|Hitem:{item_id}::::::::1:0|h[{name}]|h|r"
    ))
}

fn register_toy_queries(b: TableBuilder) -> LuaResult<TableBuilder> {
    #[cfg(not(collections_api))]
    let b = b
        .set_function("GetNumFilteredToys", toy_get_num_filtered)?
        .set_function("GetToyFromIndex", toy_get_from_index)?;
    b.set_function("GetNumTotalDisplayedToys", toy_get_total_displayed)?
        .set_function("GetNumLearnedDisplayedToys", toy_get_learned_displayed)?
        .set_function("GetNumToys", toy_get_num_toys)?
        .set_function("GetToyInfo", toy_get_info)?
        .set_function("IsToyUsable", toy_is_usable)?
        .set_function("GetToyLink", toy_get_link)
}

fn register_toy_favorites(b: TableBuilder) -> LuaResult<TableBuilder> {
    b.set_function("GetIsFavorite", |state| {
        let item_id = i32::from_stack(state, 1)?;
        let st = borrow_state(state)?;
        let fav = st.world.favorite_toys.contains(&(item_id as u32));
        drop(st);
        fav.into_stack(state)
    })?
    .set_function("HasFavorites", |state| {
        let st = borrow_state(state)?;
        let has = !st.world.favorite_toys.is_empty();
        drop(st);
        has.into_stack(state)
    })?
    .set_function("SetIsFavorite", crate::c_api::c_toy_box_info::set_favorite)
}

fn register_toy_filters(b: TableBuilder) -> LuaResult<TableBuilder> {
    #[cfg(collections_api)]
    return crate::c_api::c_toy_box_filters::register(b);
    #[cfg(not(collections_api))]
    register_toy_type_filter_stubs(register_toy_visibility_filter_stubs(b)?)
}

#[cfg(not(collections_api))]
fn register_toy_visibility_filter_stubs(b: TableBuilder) -> LuaResult<TableBuilder> {
    b.set_function("GetCollectedShown", |state| true.into_stack(state))?
        .set_function("GetUncollectedShown", |state| true.into_stack(state))?
        .set_function("GetUnusableShown", |state| true.into_stack(state))?
        .set_function("SetCollectedShown", |_state| Ok(0))?
        .set_function("SetUncollectedShown", |_state| Ok(0))?
        .set_function("SetUnusableShown", |_state| Ok(0))?
        .set_function("ForceToyRefilter", |_state| Ok(0))
}

#[cfg(not(collections_api))]
fn register_toy_type_filter_stubs(b: TableBuilder) -> LuaResult<TableBuilder> {
    b.set_function("IsExpansionTypeFilterChecked", |state| {
        let _filter_index = i32::from_stack(state, 1)?;
        true.into_stack(state)
    })?
    .set_function("IsSourceTypeFilterChecked", |state| {
        let _filter_index = i32::from_stack(state, 1)?;
        true.into_stack(state)
    })?
    .set_function("SetExpansionTypeFilter", |_state| Ok(0))?
    .set_function("SetSourceTypeFilter", |_state| Ok(0))
}

fn register_toy_box_info(lua: &mut rilua::Lua) -> LuaResult<()> {
    let table = TableBuilder::new(lua.state_mut()).set_function("IsToySourceValid", |state| {
        let source_index = i32::from_stack(state, 1)?;
        (source_index > 0).into_stack(state)
    })?;
    #[cfg(collections_api)]
    let table = crate::c_api::c_toy_box_filters::register_info(table)?;
    #[cfg(not(collections_api))]
    let table = table
        .set_function("IsUsingDefaultFilters", |state| true.into_stack(state))?
        .set_function("SetDefaultFilters", |_state| Ok(0))?;
    let table = crate::c_api::c_toy_box_info::register_fanfare(table)?;
    let table = crate::c_api::journal_collected::register_has_any_toy(table)?;
    let table = table.build();
    set_global_val(lua.state_mut(), "C_ToyBoxInfo", table);
    Ok(())
}

pub fn register_rilua_toy_box(lua: &mut rilua::Lua) -> LuaResult<()> {
    let b = TableBuilder::new(lua.state_mut());
    let b = register_toy_queries(b)?;
    let b = register_toy_favorites(b)?;
    let t = register_toy_filters(b)?.build();
    set_global_val(lua.state_mut(), "C_ToyBox", t);
    register_toy_box_info(lua)?;
    LuaApiMut::register_function(lua, "PlayerHasToy", player_has_toy)?;
    LuaApiMut::register_function(lua, "UseToy", use_toy)?;
    // Forever Mainline/SlashCommandsOverrides.lua:28–33 calls this legacy global.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    LuaApiMut::register_function(lua, "UseToyByName", use_toy_by_name)?;
    Ok(())
}
