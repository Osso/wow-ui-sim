//! The friendship factions with their ranks, and the Delves companions of Retail and PTR.
//! `tools/gen_friendships.py` writes the table from the client tables. The other clients have neither here.

use crate::client_profile::ACTIVE;
use crate::lua_api::SimState;
use std::collections::BTreeMap;
use std::sync::LazyLock;

const TABLE: &str = include_str!("../../../data/blizzard/friendships.tsv");
static ROWS: LazyLock<Rows> = LazyLock::new(read_table);

#[derive(Default)]
struct Rows {
    friends: BTreeMap<i32, Friendship>,
    companions: BTreeMap<u32, Companion>,
}

pub struct Friendship {
    pub texture: u32,
    pub maximum: i32,
    pub name: &'static str,
    pub description: &'static str,
    pub text: &'static str,
    /// In the order of their thresholds.
    pub ranks: Vec<Rank>,
}

pub struct Rank {
    pub threshold: i32,
    pub color: u32,
    pub name: &'static str,
}

/// A row of `PlayerCompanionInfo`.
pub struct Companion {
    pub season: u32,
    pub trait_tree: u32,
    pub faction: i32,
    pub display: u32,
    pub scene: u32,
    pub data_element: u32,
    /// By `Enum.CurioType`: combat, utility. INFERRED from their choices; the table definition calls
    /// the columns `TraitNodeID_DPS` and `TraitNodeID_Heal`.
    pub curio_nodes: [u32; 2],
    /// By `Enum.CompanionRoleType`: damage, healing, tank.
    pub role_subtrees: [u32; 3],
    pub flavor_node: u32,
    pub flavor_name: &'static str,
    pub locked_text: &'static str,
}

impl Friendship {
    /// The index of the rank that the standing has reached.
    pub fn rank_index(&self, standing: i32) -> usize {
        let reached = self
            .ranks
            .partition_point(|rank| rank.threshold <= standing);
        reached.saturating_sub(1)
    }
}

pub fn friendship(faction: i32) -> Option<&'static Friendship> {
    ROWS.friends.get(&faction)
}

pub fn companion(id: u32) -> Option<&'static Companion> {
    ROWS.companions.get(&id)
}

pub fn companions() -> impl Iterator<Item = (u32, &'static Companion)> {
    ROWS.companions.iter().map(|(&id, row)| (id, row))
}

/// The companion that the host supplied as the present one.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub fn current_companion_id(sim: &SimState) -> Option<u32> {
    sim.scenario_observations
        .interaction_catalog
        .current_companion_id
}

/// The Classic clients have no Delves.
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
pub fn current_companion_id(_: &SimState) -> Option<u32> {
    None
}

/// The companion of the newest season.
pub fn newest_companion() -> Option<u32> {
    let newest = ROWS.companions.iter().max_by_key(|(_, row)| row.season);
    newest.map(|(&id, _)| id)
}

fn read_table() -> Rows {
    let mut rows = Rows::default();
    if !ACTIVE.uses_retail_model() {
        return rows;
    }
    let mut faction = 0;
    for line in TABLE.lines().filter(|line| !line.starts_with('#')) {
        let cells: Vec<&'static str> = line.split('\t').collect();
        match cells[0] {
            "friend" => {
                faction = number(cells[1]);
                rows.friends.insert(faction, read_friend(&cells));
            }
            "rank" => {
                let friend = rows.friends.get_mut(&faction);
                friend
                    .expect("friend above its ranks")
                    .ranks
                    .push(read_rank(&cells));
            }
            _ => {
                rows.companions
                    .insert(number(cells[1]), read_companion(&cells));
            }
        }
    }
    rows
}

fn number<T: std::str::FromStr>(cell: &str) -> T {
    let parsed = cell.parse().ok();
    parsed.expect("number of friendships.tsv")
}

fn read_friend(cells: &[&'static str]) -> Friendship {
    Friendship {
        texture: number(cells[2]),
        maximum: number(cells[4]),
        name: cells[5],
        description: cells[6],
        text: cells[7],
        ranks: Vec::new(),
    }
}

fn read_rank(cells: &[&'static str]) -> Rank {
    Rank {
        threshold: number(cells[1]),
        color: number(cells[2]),
        name: cells[3],
    }
}

fn read_companion(cells: &[&'static str]) -> Companion {
    Companion {
        season: number(cells[2]),
        trait_tree: number(cells[3]),
        faction: number(cells[4]),
        display: number(cells[5]),
        scene: number(cells[6]),
        data_element: number(cells[7]),
        curio_nodes: [number(cells[8]), number(cells[9])],
        role_subtrees: [number(cells[10]), number(cells[11]), number(cells[12])],
        flavor_node: number(cells[13]),
        flavor_name: cells[14],
        locked_text: cells[15],
    }
}
