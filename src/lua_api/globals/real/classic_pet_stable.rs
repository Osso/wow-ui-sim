//! `GetStablePetInfo` of the Mists, Era and Anniversary pet stable windows, over
//! the slot records that `A_Admin.SetStablePetInfo` supplies. Wrath has its own
//! in `wrath_globals`.

use crate::client_profile::ACTIVE;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetStablePetInfo", get_stable_pet_info)
}

/// `icon, name, level, family` and a fifth value: the loyalty on Era and
/// Anniversary (`Classic/PetStable.lua:81`), the talent tree on Mists
/// (`Cata/PetStable.lua:114`). Nothing for an empty or unsupplied slot.
fn get_stable_pet_info(state: &mut LuaState) -> LuaResult<u32> {
    let slot = u32::from_stack(state, 1)?;
    let pet = borrow_state(state)?
        .stable_pet_slots
        .get(&slot)
        .and_then(Clone::clone);
    let Some(pet) = pet else {
        return Ok(0);
    };
    let fifth = if ACTIVE.is_vanilla_client() {
        "loyaltyName"
    } else {
        "specialization"
    };
    state.push(Val::Num(pet.number_field("icon")));
    push_text(state, pet.text_field("name"));
    state.push(Val::Num(pet.number_field("level")));
    push_text(state, pet.text_field("familyName"));
    push_text(state, pet.text_field(fifth));
    Ok(5)
}

fn push_text(state: &mut LuaState, text: &str) {
    let value = create_string(state, text);
    state.push(value);
}
