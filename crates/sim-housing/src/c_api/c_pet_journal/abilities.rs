//! Species and ability catalog, projected from pinned DB2 rows.
//! VERIFIED: the tables of Forever (1.60.1.71139) and Era (1.15.9.70576) have no rows.
use std::{collections::HashMap, sync::OnceLock};

use crate::lua_api::methods::{create_string, create_table, table_set_static};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

use super::super::helpers::set_table_array;

#[derive(serde::Deserialize)]
struct Catalog {
    species: HashMap<u32, Vec<(u32, u32)>>,
    abilities: HashMap<u32, CatalogAbility>,
}

#[derive(serde::Deserialize)]
pub(in crate::c_api) struct CatalogAbility {
    pub name: String,
    pub icon: u32,
    pub pet_type: i32,
    pub cooldown: i32,
    pub description: String,
    pub flags: u32,
}

pub(in crate::c_api) fn catalog_ability(id: u32) -> Option<&'static CatalogAbility> {
    catalog().abilities.get(&id)
}

#[cfg(feature = "client-retail")]
const CATALOG_JSON: &str =
    include_str!("../../../../../data/blizzard/db2/retail-12.1.5.70783/pet-ability-catalog.json");
#[cfg(feature = "client-ptr")]
const CATALOG_JSON: &str =
    include_str!("../../../../../data/blizzard/db2/ptr-12.1.7.70493/pet-ability-catalog.json");
#[cfg(feature = "client-mists")]
const CATALOG_JSON: &str =
    include_str!("../../../../../data/blizzard/db2/mists-5.5.4.70268/pet-ability-catalog.json");
#[cfg(any(
    feature = "client-wowforever",
    feature = "client-era",
    feature = "client-anniversary"
))]
const CATALOG_JSON: &str = r#"{"species":{},"abilities":{}}"#;

fn catalog() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG.get_or_init(|| {
        serde_json::from_str(CATALOG_JSON).expect("invalid committed pet ability catalog")
    })
}

pub fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = super::super::ensure_namespace(state, "C_PetJournal")?;
    table_set_rust_fn_static(state, namespace, "GetPetAbilityList", get_ability_list)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetPetAbilityListTable",
        get_ability_list_table,
    )?;
    table_set_rust_fn_static(state, namespace, "GetPetAbilityInfo", get_ability_info)
}

fn species_abilities(state: &LuaState) -> LuaResult<&'static [(u32, u32)]> {
    let species_id = u32::from_stack(state, 1)?;
    Ok(catalog()
        .species
        .get(&species_id)
        .map_or(&[], Vec::as_slice))
}

// INFERRED from PetCollection.lua:602,1417: output arrays have the same order;
// supplied arrays are reused and filled rather than replaced.
fn get_ability_list(state: &mut LuaState) -> LuaResult<u32> {
    let abilities = species_abilities(state)?;
    let supplied_ids = stack_val(state, 2);
    let supplied_levels = stack_val(state, 3);
    let ids = ability_output_table(state, supplied_ids)?;
    state.push(ids);
    let levels = ability_output_table(state, supplied_levels)?;
    state.push(levels);
    fill_array(state, ids, abilities.iter().map(|&(id, _)| id));
    fill_array(state, levels, abilities.iter().map(|&(_, level)| level));
    Ok(2)
}

fn ability_output_table(state: &mut LuaState, value: Val) -> LuaResult<Val> {
    match value {
        table @ Val::Table(_) => Ok(table),
        Val::Nil => Ok(create_table(state)),
        _ => Err(rilua::runtime_error(
            "GetPetAbilityList: expected an output table or nil",
        )),
    }
}

fn fill_array(state: &mut LuaState, table: Val, values: impl ExactSizeIterator<Item = u32>) {
    let Val::Table(table_ref) = table else { return };
    let old_len = state
        .gc
        .tables
        .get(table_ref)
        .map_or(0, |t| t.array_slice().len());
    let new_len = values.len();
    for (index, value) in values.enumerate() {
        set_table_array(state, table, index as i64 + 1, Val::Num(f64::from(value)));
    }
    for index in new_len..old_len {
        set_table_array(state, table, index as i64 + 1, Val::Nil);
    }
}

// PetJournalInfoDocumentation.lua:134; no fabricated rows for absent species.
fn get_ability_list_table(state: &mut LuaState) -> LuaResult<u32> {
    let abilities = species_abilities(state)?;
    let result = create_table(state);
    state.push(result);
    for (index, &(ability_id, level)) in abilities.iter().enumerate() {
        let row = create_table(state);
        state.push(row);
        table_set_static(state, row, "abilityID", Val::Num(f64::from(ability_id)));
        table_set_static(state, row, "level", Val::Num(f64::from(level)));
        set_table_array(state, result, index as i64 + 1, row);
        state.pop();
    }
    Ok(1)
}

// PetJournalInfoDocumentation.lua:116; pet type is the one-based journal index.
fn get_ability_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let Some(ability) = catalog_ability(id) else {
        return Ok(0);
    };
    let name = create_string(state, &ability.name);
    state.push(name);
    state.push(Val::Num(f64::from(ability.icon)));
    state.push(Val::Num(f64::from(ability.pet_type)));
    Ok(3)
}

// Blizzard_PetCollection.lua pairs each baseline entry with the entry three places later.
#[cfg(feature = "retail-12-1-5")]
pub(super) fn is_unlocked_choice(species: u32, level: u32, index: usize, ability: u32) -> bool {
    let Some(abilities) = catalog().species.get(&species) else {
        return false;
    };
    [index, index + super::mutations::ABILITY_SLOT_COUNT]
        .iter()
        .filter_map(|&choice| abilities.get(choice))
        .any(|&(id, required_level)| id == ability && required_level <= level)
}

// The original loadout uses the first three catalog entries as its baseline
// (Blizzard_PetCollection.lua:612-623). Never synthesize missing ability IDs.
#[cfg(feature = "retail-12-1-5")]
pub(super) fn default_loadout_abilities(species_id: u32) -> [u32; 3] {
    let Some(abilities) = catalog().species.get(&species_id) else {
        return [0; 3];
    };
    std::array::from_fn(|index| abilities.get(index).map_or(0, |entry| entry.0))
}
