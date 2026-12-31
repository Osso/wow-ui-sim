//! Cancellation of the player's helpful auras, for `C_UnitAuras`, `C_Spell` and the legacy
//! globals.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::game_data::AuraInfo;
#[cfg(feature = "aura-instance-enumeration")]
use crate::lua_api::globals::auras::collect_filtered_unit_auras as filtered_auras;
use crate::lua_api::globals::real::protected_globals::refused_inside;
use crate::lua_api::globals::real::shapeshift::{change_form, publish_auras};
use crate::lua_api::globals::spellbook_data::split_spell_subtext;
use crate::lua_api::methods::{borrow_state, val_to_string};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let globals = state.global;
    table_set_rust_fn_static(state, globals, "CancelUnitBuff", cancel_unit_buff)?;
    if ACTIVE == ClientProfile::Wrath {
        return Ok(());
    }
    // SpellDocumentation.lua: Retail, Mists, Era and Anniversary 11, Forever 35; legacy globals
    // are called by the selected BuffFrame.lua and Shared/SlashCommands.lua.
    let spells = crate::c_api::ensure_namespace(state, "C_Spell")?;
    table_set_rust_fn_static(state, spells, "CancelSpellByID", cancel_by_spell_id)?;
    table_set_rust_fn_static(state, globals, "CancelSpellByName", cancel_by_spell_name)
}

#[cfg(feature = "aura-instance-cancel")]
pub(super) fn cancel_by_instance(state: &mut LuaState) -> LuaResult<u32> {
    use crate::c_api::unit_aura_access::require_unit_aura_access;

    require_unit_aura_access(state, "C_UnitAuras.CancelAuraByInstanceID")?;
    if refused_inside(state, "C_UnitAuras.CancelAuraByInstanceID")? {
        return Ok(0);
    }
    let unit = String::from_stack(state, 1)?;
    let instance = f64::from_stack(state, 2)? as i32;
    if unit != "player" {
        return Ok(0);
    }
    cancel_matching(state, |aura| aura.aura_instance_id == instance)
}

/// `CancelUnitBuff(unit, index, filter)`. Wrath also has `CancelUnitBuff(unit, name, rank)`:
/// `FrameXML/ChatFrame.lua:1076` and `FrameXML/SecureTemplates.lua:391`.
fn cancel_unit_buff(state: &mut LuaState) -> LuaResult<u32> {
    let value = stack_val(state, 2);
    if ACTIVE == ClientProfile::Wrath && matches!(value, Val::Str(_)) {
        let name = val_to_string(state, value).unwrap_or_default();
        if name.parse::<f64>().is_err() {
            return cancel_by_name_and_rank(state, &name);
        }
    }
    cancel_by_index(state)
}

fn cancel_by_name_and_rank(state: &mut LuaState, name: &str) -> LuaResult<u32> {
    if String::from_stack(state, 1)? != "player" {
        return Ok(0);
    }
    let rank = Option::<String>::from_stack(state, 3)?;
    if refused_inside(state, "CancelUnitBuff")? {
        return Ok(0);
    }
    let (name, rank) = match (&rank, split_spell_subtext(name)) {
        (Some(rank), _) => (name, Some(rank.as_str())),
        (None, Some((base, rank))) => (base.trim_end(), Some(rank)),
        (None, None) => (name, None),
    };
    cancel_matching(state, |aura| {
        aura.name.eq_ignore_ascii_case(name) && rank.is_none_or(|rank| has_rank(aura, rank))
    })
}

fn has_rank(aura: &AuraInfo, rank: &str) -> bool {
    crate::spells::get_spell(aura.spell_id as u32)
        .is_some_and(|spell| spell.subtext.eq_ignore_ascii_case(rank))
}

fn cancel_by_index(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let index = i32::from_stack(state, 2)?;
    let filter = Option::<String>::from_stack(state, 3)?;
    if unit != "player" || index < 1 || refused_inside(state, "CancelUnitBuff")? {
        return Ok(0);
    }
    let auras = filtered_auras(state, &unit, filter.as_deref().unwrap_or("HELPFUL"));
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

/// The list that `UnitAura` indexes on the Classic clients.
#[cfg(not(feature = "aura-instance-enumeration"))]
fn filtered_auras(state: &mut LuaState, unit: &str, filter: &str) -> Vec<AuraInfo> {
    use crate::lua_api::globals::auras::{collect_visible_unit_auras, filter_from_str};

    collect_visible_unit_auras(state, unit, filter_from_str(filter))
}

fn cancel_by_spell_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = crate::c_api::helpers::read_untainted_signed32_argument(
        state,
        1,
        "CancelSpellByID",
        "Usage: C_Spell.CancelSpellByID(spellID)",
    )?;
    cancel_matching(state, |aura| aura.spell_id == id)
}

fn cancel_by_spell_name(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    if refused_inside(state, "CancelSpellByName")? {
        return Ok(0);
    }
    cancel_matching(state, |aura| aura.name.eq_ignore_ascii_case(&name))
}

/// Removes the first buff of the player that matches.
pub(crate) fn cancel_matching(
    state: &mut LuaState,
    matches: impl Fn(&AuraInfo) -> bool,
) -> LuaResult<u32> {
    let index = borrow_state(state)?
        .player
        .buffs
        .iter()
        .position(|aura| aura.is_helpful && matches(aura));
    let Some(index) = index else {
        return Ok(0);
    };
    let auras = change_form(state, |sim| {
        sim.player.buffs.remove(index);
        sim.follow_form_buffs();
    })?;
    publish_auras(state, &auras)?;
    Ok(0)
}
