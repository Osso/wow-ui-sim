//! Client catalog and display observations with no inferred unlock or availability rules.
use super::borrow_state;
use super::register_methods;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_loading::c_api::scenario_observations::client_catalog::equipped_relic_info;
use sim_loading::c_api::scenario_observations::client_catalog::equipped_relic_slots;
use sim_loading::c_api::scenario_observations::client_catalog::gamepad_power;
use sim_loading::c_api::scenario_observations::client_catalog::notch_region;
use sim_loading::c_api::scenario_observations::client_catalog::profession_spells;
use sim_loading::c_api::scenario_observations::client_catalog::recipe_link;
use sim_loading::c_api::scenario_observations::client_catalog::recipe_skill_line;
use sim_loading::c_api::scenario_observations::client_catalog::relic_item_level_increase;
pub(super) use sim_loading::c_api::scenario_observations::client_catalog::supply;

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
    if ACTIVE.shares_retail_12_api() {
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
    let id = super::super::c_spell::read_strict_spell_argument(
        state,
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
