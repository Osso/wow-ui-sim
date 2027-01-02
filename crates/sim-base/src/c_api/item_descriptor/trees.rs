//! The bonus lists that the bonus trees of an item give for a creation context. VERIFIED on Retail
//! (clean-room answer 679c); the gaps are in `docs/specs/item-levels.md`. Data: the Retail client
//! tables, written by `tools/gen_item_bonus_trees.py`.

use super::tables::{self, columns, number, unsigned};
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

/// As the first bonus list of a link, it asks for the lists of the bonus trees.
pub const TREE_MARKER: u32 = 3524;
/// The context that a tree node has for "no context".
pub const NO_CONTEXT: u8 = 21;

const ITEM_TREES: &str =
    include_str!("../../../../../data/blizzard/item-bonus-trees/item-trees.tsv");
const TREES: &str = include_str!("../../../../../data/blizzard/item-bonus-trees/trees.tsv");
const NODES: &str = include_str!("../../../../../data/blizzard/item-bonus-trees/nodes.tsv");
const SELECTORS: &str = include_str!("../../../../../data/blizzard/item-bonus-trees/selectors.tsv");
const GROUPS: &str = include_str!("../../../../../data/blizzard/item-bonus-trees/groups.tsv");
const CONTEXT_GROUPS: &str =
    include_str!("../../../../../data/blizzard/item-bonus-trees/context-groups.tsv");
const CASTER_WEAPONS: &str =
    include_str!("../../../../../data/blizzard/item-bonus-trees/caster-weapons.tsv");

const ONLY_CASTER_WEAPONS: u32 = 8;
const NO_CASTER_WEAPONS: u32 = 16;
const NODE_INVERTS_CONTEXT: u32 = 1;
/// A row of this type with this value is in each list for a random upgrade of a dropped item: Speed,
/// Leech, Avoidance, Indestructible, a socket, Warforged.
const UPGRADE_ROW: u8 = 9;
const RANDOM_UPGRADE: i32 = 12;
/// The game curve from the level of a keystone to the step of a bonus list group.
const KEY_LEVEL_CURVE: u32 = 115_747;
const KEYSTONE_CONTEXT: u8 = 16;
const LOWEST_KEY_LEVEL: i32 = 2;

/// What the walk reads of the item and of its source.
pub(super) struct Source {
    pub item_id: u32,
    pub inventory_type: u8,
    /// The level of the `ItemSparse` row.
    pub row_level: u16,
    pub context: u8,
    pub key_level: i32,
}

#[derive(Clone, Copy)]
enum Child {
    Tree(u32),
    List(u32),
    Selector(u32),
    Group(u32),
}

struct Node {
    child: Child,
    context: u8,
    context_group: u32,
    flags: u32,
    key_levels: [i32; 2],
    points: u32,
}

struct GroupEntry {
    sequence: i32,
    list: u32,
    selector: u32,
}

#[derive(Default)]
struct Trees {
    lists_of_trees: Vec<Vec<u32>>,
    /// The item and the index of its list of trees.
    items: HashMap<u32, usize>,
    /// The slots and the caster flags of a tree that has one of them.
    limits: HashMap<u32, (u32, u32)>,
    nodes: HashMap<u32, Vec<Node>>,
    /// The level and the quality list of a selector.
    selectors: HashMap<u32, (i32, u32)>,
    groups: HashMap<u32, Vec<GroupEntry>>,
    context_groups: HashMap<u32, Vec<u8>>,
    caster_weapons: HashSet<u32>,
}

/// The lists in the order of the walk. INFERRED: the random upgrades are not in it. No
/// rule of the client that is known to us excludes them, but the server rolls them for a dropped item,
/// and this walk is a preview of the item.
pub(super) fn bonus_lists(source: &Source) -> Vec<u32> {
    let trees = trees();
    let mut walk = Walk {
        trees,
        source,
        lists: Vec::new(),
        selector: 0,
    };
    if let Some(index) = trees.items.get(&source.item_id) {
        for tree in &trees.lists_of_trees[*index] {
            walk.visit_tree(*tree);
        }
    }
    walk.append_selected_level();
    walk.lists.retain(|list| !is_random_upgrade(*list));
    walk.lists
}

fn is_random_upgrade(list: u32) -> bool {
    tables::bonus_rows(list)
        .iter()
        .any(|row| row.kind == UPGRADE_ROW && row.values[0] == RANDOM_UPGRADE)
}

struct Walk<'a> {
    trees: &'static Trees,
    source: &'a Source,
    lists: Vec<u32>,
    /// The last selector wins.
    selector: u32,
}

impl Walk<'_> {
    fn visit_tree(&mut self, tree: u32) {
        if !self.tree_fits_item(tree) {
            return;
        }
        let trees = self.trees;
        for node in trees.nodes.get(&tree).into_iter().flatten() {
            if self.node_fits_source(node) {
                self.take_child(node);
            }
        }
    }

    fn take_child(&mut self, node: &Node) {
        match node.child {
            Child::Tree(tree) => self.visit_tree(tree),
            Child::List(list) => self.lists.push(list),
            Child::Selector(selector) => self.selector = selector,
            Child::Group(group) => self.take_group_entry(group, node.points),
        }
    }

    fn tree_fits_item(&self, tree: u32) -> bool {
        let Some((slots, caster)) = self.trees.limits.get(&tree) else {
            return true;
        };
        let has_slot = *slots == 0 || slots & (1 << (self.source.inventory_type & 31)) != 0;
        let is_caster_weapon = self.trees.caster_weapons.contains(&self.source.item_id);
        let excluded = if is_caster_weapon {
            NO_CASTER_WEAPONS
        } else {
            ONLY_CASTER_WEAPONS
        };
        has_slot && caster & excluded == 0
    }

    fn node_fits_source(&self, node: &Node) -> bool {
        let inverts = node.flags & NODE_INVERTS_CONTEXT != 0;
        let fits_context = node.context == 0 || fits(node.context, self.source.context) != inverts;
        let fits_group = node.context_group == 0 || self.is_in_group(node.context_group) != inverts;
        let [lowest, highest] = node.key_levels;
        let fits_key = (lowest <= 0 || self.source.key_level >= lowest)
            && (highest <= 0 || self.source.key_level <= highest);
        fits_context && fits_group && fits_key
    }

    fn is_in_group(&self, group: u32) -> bool {
        let contexts = self.trees.context_groups.get(&group);
        contexts.is_some_and(|contexts| {
            contexts
                .iter()
                .any(|context| fits(*context, self.source.context))
        })
    }

    /// The first entry with the wanted step; without one, the first entry above zero.
    fn take_group_entry(&mut self, group: u32, points: u32) {
        let wanted = self.group_step(points);
        let entries = self.trees.groups.get(&group).into_iter().flatten();
        let mut fitting =
            entries.filter(|entry| entry.sequence == wanted || wanted <= 0 && entry.sequence > 0);
        if let Some(entry) = fitting.next() {
            self.lists.push(entry.list);
            self.selector = entry.selector;
        }
    }

    fn group_step(&self, points: u32) -> i32 {
        let key_level = self.source.key_level;
        match (points, self.source.context) {
            (3091, _) => 0,
            (2962..=2971, _) => (points - 2961) as i32,
            (_, 3..=6) => key_level,
            (_, KEYSTONE_CONTEXT) if key_level >= LOWEST_KEY_LEVEL => keystone_step(key_level),
            _ => 0,
        }
    }

    /// The list from the level of the row to the selected level, then the list of its quality.
    fn append_selected_level(&mut self) {
        let Some((level, quality_list)) = self.trees.selectors.get(&self.selector) else {
            return;
        };
        if *level == 0 {
            return;
        }
        let delta = level - i32::from(self.source.row_level);
        self.lists.extend(tables::level_delta_list(delta));
        self.lists
            .extend((*quality_list != 0).then_some(*quality_list));
    }
}

fn fits(node_context: u8, context: u8) -> bool {
    match node_context {
        0 => true,
        NO_CONTEXT => context == 0,
        _ => node_context == context,
    }
}

fn keystone_step(key_level: i32) -> i32 {
    let value = tables::curve(KEY_LEVEL_CURVE)
        .and_then(|curve| tables::curve_value(curve, key_level as f32));
    value.map_or(0, |value| value as i32)
}

fn trees() -> &'static Trees {
    static TABLES: OnceLock<Trees> = OnceLock::new();
    TABLES.get_or_init(|| {
        let mut trees = Trees::default();
        read_item_trees(&mut trees);
        read_nodes(&mut trees);
        read_groups(&mut trees);
        trees.limits = rows(TREES).map(|row| (row[0], (row[1], row[2]))).collect();
        trees.selectors = rows(SELECTORS)
            .map(|row| (row[0], (row[1] as i32, row[2])))
            .collect();
        trees.caster_weapons = CASTER_WEAPONS.lines().skip(1).flat_map(items_of).collect();
        trees
    })
}

/// The columns of a table of numbers, after its header.
fn rows(table: &'static str) -> impl Iterator<Item = Vec<u32>> {
    let lines = table.lines().skip(1);
    lines.map(|line| columns(line).map(|field| unsigned(Some(field))).collect())
}

/// Each number is the distance from the item before it.
fn items_of(distances: &str) -> impl Iterator<Item = u32> {
    distances.split(' ').scan(0, |item, distance| {
        *item += unsigned(Some(distance));
        Some(*item)
    })
}

fn read_item_trees(trees: &mut Trees) {
    for line in ITEM_TREES.lines().skip(1) {
        let mut fields = columns(line);
        let list = fields.next().unwrap_or_default().split(' ');
        let index = trees.lists_of_trees.len();
        trees
            .lists_of_trees
            .push(list.map(|tree| unsigned(Some(tree))).collect());
        let items = items_of(fields.next().unwrap_or_default());
        trees.items.extend(items.map(|item| (item, index)));
    }
}

fn read_nodes(trees: &mut Trees) {
    for line in NODES.lines().skip(1) {
        let mut fields = columns(line);
        let tree = unsigned(fields.next());
        let kind = fields.next().unwrap_or_default();
        let child = unsigned(fields.next());
        let node = Node {
            child: match kind {
                "tree" => Child::Tree(child),
                "list" => Child::List(child),
                "selector" => Child::Selector(child),
                "group" => Child::Group(child),
                _ => panic!("nodes.tsv: unknown kind {kind}"),
            },
            context: number(fields.next()) as u8,
            context_group: unsigned(fields.next()),
            flags: unsigned(fields.next()),
            key_levels: [number(fields.next()), number(fields.next())],
            points: unsigned(fields.next()),
        };
        trees.nodes.entry(tree).or_default().push(node);
    }
}

fn read_groups(trees: &mut Trees) {
    for row in rows(GROUPS) {
        trees.groups.entry(row[0]).or_default().push(GroupEntry {
            sequence: row[1] as i32,
            list: row[2],
            selector: row[3],
        });
    }
    for row in rows(CONTEXT_GROUPS) {
        let contexts = trees.context_groups.entry(row[0]).or_default();
        contexts.push(row[1] as u8);
    }
}
