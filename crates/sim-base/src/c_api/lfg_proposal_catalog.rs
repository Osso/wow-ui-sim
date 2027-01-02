//! Selected normal-dungeon identities and stored DungeonEncounter order (R88h254).
//! Retail and PTR share these rows: LFGDungeons 2604/2693 and their DungeonEncounter
//! rows are equal in 12.1.5.70688 and 12.1.7.70493 (wago.tools).
//! Runtime proposal eligibility and completion are separate scenario observations.
use crate::lua_api::state::LfgProposalEncounter;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Deserialize)]
struct Dungeon {
    dungeon_id: i32,
    name: String,
    encounters: Vec<String>,
}

static CATALOG: LazyLock<Vec<Dungeon>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../data/blizzard/db2/retail-12.1.5.70688/LfgProposalEncounter-subset.json"
    ))
    .expect("valid pinned proposal encounter catalog")
});

pub fn retail_normal_dungeon_id(name: &str) -> Option<i32> {
    if !cfg!(feature = "retail-12-1-5") {
        return None;
    }
    CATALOG
        .iter()
        .find(|row| row.name == name)
        .map(|row| row.dungeon_id)
}

pub(crate) fn default_encounters() -> HashMap<i32, Vec<LfgProposalEncounter>> {
    if !cfg!(feature = "retail-12-1-5") {
        return HashMap::new();
    }
    // INFERRED: the default local proposal is fresh and has all stored rows eligible.
    CATALOG
        .iter()
        .map(|row| {
            (
                row.dungeon_id,
                row.encounters
                    .iter()
                    .map(|name| LfgProposalEncounter {
                        name: name.clone(),
                        killed: false,
                    })
                    .collect(),
            )
        })
        .collect()
}
