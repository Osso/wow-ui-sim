//! Host-declared Maw power strings; no native catalog or acquisition.
//! INFERRED nullable atlas, zero-result link misses, public outputs, strict public
//! identifier representations, and conservative secret rejection; not native parity.

use std::collections::HashMap;

use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

#[derive(Default)]
pub struct MawPowers {
    /// Exact host-declared atlas strings keyed by resolved spell ID; empty by default.
    pub border_atlases: HashMap<u32, String>,
    /// Exact host-declared links keyed by resolved spell ID; empty by default.
    pub links: HashMap<u32, String>,
    /// Host-declared rarity IDs keyed by resolved spell ID; paired with `border_atlases`.
    pub rarity_ids: HashMap<u32, u32>,
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = super::ensure_namespace(state, "C_Spell")?;
    #[cfg(not(feature = "maw-power-rarity-info"))]
    table_set_rust_fn_static(
        state,
        namespace,
        "GetMawPowerBorderAtlasBySpellID",
        get_maw_power_border_atlas_by_spell_id,
    )?;
    // Suppress synthetic lookup until the original deprecation addon adds its wrapper.
    #[cfg(feature = "maw-power-rarity-info")]
    super::mark_namespace_keys_removed(state, namespace, &["GetMawPowerBorderAtlasBySpellID"]);
    #[cfg(feature = "maw-power-rarity-info")]
    table_set_rust_fn_static(
        state,
        namespace,
        "GetMawPowerRarityInfoBySpellID",
        get_maw_power_rarity_info_by_spell_id,
    )?;
    // Forever 70707 SpellDocumentation.lua:172.
    #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
    table_set_rust_fn_static(
        state,
        namespace,
        "GetMawPowerLinkBySpellID",
        get_maw_power_link_by_spell_id,
    )?;
    Ok(())
}

#[cfg(not(feature = "maw-power-rarity-info"))]
fn get_maw_power_border_atlas_by_spell_id(state: &mut LuaState) -> LuaResult<u32> {
    let atlas = match super::c_spell::read_public_spell_identifier_at(
        state,
        1,
        "C_Spell.GetMawPowerBorderAtlasBySpellID",
    )? {
        Some(spell_id) => borrow_state(state)?
            .maw_powers
            .border_atlases
            .get(&spell_id)
            .cloned(),
        None => None,
    };
    // INFERRED from the retired nil shim and cached deprecated rarity-atlas wrapper.
    let result = atlas.map_or(rilua::Val::Nil, |atlas| create_string(state, &atlas));
    state.push(result);
    Ok(1)
}

/// INFERRED: a spell needs both a rarity ID and a border atlas; either miss returns
/// nothing (MayReturnNothing with two nonnil returns).
#[cfg(feature = "maw-power-rarity-info")]
fn get_maw_power_rarity_info_by_spell_id(state: &mut LuaState) -> LuaResult<u32> {
    let info = match super::c_spell::read_public_spell_identifier_at(
        state,
        1,
        "C_Spell.GetMawPowerRarityInfoBySpellID",
    )? {
        Some(spell_id) => {
            let sim = borrow_state(state)?;
            let powers = &sim.maw_powers;
            powers
                .rarity_ids
                .get(&spell_id)
                .zip(powers.border_atlases.get(&spell_id))
                .map(|(rarity_id, atlas)| (*rarity_id, atlas.clone()))
        }
        None => None,
    };
    let Some((rarity_id, atlas)) = info else {
        return Ok(0);
    };
    let atlas = create_string(state, &atlas);
    state.push(rilua::Val::Num(f64::from(rarity_id)));
    state.push(atlas);
    Ok(2)
}

#[cfg(feature = "client-wowforever")]
pub(crate) fn register_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    builder.set_function("SetMawPowerLink", set_maw_power_link)
}

#[cfg(feature = "client-wowforever")]
fn set_maw_power_link(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::{FromStack, stack_val};
    let id = super::helpers::validate_supplied_relation_id(
        stack_val(state, 1),
        "SetMawPowerLink: expected spell ID",
    )?
    .filter(|id| *id > 0)
    .ok_or_else(|| rilua::runtime_error("SetMawPowerLink: expected positive integer spell ID"))?;
    let link = String::from_stack(state, 2)?;
    crate::lua_api::methods::borrow_state_mut(state)?
        .maw_powers
        .links
        .insert(id as u32, link);
    Ok(0)
}

#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
fn get_maw_power_link_by_spell_id(state: &mut LuaState) -> LuaResult<u32> {
    let link = match super::c_spell::read_public_spell_identifier_at(
        state,
        1,
        "C_Spell.GetMawPowerLinkBySpellID",
    )? {
        Some(spell_id) => borrow_state(state)?
            .maw_powers
            .links
            .get(&spell_id)
            .cloned(),
        None => None,
    };
    // INFERRED zero-result miss from MayReturnNothing with a nonnil cstring return.
    let Some(link) = link else {
        return Ok(0);
    };
    let result = create_string(state, &link);
    state.push(result);
    Ok(1)
}
