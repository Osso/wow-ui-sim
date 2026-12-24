//! Class spells and abilities of the Classic clients, from `data/spellbook/<client>.tsv`.
//! `tools/gen_classic_spellbook.py` describes the rows. Anniversary reads the Era table.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::lua_api::game_data::RACE_DATA;
use crate::lua_api::state::SimState;
use crate::spells::SpellInfo;

#[cfg(feature = "client-wrath")]
const ROWS: &str = include_str!("../data/spellbook/wrath.tsv");
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
const ROWS: &str = include_str!("../data/spellbook/era.tsv");
#[cfg(feature = "client-mists")]
const ROWS: &str = include_str!("../data/spellbook/mists.tsv");

pub(crate) struct Tab {
    class_id: i32,
    /// The Mists specialization of the tab; 0 for a tab of the whole class.
    specialization: i32,
    #[cfg(feature = "client-wrath")]
    pub(crate) name: &'static str,
    #[cfg(feature = "client-wrath")]
    pub(crate) icon: &'static str,
}

impl Tab {
    fn parse(fields: &[&'static str]) -> Self {
        let &[class_id, _name, _icon, ref specialization @ ..] = fields else {
            panic!("spellbook table: tab row with {} fields", fields.len());
        };
        Tab {
            class_id: number(class_id),
            specialization: specialization.first().copied().map_or(0, number),
            #[cfg(feature = "client-wrath")]
            name: _name,
            #[cfg(feature = "client-wrath")]
            icon: _icon,
        }
    }
}

pub(crate) struct CatalogSpell {
    id: u32,
    pub(crate) info: SpellInfo,
    pub(crate) passive: bool,
    #[cfg(feature = "client-wrath")]
    description: &'static str,
    tab: usize,
    level: i32,
    race_mask: u32,
    class_mask: u32,
}

impl CatalogSpell {
    #[cfg(feature = "client-wrath")]
    pub(crate) fn description(&self) -> String {
        self.description.replace("\\n", "\n")
    }

    fn is_available(&self, tabs: &[Tab], player: &PlayerFilter) -> bool {
        let tab = &tabs[self.tab];
        (tab.class_id == 0 || tab.class_id == player.class_id)
            && (tab.specialization == 0 || tab.specialization == player.specialization)
            && self.level <= player.level
            && (self.race_mask == 0 || self.race_mask & player.race_bit != 0)
            && (self.class_mask == 0 || self.class_mask & player.class_bit != 0)
    }
}

struct PlayerFilter {
    class_id: i32,
    specialization: i32,
    class_bit: u32,
    race_bit: u32,
    level: i32,
}

#[derive(Default)]
struct Catalog {
    tabs: Vec<Tab>,
    spells: Vec<CatalogSpell>,
    by_id: HashMap<u32, usize>,
}

fn catalog() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG.get_or_init(|| parse(ROWS))
}

fn parse(rows: &'static str) -> Catalog {
    let mut catalog = Catalog::default();
    for row in rows.lines().filter(|row| !row.starts_with('#')) {
        let fields: Vec<_> = row.split('\t').collect();
        match fields[..] {
            ["L", ref fields @ ..] => catalog.tabs.push(Tab::parse(fields)),
            ["S", ref fields @ ..] => {
                let spell = parse_spell(fields, catalog.tabs.len() - 1);
                let next = catalog.spells.len();
                catalog.by_id.entry(spell.id).or_insert(next);
                catalog.spells.push(spell);
            }
            _ => panic!("spellbook table: unknown row {row:?}"),
        }
    }
    catalog
}

fn parse_spell(fields: &[&'static str], tab: usize) -> CatalogSpell {
    let &[
        id,
        name,
        subtext,
        icon,
        level,
        race_mask,
        class_mask,
        passive,
        school,
        target,
        _description,
    ] = fields
    else {
        panic!("spellbook table: spell row with {} fields", fields.len());
    };
    CatalogSpell {
        id: number(id),
        info: SpellInfo {
            name,
            subtext,
            icon_file_data_id: number(icon),
            school_mask: number(school),
            implicit_target: number(target),
            attributes_9: None,
        },
        passive: passive == "1",
        #[cfg(feature = "client-wrath")]
        description: _description,
        tab,
        level: number(level),
        race_mask: number(race_mask),
        class_mask: number(class_mask),
    }
}

fn number<T: std::str::FromStr>(field: &str) -> T {
    field
        .parse()
        .unwrap_or_else(|_| panic!("spellbook table: bad number {field:?}"))
}

pub(crate) fn spell(id: u32) -> Option<&'static CatalogSpell> {
    let catalog = catalog();
    catalog.by_id.get(&id).map(|&index| &catalog.spells[index])
}

/// Icon file IDs of all spells in the catalog.
#[cfg(feature = "client-wrath")]
pub(crate) fn icon_ids() -> impl Iterator<Item = u32> {
    let spells = catalog().spells.iter();
    spells.map(|spell| spell.info.icon_file_data_id)
}

/// The General tab, then the tabs of the class.
#[cfg(feature = "client-wrath")]
pub(crate) fn tabs(class_id: i32) -> impl Iterator<Item = (usize, &'static Tab)> {
    let is_visible = move |tab: &Tab| tab.class_id == 0 || tab.class_id == class_id;
    let tabs = catalog().tabs.iter().enumerate();
    tabs.filter(move |(_, tab)| is_visible(tab))
}

/// A spell of another class or outside the catalog is in General, which is tab 0.
#[cfg(feature = "client-wrath")]
pub(crate) fn tab_of(id: u32, class_id: i32) -> usize {
    spell(id)
        .map(|spell| spell.tab)
        .filter(|&tab| catalog().tabs[tab].class_id == class_id)
        .unwrap_or(0)
}

/// Give the player the spells that a trainer teaches up to the current level.
/// Spells outside the catalog stay known.
pub(crate) fn learn_class_spells(sim: &mut SimState) {
    let catalog = catalog();
    let player = PlayerFilter {
        class_id: sim.player.class_index,
        specialization: sim.player.active_spec_index,
        class_bit: 1 << (sim.player.class_index.clamp(1, 32) - 1),
        race_bit: race_bit(sim.player.race_index),
        level: sim.player.level,
    };
    sim.known_spells
        .retain(|id| !catalog.by_id.contains_key(id));
    let available = catalog
        .spells
        .iter()
        .filter(|spell| spell.is_available(&catalog.tabs, &player));
    sim.known_spells.extend(available.map(|spell| spell.id));
}

/// `(level, spell, name)` of the known active spells of the class tabs.
pub(crate) fn bar_candidates(sim: &SimState) -> Vec<(i32, u32, &'static str)> {
    let catalog = catalog();
    let class_id = sim.player.class_index;
    let spells = catalog.spells.iter().filter(|spell| {
        !spell.passive
            && catalog.tabs[spell.tab].class_id == class_id
            && sim.known_spells.contains(&spell.id)
    });
    spells
        .map(|spell| (spell.level, spell.id, spell.info.name))
        .collect()
}

fn race_bit(race_index: usize) -> u32 {
    let file_name = RACE_DATA.get(race_index).map_or("", |race| race.1);
    // `ChrRaces` IDs; the first eight races have the ID of their list position.
    let race_id = match file_name {
        "BloodElf" => 10,
        "Draenei" => 11,
        "Worgen" => 22,
        "Goblin" => 9,
        "Pandaren" => 24,
        _ => race_index as u32 + 1,
    };
    1u32.checked_shl(race_id - 1).unwrap_or(0)
}
