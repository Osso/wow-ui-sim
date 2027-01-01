//! The argument of `SpellTargetItem`.

use super::item_name_lookup::owned_item_ids;
use super::item_use_by_name::find_usable_copy;
use super::parse_prefixed_id;
use crate::lua_api::SimState;
use crate::lua_api::methods::{borrow_state, val_to_string};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// The item that `SpellTargetItem` means: an item ID, a link or a part of the name of an item that the player
/// wears or carries (VERIFIED, clean room 541, 8; INFERRED: a worn item counts too). The outer value is `None` for
/// an argument of the wrong kind.
pub(crate) fn spell_target_item_id(state: &LuaState, value: Val) -> LuaResult<Option<Option<u32>>> {
    let sim = borrow_state(state)?;
    let has = |id: u32| find_usable_copy(&sim, id).is_some();
    let text = match value {
        Val::Num(number) => return Ok(Some(Some(number as i64 as u32).filter(|&id| has(id)))),
        Val::Str(_) => val_to_string(state, value).unwrap_or_default(),
        _ => return Ok(None),
    };
    let id = if text.contains("item:") {
        parse_prefixed_id(&text, "item")
    } else if let Ok(number) = text.trim().parse::<f64>() {
        Some(number as i64 as u32)
    } else {
        owned_item_with_name_part(&sim, &text, has)
    };
    Ok(Some(id.filter(|&id| has(id))))
}

/// The first item that `accepts` with `part` in its name. VERIFIED for `SpellTargetItem` (clean room 541, 8): a
/// part of the name is enough. INFERRED: it ignores ASCII case, and the order of the items.
fn owned_item_with_name_part(
    sim: &SimState,
    part: &str,
    accepts: impl Fn(u32) -> bool,
) -> Option<u32> {
    let part = part.to_ascii_lowercase();
    owned_item_ids(sim).into_iter().find(|&id| {
        let named = sim
            .item_info(id)
            .is_some_and(|item| item.name.to_ascii_lowercase().contains(&part));
        named && accepts(id)
    })
}
