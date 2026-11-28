//! Client catalog and display observations with no inferred unlock or availability rules.
use super::{borrow_state, borrow_state_mut, numbers, read_input, register_methods};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::BTreeMap;

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct ClientCatalog {
    equipped_artifact_relic_slots: Vec<RelicSlot>,
    top_right_notch_region: NotchRegion,
    profession_spells: BTreeMap<u32, ProfessionSpells>,
}

#[derive(Debug, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RelicSlot {
    unlocked: bool,
}

#[derive(Debug, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NotchRegion {
    left: f64,
    right: f64,
    top: f64,
    bottom: f64,
}

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct ProfessionSpells {
    all: Vec<u32>,
    by_skill_line: BTreeMap<u32, Vec<u32>>,
}

pub(super) fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let catalog = read_input(state)?;
    borrow_state_mut(state)?
        .scenario_observations
        .client_catalog = catalog;
    Ok(0)
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    // Retail and Forever ArtifactUIDocumentation.lua:332.
    register_methods(
        state,
        "C_ArtifactUI",
        &[("GetEquippedArtifactNumRelicSlots", equipped_relic_slots)],
    )?;
    // Retail and Forever UIManagerDocumentation.lua:34.
    register_methods(
        state,
        "C_UI",
        &[("GetTopRightNotchSafeRegion", notch_region)],
    )?;
    // Retail TradeSkillUIDocumentation.lua:542; Forever:557.
    register_methods(
        state,
        "C_TradeSkillUI",
        &[("GetProfessionSpells", profession_spells)],
    )
}

fn equipped_relic_slots(state: &mut LuaState) -> LuaResult<u32> {
    let only_unlocked = Option::<bool>::from_stack(state, 1)?.unwrap_or(false);
    let count = borrow_state(state)?
        .scenario_observations
        .client_catalog
        .equipped_artifact_relic_slots
        .iter()
        .filter(|slot| !only_unlocked || slot.unlocked)
        .count();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn notch_region(state: &mut LuaState) -> LuaResult<u32> {
    let values = {
        let sim = borrow_state(state)?;
        let region = &sim
            .scenario_observations
            .client_catalog
            .top_right_notch_region;
        [region.left, region.right, region.top, region.bottom]
    };
    for value in values {
        state.push(Val::Num(value));
    }
    Ok(4)
}

fn profession_spells(state: &mut LuaState) -> LuaResult<u32> {
    let profession = u32::from_stack(state, 1)?;
    let skill_line = Option::<u32>::from_stack(state, 2)?;
    let spells = {
        let sim = borrow_state(state)?;
        let records = &sim.scenario_observations.client_catalog.profession_spells;
        records
            .get(&profession)
            .and_then(|record| match skill_line {
                Some(skill_line) => record.by_skill_line.get(&skill_line),
                None => Some(&record.all),
            })
            .cloned()
            .unwrap_or_default()
    };
    numbers(state, spells)
}

#[cfg(test)]
#[test]
fn client_catalog_projects_distinct_slots_geometry_and_spells() {
    crate::lua_api::WowLuaEnv::new().unwrap().exec(r#"
        A_Admin.SetClientCatalog('{"equippedArtifactRelicSlots":[{"unlocked":true},{"unlocked":false},{"unlocked":true}],"topRightNotchRegion":{"left":90,"right":110,"top":2,"bottom":12},"professionSpells":{"100":{"all":[21,22,23],"bySkillLine":{"101":[21,22],"102":[23]}}}}')
        assert(C_ArtifactUI.GetEquippedArtifactNumRelicSlots() == 3)
        assert(C_ArtifactUI.GetEquippedArtifactNumRelicSlots(true) == 2)
        local l,r,t,b = C_UI.GetTopRightNotchSafeRegion()
        assert(l == 90 and r == 110 and t == 2 and b == 12)
        assert(table.concat(C_TradeSkillUI.GetProfessionSpells(100), ',') == '21,22,23')
        assert(table.concat(C_TradeSkillUI.GetProfessionSpells(100, 101), ',') == '21,22')
        assert(table.concat(C_TradeSkillUI.GetProfessionSpells(100, 102), ',') == '23')
        A_Admin.SetClientCatalog('{"equippedArtifactRelicSlots":[{"unlocked":false}],"topRightNotchRegion":{"left":190,"right":210,"top":4,"bottom":24},"professionSpells":{"100":{"all":[31],"bySkillLine":{"101":[31]}}}}')
        assert(C_ArtifactUI.GetEquippedArtifactNumRelicSlots(false) == 1)
        assert(C_ArtifactUI.GetEquippedArtifactNumRelicSlots(true) == 0)
        l,r,t,b = C_UI.GetTopRightNotchSafeRegion()
        assert(l == 190 and r == 210 and t == 4 and b == 24)
        assert(table.concat(C_TradeSkillUI.GetProfessionSpells(100, 101), ',') == '31')
        assert(#C_TradeSkillUI.GetProfessionSpells(100, 102) == 0)
        A_Admin.SetClientCatalog('{}')
        assert(C_ArtifactUI.GetEquippedArtifactNumRelicSlots() == 0)
        l,r,t,b = C_UI.GetTopRightNotchSafeRegion()
        assert(l == 0 and r == 0 and t == 0 and b == 0)
        assert(#C_TradeSkillUI.GetProfessionSpells(100) == 0)
    "#).unwrap();
}
