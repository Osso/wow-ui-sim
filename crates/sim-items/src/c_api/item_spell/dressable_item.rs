//! `IsDressableItem(itemInfo)`: can the dressing room show this item on the character?
//! `ItemDocumentation.lua:811` of Mists, Era and Anniversary; Wrath `FrameXML/DressUpFrame.lua:3`
//! calls the global. Retail and Forever do not declare it.

use super::c_item::parse_item_id_key;
use crate::c_api::tooltip_getter_args::allowed_when_untainted;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::borrow_state;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;

pub fn is_dressable_item(state: &mut LuaState) -> LuaResult<u32> {
    let value = allowed_when_untainted(state, 1, "IsDressableItem")?;
    if !matches!(value, Val::Num(_) | Val::Str(_)) {
        return Err(plain_usage_error(state, "Usage: IsDressableItem(itemInfo)"));
    }
    let item_id = parse_item_id_key(state, value);
    let dressable = {
        let sim = borrow_state(state)?;
        item_id
            .and_then(|id| sim.item_info(id))
            .is_some_and(|item| is_dressable_type(item.inventory_type))
    };
    state.push(Val::Bool(dressable));
    Ok(1)
}

/// VERIFIED on Mists (clean-room answer 162): every item with an inventory type. An item without a
/// type can still be dressable through its spell effects there; the simulator gives false.
///
/// INFERRED on Retail, PTR and Forever, UNKNOWN on Era, Anniversary and Wrath: every equipment type with a visible model. Neck (2),
/// finger (11), trinket (12), bag (18), ammo (24), quiver (27) and relic (28) have none.
pub(super) fn is_dressable_type(inventory_type: u8) -> bool {
    if ACTIVE == ClientProfile::Mists {
        inventory_type != 0
    } else {
        shows_on_character(inventory_type)
    }
}

fn shows_on_character(inventory_type: u8) -> bool {
    matches!(inventory_type, 1 | 3..=10 | 13..=17 | 19..=23 | 25 | 26)
}

#[cfg(test)]
mod tests {
    use super::shows_on_character;

    #[test]
    fn only_equipment_with_a_model_is_dressable() {
        let hidden: Vec<u8> = (0..=28).filter(|&kind| !shows_on_character(kind)).collect();
        assert_eq!(hidden, [0, 2, 11, 12, 18, 24, 27, 28]);
    }
}
