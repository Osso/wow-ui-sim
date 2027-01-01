//! The troop classes of the player with their limits.
//!
//! VERIFIED (answer 523-E): arguments, results and field names. INFERRED: which classes are listed
//! and where icon and description come from.

use super::identity::player_is_horde;
use super::model::FollowerRow;
use crate::c_api::garrison_catalogue;
use crate::c_api::garrison_values::required_id;
use crate::c_api::helpers::allocate_lua_value_from_json;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn};
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub(super) const CALLS: &[(&str, RustFn)] = &[
    ("GetClassSpecCategoryInfo", class_categories),
    ("RequestClassSpecCategoryInfo", request_categories),
];

fn is_follower_type(id: u32) -> bool {
    garrison_catalogue::followers().is_some_and(|rows| rows.follower_types.contains_key(&id))
}

fn class_categories(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: C_Garrison.GetClassSpecCategoryInfo(garrFollowerType)";
    let follower_type = required_id(state, usage)?;
    if !is_follower_type(follower_type) {
        return Ok(0);
    }
    let categories = limited_classes(state, follower_type)?;
    let list = allocate_lua_value_from_json(state, &Value::Array(categories));
    state.push(list);
    Ok(1)
}

/// The classes with a limit that the player has followers of.
fn limited_classes(state: &LuaState, follower_type: u32) -> LuaResult<Vec<Value>> {
    let horde = player_is_horde(state)?;
    let sim = borrow_state(state)?;
    let mut classes: BTreeMap<u32, (FollowerRow, u32)> = BTreeMap::new();
    for own in &sim.garrison_followers.owned {
        let row = FollowerRow::find(own.follower_id, horde);
        if let Some(of) = row.filter(|of| of.row.follower_type == follower_type) {
            let class = classes.entry(of.side.class_spec_id).or_insert((of, 0));
            class.1 += 1;
        }
    }
    let entries = classes.into_values();
    Ok(entries.filter_map(category).collect())
}

fn category((of, count): (FollowerRow, u32)) -> Option<Value> {
    let limit = of.class_spec()?.limit;
    (limit > 0).then(|| {
        json!({
            "classSpec": of.side.class_spec_id,
            "limit": limit,
            "count": count,
            "icon": of.side.icon,
            "name": of.class_name().unwrap_or_default(),
            "description": of.row.flavor_text,
        })
    })
}

fn request_categories(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: C_Garrison.RequestClassSpecCategoryInfo(garrFollowerTypeID)";
    if is_follower_type(required_id(state, usage)?) {
        dispatch_event_now(state, "GARRISON_FOLLOWER_CATEGORIES_UPDATED", &[])?;
    }
    Ok(0)
}
