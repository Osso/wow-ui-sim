//! INFERRED: supplied spell appearance records and Camelot toggle observations.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::{borrow_state, create_table};
use crate::lua_bridge::FromStack;
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
use crate::lua_bridge::TableBuilder;
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
use rilua::runtime_error;
use rilua::{LuaResult, Val, vm::state::LuaState};
use std::collections::HashMap;

#[derive(Debug, Default)]
pub(crate) struct SpellPresentation {
    appearances: HashMap<u32, Vec<u32>>,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    toggles: std::collections::HashSet<(String, u32)>,
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    let builder = builder.set_function("SetSpellModifiedAppearances", supply_appearances)?;
    #[cfg(feature = "client-wowforever")]
    let builder = builder.set_function("SetSpellToggled", supply_toggle)?;
    Ok(builder)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn supply_appearances(state: &mut LuaState) -> LuaResult<u32> {
    let spell = u32::from_stack(state, 1)?;
    let json = String::from_stack(state, 2)?;
    let appearances: Vec<u32> = serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("invalid spell appearance IDs: {error}")))?;
    borrow_state_mut(state)?
        .spell_presentation
        .appearances
        .insert(spell, appearances);
    Ok(0)
}

pub(super) fn get_modified_appearances(state: &mut LuaState) -> LuaResult<u32> {
    let spell = u32::from_stack(state, 1)?;
    let ids = borrow_state(state)?
        .spell_presentation
        .appearances
        .get(&spell)
        .cloned()
        .unwrap_or_default();
    let result = create_table(state);
    state.push(result);
    for (index, id) in ids.into_iter().enumerate() {
        crate::c_api::helpers::set_table_array(
            state,
            result,
            index as i64 + 1,
            Val::Num(id.into()),
        );
    }
    Ok(1)
}

#[cfg(feature = "client-wowforever")]
fn supply_toggle(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?.to_ascii_lowercase();
    let spell = u32::from_stack(state, 2)?;
    let active = bool::from_stack(state, 3)?;
    let mut sim = borrow_state_mut(state)?;
    if active {
        sim.spell_presentation.toggles.insert((unit, spell));
    } else {
        sim.spell_presentation.toggles.remove(&(unit, spell));
    }
    Ok(0)
}

pub(super) fn is_active_spell(state: &mut LuaState) -> LuaResult<u32> {
    let spell = super::read_public_spell_identifier_at(state, 1, "C_Spell.IsActiveSpell")?;
    let unit = Option::<String>::from_stack(state, 2)?;
    let active = {
        let sim = borrow_state(state)?;
        spell.is_some_and(|id| {
            let token = unit.as_deref().unwrap_or_else(|| {
                if sim.pet_spells.contains(&id) {
                    "pet"
                } else {
                    "player"
                }
            });
            sim.spell_presentation
                .toggles
                .contains(&(token.to_ascii_lowercase(), id))
        })
    };
    state.push(Val::Bool(active));
    Ok(1)
}
