use crate::c_api::lfg_dungeon_catalog::DungeonInfo;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct InteractionCatalog {
    pub dungeons: BTreeMap<u32, DungeonInfo>,
    pub gossip_widgets: BTreeMap<u32, Vec<GossipWidget>>,
    pub battlegrounds_by_level: BTreeMap<u32, Vec<Battleground>>,
    pub allowed_class_ids: BTreeSet<u32>,
    pub current_companion_scene: u32,
    pub companion_scenes: BTreeMap<u32, u32>,
    pub companion_locked_text: BTreeMap<u32, String>,
    pub current_companion_locked_text: String,
    pub companion_trait_trees: BTreeSet<u32>,
    pub current_companion_id: Option<u32>,
    pub companion_factions: BTreeMap<u32, u32>,
    pub profession_root_paths: BTreeMap<u32, u32>,
}

impl InteractionCatalog {
    /// The Delves companions of the client table. INFERRED: the player has the one of the newest season.
    pub fn with_client_companions() -> Self {
        use crate::friendships::{companion, companions, newest_companion};
        let current = newest_companion();
        let row = current.and_then(companion);
        Self {
            current_companion_id: current,
            current_companion_scene: row.map_or(0, |row| row.scene),
            current_companion_locked_text: row.map_or("", |row| row.locked_text).into(),
            companion_scenes: companions().map(|(id, row)| (id, row.scene)).collect(),
            companion_locked_text: companions()
                .map(|(id, row)| (id, row.locked_text.into()))
                .collect(),
            companion_trait_trees: companions().map(|(_, row)| row.trait_tree).collect(),
            companion_factions: companions()
                .map(|(id, row)| (id, row.faction as u32))
                .collect(),
            ..Self::default()
        }
    }
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GossipWidget {
    pub widget_type: u32,
    pub ui_widget_set_id: u32,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Battleground {
    pub id: u32,
    pub icon: u32,
    pub name: String,
    pub is_epic: bool,
}
