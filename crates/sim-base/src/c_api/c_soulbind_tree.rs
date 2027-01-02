//! Host-supplied Soulbind tree view and staged conduit transactions (R88h129).
use crate::lua_api::methods::borrow_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use std::collections::BTreeMap;

pub struct Soulbind {
    pub id: i32,
    pub name: &'static str,
    pub covenant_id: i32,
    pub texture_kit: &'static str,
}

const fn soulbind(
    id: i32,
    name: &'static str,
    covenant_id: i32,
    texture_kit: &'static str,
) -> Soulbind {
    Soulbind {
        id,
        name,
        covenant_id,
        texture_kit,
    }
}

/// The rows of the client table Soulbind, by ID (VERIFIED: wago.tools, Retail 12.1.5.70688).
/// INFERRED: the texture kits.
pub const SOULBINDS: [Soulbind; 12] = [
    soulbind(1, "Niya", 3, "Niya"),
    soulbind(2, "Dreamweaver", 3, "Dreamweaver"),
    soulbind(3, "General Draven", 2, "Draven"),
    soulbind(4, "Plague Deviser Marileth", 4, "Marileth"),
    soulbind(5, "Emeni", 4, "Emeni"),
    soulbind(6, "Korayn", 3, "Korayn"),
    soulbind(7, "Pelagos", 1, "Pelagos"),
    soulbind(8, "Nadjia the Mistblade", 2, "Nadjia"),
    soulbind(9, "Theotar the Mad Duke", 2, "Theotar"),
    soulbind(10, "Bonesmith Heirmir", 4, "Heirmir"),
    soulbind(13, "Kleia", 1, "Kleia"),
    soulbind(18, "Forgelite Prime Mikanikos", 1, "Mikanikos"),
];

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct SoulbindView {
    pub trees: BTreeMap<i32, Tree>,
    pub active_id: i32,
    pub spec_assignments: BTreeMap<i32, Vec<u32>>,
    pub pending_soulbind_ids: Vec<i32>,
    pub can_modify: bool,
    pub can_switch_active_branch: bool,
    pub activatable_ids: Vec<i32>,
    pub conduit_collection_count: u32,
    pub conduits: BTreeMap<i32, Conduit>,
    pub pending_conduits: BTreeMap<i32, i32>,
    pub cursor_conduit_id: Option<i32>,
}

#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Tree {
    pub editable: bool,
    pub nodes: Vec<Node>,
    #[serde(default)]
    selection_paths: BTreeMap<i32, BTreeMap<i32, i32>>,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Node {
    #[serde(rename = "ID")]
    pub id: i32,
    pub row: i32,
    pub column: i32,
    #[serde(rename = "spellID")]
    pub spell_id: i32,
    pub icon: u32,
    pub state: i32,
    #[serde(rename = "conduitID")]
    pub conduit_id: i32,
    pub conduit_rank: i32,
    #[serde(rename = "parentNodeIDs")]
    pub parent_node_ids: Vec<u32>,
    #[serde(default)]
    pub conduit_type: Option<i32>,
    #[serde(default)]
    pub socket_enhanced: Option<bool>,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Conduit {
    pub rank: i32,
    #[serde(default)]
    pub quality_by_rank: BTreeMap<i32, i32>,
    pub spell_ids: BTreeMap<i32, i32>,
    pub hyperlinks: BTreeMap<i32, String>,
    pub item_level: u32,
    pub conduit_type: i32,
    pub item_id: u32,
    pub spec_set_id: u32,
    pub spec_ids: Vec<u32>,
}

// SoulbindsConstantsDocumentation.lua:74–86.
const UNSELECTED: i32 = 1;
const SELECTABLE: i32 = 2;
const SELECTED: i32 = 3;

impl SoulbindView {
    pub fn select(&mut self, id: i32) -> Option<bool> {
        let (&soulbind, tree) = self
            .trees
            .iter_mut()
            .find(|(_, tree)| tree.nodes.iter().any(|node| node.id == id))?;
        let node = tree.nodes.iter().find(|node| node.id == id)?;
        let learned = node.state == SELECTABLE && self.can_modify && tree.editable;
        let switched =
            node.state == UNSELECTED && self.can_switch_active_branch && self.active_id == soulbind;
        if !learned && !switched {
            return None;
        }
        let changes = tree.selection_paths.get(&id)?;
        if changes.get(&id) != Some(&SELECTED) {
            return None;
        }
        for node in &mut tree.nodes {
            if let Some(&new_state) = changes.get(&node.id) {
                node.state = new_state;
            }
        }
        Some(learned)
    }
}

#[derive(Clone, Copy)]
pub enum SocketLookup {
    Installed,
    PendingInstall,
    PendingUninstall,
}

impl SoulbindView {
    pub fn find_socket(&self, soulbind: i32, conduit: i32, lookup: SocketLookup) -> i32 {
        if conduit <= 0 {
            return 0;
        }
        let Some(tree) = self.trees.get(&soulbind) else {
            return 0;
        };
        tree.nodes
            .iter()
            .find(|node| self.matches_socket(node, conduit, lookup))
            .map_or(0, |node| node.id)
    }

    fn matches_socket(&self, node: &Node, conduit: i32, lookup: SocketLookup) -> bool {
        match lookup {
            SocketLookup::Installed => node.conduit_id == conduit,
            SocketLookup::PendingInstall => {
                self.pending_conduits.get(&node.id) == Some(&conduit) && node.conduit_id != conduit
            }
            SocketLookup::PendingUninstall => {
                node.conduit_id == conduit && self.displayed(node) != conduit
            }
        }
    }
}

pub fn active_id(state: &LuaState) -> LuaResult<i32> {
    Ok(borrow_state(state)?.soulbind_view.active_id)
}

impl SoulbindView {
    pub fn node(&self, id: i32) -> Option<&Node> {
        self.trees
            .values()
            .flat_map(|tree| &tree.nodes)
            .find(|node| node.id == id)
    }

    pub fn displayed(&self, node: &Node) -> i32 {
        self.pending_conduits
            .get(&node.id)
            .copied()
            .unwrap_or(node.conduit_id)
    }
}

#[derive(Clone, Copy)]
pub struct CommittedSocket {
    pub node: i32,
    pub before: (i32, i32),
    pub after: (i32, i32),
}

impl SoulbindView {
    pub fn commit(&mut self, id: i32) -> Vec<CommittedSocket> {
        if !self.can_modify {
            return Vec::new();
        }
        let Some(tree) = self.trees.get_mut(&id).filter(|tree| tree.editable) else {
            return Vec::new();
        };
        let changes = tree
            .nodes
            .iter_mut()
            .filter_map(|node| {
                let conduit = self.pending_conduits.remove(&node.id)?;
                let before = (node.conduit_id, node.conduit_rank);
                let rank = self.conduits.get(&conduit).map_or(0, |data| data.rank);
                node.conduit_id = conduit;
                node.conduit_rank = rank;
                Some(CommittedSocket {
                    node: node.id,
                    before,
                    after: (conduit, rank),
                })
            })
            .collect();
        self.pending_soulbind_ids.retain(|pending| *pending != id);
        changes
    }
}
