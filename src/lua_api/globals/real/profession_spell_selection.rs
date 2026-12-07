//! Bounded Retail profession action selection (R88h204).
use crate::lua_api::globals::real::spell_flyout_legacy::{numeric, signed_integer};
use crate::lua_api::globals::spellbook_data;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state_types::crafting::CraftingState;
use crate::lua_bridge::stack_val;
use rilua::{LuaApiMut, LuaResult, Val, vm::state::LuaState};

pub(crate) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "IsSelectedSpellBookItem", selected)?;
    Ok(())
}

fn selected(state: &mut LuaState) -> LuaResult<u32> {
    const INVALID: &str = "IsSelectedSpellBookItem(): Invalid spell slot";
    let first = rilua::table_security::unwrap_secret(state, stack_val(state, 1))
        .map_err(|_| rilua::runtime_error(INVALID))?;
    if !matches!(first, Val::Num(_) | Val::Str(_)) {
        return Err(rilua::runtime_error(INVALID));
    }
    let second = stack_val(state, 2);
    if let Some(number) = numeric(state, first)
        && matches!(second, Val::Num(_) | Val::Str(_))
    {
        return selected_numeric_slot(state, number, second);
    }
    // The native locale/secondary-text variant store is not supplied. A missing
    // name lookup publishes zero results. Do not use numeric input as a spell ID.
    Ok(0)
}

fn selected_numeric_slot(state: &mut LuaState, number: f64, bank: Val) -> LuaResult<u32> {
    let slot = signed_integer(number)?;
    let pet_bank = match bank {
        Val::Str(reference) => state
            .gc
            .string_arena
            .get(reference)
            .is_some_and(|value| value.data() == b"pet"),
        _ => false,
    };
    // The existing adapter has only a contiguous player spell bank, no
    // ordered pet bank. Do not reinterpret the unordered pet spell set.
    let Some((_, entry, _)) = spellbook_data::player_slot(state, slot).filter(|_| !pet_bank) else {
        return Ok(0);
    };
    let selected = {
        let sim = borrow_state(state)?;
        !sim.screen_kind.is_glue() && selects_profession_spell(&sim.crafting, entry.spell_id)
    };
    state.push(Val::Bool(selected));
    Ok(1)
}

fn selects_profession_spell(crafting: &CraftingState, spell_id: u32) -> bool {
    // SpellEffect index 0, difficulty 0: 2018 and 2656 have effect 47;
    // 2575 has effect 33 despite also being associated with Mining.
    if !matches!(spell_id, 2018 | 2656) {
        return false;
    }
    let Some(skill_line) = spellbook_data::profession_skill_line_for_spell(spell_id) else {
        return false;
    };
    let base = !crafting.profession_selection_context
        && Some(skill_line) == crafting.active_base_profession_id;
    base || Some(skill_line) == crafting.secondary_profession_selection_skill_line
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profession_selection_respects_context_and_effect() {
        let mut crafting = CraftingState {
            active_base_profession_id: Some(164),
            secondary_profession_selection_skill_line: Some(186),
            ..Default::default()
        };
        assert!(selects_profession_spell(&crafting, 2018));
        assert!(selects_profession_spell(&crafting, 2656));
        assert!(!selects_profession_spell(&crafting, 2575));
        crafting.profession_selection_context = true;
        assert!(!selects_profession_spell(&crafting, 2018));
        assert!(selects_profession_spell(&crafting, 2656));
    }
}
