use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::game_data::AuraInfo;
use crate::lua_api::globals::auras::collect_filtered_unit_auras;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::LuaResult;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};

pub(super) fn register(state: &mut LuaState, auras: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, auras, "CancelAuraByInstanceID", cancel_by_instance)?;
    if !matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
        return Ok(());
    }
    // SpellDocumentation.lua: Retail 11, Forever 35; legacy globals are
    // called by the selected BuffFrame.lua and Shared/SlashCommands.lua.
    let spells = crate::c_api::ensure_namespace(state, "C_Spell")?;
    table_set_rust_fn_static(state, spells, "CancelSpellByID", cancel_by_spell_id)?;
    let globals = state.global;
    table_set_rust_fn_static(state, globals, "CancelSpellByName", cancel_by_spell_name)?;
    table_set_rust_fn_static(state, globals, "CancelUnitBuff", cancel_by_index)
}

fn cancel_by_instance(state: &mut LuaState) -> LuaResult<u32> {
    use crate::c_api::unit_aura_access::require_unit_aura_access;

    require_unit_aura_access(state, "C_UnitAuras.CancelAuraByInstanceID")?;
    let unit = String::from_stack(state, 1)?;
    let instance = f64::from_stack(state, 2)? as i32;
    if unit != "player" {
        return Ok(0);
    }
    cancel_matching(state, |aura| aura.aura_instance_id == instance)
}

fn cancel_by_index(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let index = i32::from_stack(state, 2)?;
    let filter = Option::<String>::from_stack(state, 3)?;
    if unit != "player" || index < 1 {
        return Ok(0);
    }
    let auras = collect_filtered_unit_auras(state, &unit, filter.as_deref().unwrap_or("HELPFUL"));
    let Some(aura) = auras
        .get((index - 1) as usize)
        .filter(|aura| aura.is_helpful)
    else {
        return Ok(0);
    };
    cancel_matching(state, |candidate| {
        candidate.aura_instance_id == aura.aura_instance_id
    })
}

fn cancel_by_spell_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    cancel_matching(state, |aura| aura.spell_id == id)
}

fn cancel_by_spell_name(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    cancel_matching(state, |aura| aura.name.eq_ignore_ascii_case(&name))
}

fn cancel_matching(state: &mut LuaState, matches: impl Fn(&AuraInfo) -> bool) -> LuaResult<u32> {
    let index = borrow_state(state)?
        .player
        .buffs
        .iter()
        .position(|aura| aura.is_helpful && matches(aura));
    let Some(index) = index else {
        return Ok(0);
    };
    let removed = borrow_state_mut(state)?.player.buffs.remove(index);
    let update =
        crate::c_api::unit_aura_access::removal_payload(state, &[removed.aura_instance_id])?;
    let unit = create_string(state, "player");
    fire_named_event_state(state, "UNIT_AURA", &[unit, update]);
    Ok(0)
}
