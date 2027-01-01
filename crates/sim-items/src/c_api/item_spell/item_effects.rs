//! Item-effect catalog selection for item spell queries.

use crate::client_profile::ACTIVE;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
pub(super) use sim_base::c_api::item_spell::item_effects::ItemEffect;
pub(crate) use sim_base::c_api::item_spell::item_effects::LEARN_TRIGGER;
#[cfg(all(modern_retail_api, not(feature = "client-wrath")))]
pub(super) use sim_base::c_api::item_spell::item_effects::effects_of;
pub(super) use sim_base::c_api::item_spell::item_effects::selected_use_effect;
pub(crate) use sim_base::c_api::item_spell::item_effects::selected_use_spell;
use sim_data::item_enchants::ENCHANT_SPELLS;

fn equipped_enchant_spell(
    state: &LuaState,
    item: u32,
) -> LuaResult<Option<(u32, Option<&'static str>)>> {
    let sim = borrow_state(state)?;
    let mut equipment: Vec<_> = sim.player.equipped_items.iter().collect();
    equipment.sort_unstable_by_key(|(slot, _)| *slot);
    let Some((_, owned)) = equipment
        .into_iter()
        .find(|(_, owned)| owned.item_id == item)
    else {
        return Ok(None);
    };
    let Ok(index) = ENCHANT_SPELLS.binary_search_by_key(&owned.enchant_id(), |entry| entry.0)
    else {
        return Ok(None);
    };
    let (_, spell, name) = ENCHANT_SPELLS[index];
    Ok((spell != 0).then_some((spell, name)))
}

pub fn selected_item_spell(
    state: &LuaState,
    item: u32,
) -> LuaResult<Option<(u32, Option<&'static str>)>> {
    match selected_use_spell(item) {
        Some(selection) => Ok(Some(selection)),
        None if ACTIVE.uses_retail_model() => equipped_enchant_spell(state, item),
        None => Ok(None),
    }
}

pub fn get_item_spell(state: &mut LuaState) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    if !matches!(value, Val::Num(_) | Val::Str(_)) {
        return Err(runtime_error("C_Item.GetItemSpell: expected itemInfo"));
    }
    let Some(item) = super::parse_item_id_key(state, value) else {
        return Ok(0);
    };
    let Some((spell, Some(name))) = selected_item_spell(state, item)? else {
        return Ok(0);
    };
    let name = create_string(state, name);
    state.push(name);
    state.push(Val::Num(spell as f64));
    Ok(2)
}
