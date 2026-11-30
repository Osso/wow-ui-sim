//! Host-supplied advancement readings; no unsupplied native policy is inferred.
use super::{borrow_state_mut, project, read_input, register_methods};
use crate::lua_bridge::FromStack;
#[cfg(feature = "client-retail")]
use crate::lua_bridge::TableBuilder;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct AdvancementReadings {
    deactivatable_essence_milestones: BTreeSet<u32>,
    usable_essence_count: f64,
    profession_child_skill_line_id: f64,
    base_skill_line_recipe_ids: BTreeSet<u32>,
    trait_variations_by_system: BTreeMap<u32, f64>,
    soulbinds_with_installed_conduits: BTreeSet<u32>,
    garrison_talent_points_by_tree: BTreeMap<u32, f64>,
    gear_sequence_levels_by_keystone_level: BTreeMap<u32, f64>,
    illusion_eligible_appearance_ids: BTreeSet<u32>,
}

pub(super) fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let readings = read_input(state)?;
    borrow_state_mut(state)?
        .scenario_observations
        .advancement_readings = readings;
    Ok(0)
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    register_azeriteessence(state)?;
    register_tradeskillui(state)?;
    register_traits(state)?;
    register_soulbinds(state)?;
    register_garrison(state)?;
    register_mythicplus(state)?;
    register_transmogcollection(state)?;
    Ok(())
}

fn register_azeriteessence(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_AzeriteEssence",
        &[
            // Retail AzeriteEssenceDocumentation.lua:38; Forever AzeriteEssenceDocumentation.lua:38.
            ("CanDeactivateEssence", deactivatable_essence_milestones),
            // Retail AzeriteEssenceDocumentation.lua:179; Forever AzeriteEssenceDocumentation.lua:179.
            ("GetNumUsableEssences", usable_essence_count),
        ],
    )
}

fn register_tradeskillui(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_TradeSkillUI",
        &[
            // Retail TradeSkillUIDocumentation.lua:439; Forever TradeSkillUIDocumentation.lua:454.
            (
                "GetProfessionChildSkillLineID",
                profession_child_skill_line_id,
            ),
            // Retail TradeSkillUIDocumentation.lua:970; Forever TradeSkillUIDocumentation.lua:985.
            ("IsRecipeInBaseSkillLine", base_skill_line_recipe_ids),
        ],
    )
}

fn register_traits(state: &mut LuaState) -> LuaResult<()> {
    #[cfg(feature = "client-retail")]
    register_methods(
        state,
        "C_Traits",
        &[("HasValidInspectData", has_valid_inspect_data)],
    )?;
    register_methods(
        state,
        "C_Traits",
        &[
            // Retail SharedTraitsDocumentation.lua:216; Forever SharedTraitsDocumentation.lua:216.
            ("GetConfigVariationID", trait_variations_by_system),
        ],
    )
}

fn register_soulbinds(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_Soulbinds",
        &[
            // Retail SoulbindsDocumentation.lua:388; Forever SoulbindsDocumentation.lua:388.
            (
                "HasAnyInstalledConduitInSoulbind",
                soulbinds_with_installed_conduits,
            ),
        ],
    )
}

fn register_garrison(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_Garrison",
        &[
            // Retail GarrisonInfoDocumentation.lua:328; Forever GarrisonInfoDocumentation.lua:328.
            (
                "GetTalentPointsSpentInTalentTree",
                garrison_talent_points_by_tree,
            ),
        ],
    )
}

fn register_mythicplus(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_MythicPlus",
        &[
            // Retail MythicPlusInfoDocumentation.lua:49; Forever MythicPlusInfoDocumentation.lua:49.
            (
                "GetEndOfRunGearSequenceLevel",
                gear_sequence_levels_by_keystone_level,
            ),
        ],
    )
}

fn register_transmogcollection(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_TransmogCollection",
        &[
            // Retail TransmogItemsDocumentation.lua:44; Forever TransmogItemsDocumentation.lua:44.
            (
                "CanAppearanceHaveIllusion",
                illusion_eligible_appearance_ids,
            ),
        ],
    )
}

fn deactivatable_essence_milestones(state: &mut LuaState) -> LuaResult<u32> {
    let key = u32::from_stack(state, 1)?;
    project(state, |o| {
        Val::Bool(
            o.advancement_readings
                .deactivatable_essence_milestones
                .contains(&key),
        )
    })
}

fn usable_essence_count(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Num(o.advancement_readings.usable_essence_count)
    })
}

fn profession_child_skill_line_id(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Num(o.advancement_readings.profession_child_skill_line_id)
    })
}

fn base_skill_line_recipe_ids(state: &mut LuaState) -> LuaResult<u32> {
    let key = u32::from_stack(state, 1)?;
    project(state, |o| {
        Val::Bool(
            o.advancement_readings
                .base_skill_line_recipe_ids
                .contains(&key),
        )
    })
}

fn trait_variations_by_system(state: &mut LuaState) -> LuaResult<u32> {
    let key = u32::from_stack(state, 1)?;
    project(state, |o| {
        Val::Num(
            o.advancement_readings
                .trait_variations_by_system
                .get(&key)
                .copied()
                .unwrap_or_default(),
        )
    })
}

fn soulbinds_with_installed_conduits(state: &mut LuaState) -> LuaResult<u32> {
    let key = u32::from_stack(state, 1)?;
    project(state, |o| {
        Val::Bool(
            o.advancement_readings
                .soulbinds_with_installed_conduits
                .contains(&key),
        )
    })
}

fn garrison_talent_points_by_tree(state: &mut LuaState) -> LuaResult<u32> {
    let key = u32::from_stack(state, 1)?;
    project(state, |o| {
        Val::Num(
            o.advancement_readings
                .garrison_talent_points_by_tree
                .get(&key)
                .copied()
                .unwrap_or_default(),
        )
    })
}

fn gear_sequence_levels_by_keystone_level(state: &mut LuaState) -> LuaResult<u32> {
    let key = u32::from_stack(state, 1)?;
    project(state, |o| {
        o.advancement_readings
            .gear_sequence_levels_by_keystone_level
            .get(&key)
            .copied()
            .map_or(Val::Nil, Val::Num)
    })
}

fn illusion_eligible_appearance_ids(state: &mut LuaState) -> LuaResult<u32> {
    let key = u32::from_stack(state, 1)?;
    project(state, |o| {
        Val::Bool(
            o.advancement_readings
                .illusion_eligible_appearance_ids
                .contains(&key),
        )
    })
}

#[cfg(feature = "client-retail")]
pub(super) fn register_inspect_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetValidInspectTalentData", set_inspect_talent_data)
}

#[cfg(feature = "client-retail")]
fn set_inspect_talent_data(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?;
    let spec = Option::<u32>::from_stack(state, 2)?;
    let cache = match (unit, spec) {
        (None, None) => None,
        (Some(unit), Some(spec)) if spec > 0 => {
            let sim = super::borrow_state(state)?;
            let guid = crate::lua_api::globals::unit_misc::existing_guid_for_unit(&sim, &unit)
                .ok_or_else(|| rilua::runtime_error("No inspect unit identity"))?;
            Some((guid, spec))
        }
        _ => {
            return Err(rilua::runtime_error(
                "Expected inspect unit and specialization, or nil",
            ));
        }
    };
    borrow_state_mut(state)?.inspect_specialization_cache = cache;
    Ok(0)
}

#[cfg(feature = "client-retail")]
fn has_valid_inspect_data(state: &mut LuaState) -> LuaResult<u32> {
    // R88h129: SharedTraitsDocumentation.lua:540–546. The native policy is UNKNOWN;
    // the simulator accepts an explicit host-valid inspect specialization reply.
    let valid = super::borrow_state(state)?
        .inspect_specialization_cache
        .is_some();
    state.push(Val::Bool(valid));
    Ok(1)
}
