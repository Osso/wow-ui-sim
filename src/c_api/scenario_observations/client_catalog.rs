//! Client catalog and display observations with no inferred unlock or availability rules.
use super::{borrow_state, borrow_state_mut, create_string, numbers, read_input, register_methods};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::BTreeMap;

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct ClientCatalog {
    equipped_artifact_relic_slots: Vec<RelicSlot>,
    relic_item_level_increases: BTreeMap<u32, u32>,
    top_right_notch_region: NotchRegion,
    profession_spells: BTreeMap<u32, ProfessionSpells>,
    ranked_recipe_spells: BTreeMap<u32, u32>,
    gamepad_power: BTreeMap<u32, PowerLevel>,
    current_gamepad_power: PowerLevel,
}

#[derive(Debug, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RelicSlot {
    unlocked: bool,
    info: Option<RelicInfo>,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RelicInfo {
    name: String,
    icon: u32,
    slot_type_name: String,
    link: String,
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

// GamePadConstDocumentation.lua, GamePadPowerLevel enumeration, Retail and Forever.
#[derive(Debug, Default, Clone, Copy, serde::Deserialize)]
enum PowerLevel {
    Critical = 0,
    Low = 1,
    Medium = 2,
    High = 3,
    Wired = 4,
    #[default]
    Unknown = 5,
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
        &[
            ("GetEquippedArtifactNumRelicSlots", equipped_relic_slots),
            // Retail and Forever ArtifactUIDocumentation.lua:347,392.
            ("GetEquippedArtifactRelicInfo", equipped_relic_info),
            (
                "GetItemLevelIncreaseProvidedByRelic",
                relic_item_level_increase,
            ),
        ],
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
    )?;
    register_gamepad_and_recipes(state)
}

fn register_gamepad_and_recipes(state: &mut LuaState) -> LuaResult<()> {
    // Retail GamePadDocumentation.lua:198; Forever:207.
    register_methods(state, "C_GamePad", &[("GetPowerLevel", gamepad_power)])?;
    register_recipe_queries(state)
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

fn equipped_relic_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)?;
    let info = borrow_state(state)?
        .scenario_observations
        .client_catalog
        .equipped_artifact_relic_slots
        .get(index.wrapping_sub(1) as usize)
        .and_then(|slot| slot.info.clone());
    let Some(info) = info else { return Ok(0) };
    let name = create_string(state, &info.name);
    let slot_type = create_string(state, &info.slot_type_name);
    let link = create_string(state, &info.link);
    state.push(name);
    state.push(Val::Num(f64::from(info.icon)));
    state.push(slot_type);
    state.push(link);
    Ok(4)
}

fn relic_item_level_increase(state: &mut LuaState) -> LuaResult<u32> {
    let Some(item) = crate::c_api::item_spell::parse_item_id_key(state, stack_val(state, 1)) else {
        return Ok(0);
    };
    let increase = borrow_state(state)?
        .scenario_observations
        .client_catalog
        .relic_item_level_increases
        .get(&item)
        .copied();
    let Some(increase) = increase else {
        return Ok(0);
    };
    state.push(Val::Num(f64::from(increase)));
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

#[cfg(test)]
#[test]
fn relic_info_and_item_level_increases_project_supplied_catalog() {
    crate::lua_api::WowLuaEnv::new().unwrap().exec(r#"
        A_Admin.SetClientCatalog('{"equippedArtifactRelicSlots":[{"unlocked":true,"info":{"name":"First Relic","icon":134400,"slotTypeName":"Holy","link":"|Hitem:139249|h[First Relic]|h"}},{"unlocked":true,"info":{"name":"Second Relic","icon":134401,"slotTypeName":"Fire","link":"|Hitem:139250|h[Second Relic]|h"}},{"unlocked":false}],"relicItemLevelIncreases":{"139249":20,"139250":32}}')
        local name,icon,kind,link = C_ArtifactUI.GetEquippedArtifactRelicInfo(1)
        assert(name == 'First Relic' and icon == 134400 and kind == 'Holy' and link == '|Hitem:139249|h[First Relic]|h')
        assert(C_ArtifactUI.GetItemLevelIncreaseProvidedByRelic(link) == 20)
        name,icon,kind,link = C_ArtifactUI.GetEquippedArtifactRelicInfo(2)
        assert(name == 'Second Relic' and icon == 134401 and kind == 'Fire' and link == '|Hitem:139250|h[Second Relic]|h')
        assert(C_ArtifactUI.GetItemLevelIncreaseProvidedByRelic(139250) == 32)
        assert(select('#', C_ArtifactUI.GetEquippedArtifactRelicInfo(3)) == 0)
        A_Admin.SetClientCatalog('{}')
        assert(select('#', C_ArtifactUI.GetEquippedArtifactRelicInfo(1)) == 0)
        assert(select('#', C_ArtifactUI.GetItemLevelIncreaseProvidedByRelic(139250)) == 0)
    "#).unwrap();
}

fn gamepad_power(state: &mut LuaState) -> LuaResult<u32> {
    let device = Option::<u32>::from_stack(state, 1)?;
    let power = {
        let sim = borrow_state(state)?;
        let catalog = &sim.scenario_observations.client_catalog;
        match device {
            Some(device) => catalog
                .gamepad_power
                .get(&device)
                .copied()
                .unwrap_or_default(),
            None => catalog.current_gamepad_power,
        }
    };
    state.push(Val::Num(power as u32 as f64));
    Ok(1)
}

#[cfg(test)]
#[test]
fn gamepad_power_queries_distinguish_device_and_current_observations() {
    crate::lua_api::WowLuaEnv::new().unwrap().exec(r#"
        A_Admin.SetClientCatalog('{"gamepadPower":{"1":"Low","2":"Wired"},"currentGamepadPower":"High"}')
        assert(C_GamePad.GetPowerLevel(1) == Enum.GamePadPowerLevel.Low)
        assert(C_GamePad.GetPowerLevel(2) == Enum.GamePadPowerLevel.Wired)
        assert(C_GamePad.GetPowerLevel() == Enum.GamePadPowerLevel.High)
        A_Admin.SetClientCatalog('{"gamepadPower":{"1":"Critical","2":"Medium"},"currentGamepadPower":"Low"}')
        assert(C_GamePad.GetPowerLevel(1) == Enum.GamePadPowerLevel.Critical)
        assert(C_GamePad.GetPowerLevel(2) == Enum.GamePadPowerLevel.Medium)
        assert(C_GamePad.GetPowerLevel(nil) == Enum.GamePadPowerLevel.Low)
        A_Admin.SetClientCatalog('{}')
        assert(C_GamePad.GetPowerLevel() == Enum.GamePadPowerLevel.Unknown)
        assert(C_GamePad.GetPowerLevel(1) == Enum.GamePadPowerLevel.Unknown)
    "#).unwrap();
}

fn register_recipe_queries(state: &mut LuaState) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    if matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::WowForever | ClientProfile::Ptr
    ) {
        register_methods(
            state,
            "C_Spell",
            &[("GetSpellSkillLineAbilityRank", recipe_rank)],
        )?;
    }
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
        // Both Blizzard_FrameXML TOCs select Mainline/AlertFrameSystems.lua.
        register_methods(
            state,
            "C_TradeSkillUI",
            &[
                ("GetRecipeLink", recipe_link),
                ("GetTradeSkillLineForRecipe", recipe_skill_line),
            ],
        )?;
    }
    Ok(())
}

fn recipe_rank(state: &mut LuaState) -> LuaResult<u32> {
    let id = super::super::c_spell::read_public_spell_identifier_at(
        state,
        1,
        "C_Spell.GetSpellSkillLineAbilityRank",
    )?;
    let Some(id) = id else {
        return Ok(0);
    };
    let rank = borrow_state(state)?
        .scenario_observations
        .client_catalog
        .ranked_recipe_spells
        .get(&id)
        .copied();
    let Some(rank) = rank else {
        return Ok(0);
    };
    state.push(Val::Num(f64::from(rank)));
    Ok(1)
}

fn recipe_link(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let link = borrow_state(state)?
        .spell_trade_skill_links
        .get(&id)
        .cloned();
    let link = link.or_else(|| modeled_forever_recipe_link(id));
    let Some(link) = link else {
        return Ok(0);
    };
    let value = create_string(state, &link);
    state.push(value);
    Ok(1)
}

fn modeled_forever_recipe_link(id: u32) -> Option<String> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    use crate::lua_api::globals::profession_data;
    if ACTIVE != ClientProfile::WowForever {
        return None;
    }
    let recipe = profession_data::get_recipe(i32::try_from(id).ok()?)?;
    Some(profession_data::recipe_chat_link(recipe))
}

fn recipe_skill_line(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let Some(line) = crate::lua_api::globals::profession_data::get_line_for_recipe(id) else {
        return Ok(0);
    };
    let name = create_string(state, line.name);
    let parent = line.parent().map(|parent| parent.skill_line_id);
    state.push(Val::Num(f64::from(line.id)));
    state.push(name);
    state.push(parent.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(3)
}
