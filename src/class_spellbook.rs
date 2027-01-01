//! Class spells and abilities of the Classic clients and Forever, from
//! `data/spellbook/<client>.tsv`.
//! `tools/gen_classic_spellbook.py` describes the rows. Anniversary reads the Era table.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use crate::lua_api::game_data::RACE_DATA;
use crate::lua_api::state::SimState;

#[cfg(feature = "client-wrath")]
const ROWS: &str = include_str!("../data/spellbook/wrath.tsv");
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
const ROWS: &str = include_str!("../data/spellbook/era.tsv");
#[cfg(feature = "client-mists")]
const ROWS: &str = include_str!("../data/spellbook/mists.tsv");
#[cfg(feature = "client-wowforever")]
const ROWS: &str = include_str!("../data/spellbook/wowforever.tsv");

pub(crate) struct Tab {
    class_id: i32,
    /// The Mists specialization of the tab; 0 for a tab of the whole class.
    specialization: i32,
    /// The `ChrSpecialization` ID of a Mists specialization tab.
    pub(crate) spec_id: Option<i32>,
    pub(crate) name: &'static str,
    /// The icon name; the file ID for Mists.
    pub(crate) icon: &'static str,
}

impl Tab {
    fn parse(fields: &[&'static str]) -> Self {
        let &[class_id, name, icon, ref specialization @ ..] = fields else {
            panic!("spellbook table: tab row with {} fields", fields.len());
        };
        Tab {
            class_id: number(class_id),
            specialization: specialization.first().copied().map_or(0, number),
            spec_id: specialization.get(1).copied().map(number),
            name,
            icon,
        }
    }

    pub(crate) fn icon_id(&self) -> u32 {
        self.icon.parse().unwrap_or_else(|_| {
            let path = format!("Interface\\Icons\\{}", self.icon);
            crate::limited_listfile::lookup_texture_path(&path)
                .unwrap_or_else(|| panic!("spellbook table: unknown icon {:?}", self.icon))
        })
    }
}

pub(crate) struct CatalogSpell {
    pub(crate) id: u32,
    pub(crate) passive: bool,
    tab: usize,
    /// The level at which the player learns the spell.
    pub(crate) level: i32,
    race_mask: u32,
    class_mask: u32,
}

impl CatalogSpell {
    fn is_available(&self, tabs: &[Tab], player: &PlayerFilter) -> bool {
        self.level <= player.level && self.is_for(tabs, player)
    }

    /// The level of a spell that the player gets only above his level.
    #[cfg(feature = "client-mists")]
    pub(crate) fn later_level(&self, player: &PlayerFilter) -> Option<i32> {
        (self.level > player.level && self.is_for(&catalog().tabs, player)).then_some(self.level)
    }

    #[cfg(classic_client_api)]
    fn is_new_at(&self, level: i32, tabs: &[Tab], player: &PlayerFilter) -> bool {
        self.level == level && self.is_for(tabs, player)
    }

    /// Class, specialization and race admit the player, whatever his level.
    fn is_for(&self, tabs: &[Tab], player: &PlayerFilter) -> bool {
        let tab = &tabs[self.tab];
        (tab.class_id == 0 || tab.class_id == player.class_id)
            && (tab.specialization == 0 || tab.specialization == player.specialization)
            && (self.race_mask == 0 || self.race_mask & player.race_bit != 0)
            && (self.class_mask == 0 || self.class_mask & player.class_bit != 0)
    }
}

pub(crate) struct PlayerFilter {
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
    /// `(new, old)`: a player with the new spell does not have the old one. Mists only.
    replacements: Vec<(u32, u32)>,
    /// Spells that the client does not put in the book.
    #[cfg(feature = "client-mists")]
    hidden: HashSet<u32>,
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
            ["R", new, old] => catalog.replacements.push((number(new), number(old))),
            #[cfg(feature = "client-mists")]
            ["H", id] => {
                catalog.hidden.insert(number(id));
            }
            _ => panic!("spellbook table: unknown row {row:?}"),
        }
    }
    catalog
}

fn parse_spell(fields: &[&'static str], tab: usize) -> CatalogSpell {
    let &[id, level, race_mask, class_mask, passive] = fields else {
        panic!("spellbook table: spell row with {} fields", fields.len());
    };
    CatalogSpell {
        id: number(id),
        passive: passive == "1",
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

/// The spells of all classes and races.
#[cfg(test)]
pub(crate) fn all_spells() -> impl Iterator<Item = u32> {
    catalog().spells.iter().map(|spell| spell.id)
}

/// Icon file IDs of all spells in the catalog.
#[cfg(feature = "client-wrath")]
pub(crate) fn icon_ids() -> impl Iterator<Item = u32> {
    let spells = catalog().spells.iter();
    spells.filter_map(|spell| crate::spell_lookup::get_spell_icon(spell.id))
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

pub(crate) fn player_filter(sim: &SimState) -> PlayerFilter {
    PlayerFilter {
        class_id: sim.player.class_index,
        specialization: sim.player.active_spec_index,
        class_bit: 1 << (sim.player.class_index.clamp(1, 32) - 1),
        race_bit: race_bit(sim.player.race_index),
        level: sim.player.level,
    }
}

/// The spells of the player, without those that another of them replaces.
fn class_kit(catalog: &Catalog, player: &PlayerFilter) -> HashSet<u32> {
    let spells = catalog.spells.iter();
    let available = spells.filter(|spell| spell.is_available(&catalog.tabs, player));
    let mut kit: HashSet<u32> = available.map(|spell| spell.id).collect();
    for old in replaced_by(catalog, &kit) {
        kit.remove(&old);
    }
    kit
}

/// The spells that a spell of `new_spells` replaces. Only the Mists table has such rows.
fn replaced_by(catalog: &Catalog, new_spells: &HashSet<u32>) -> Vec<u32> {
    let replacements = catalog.replacements.iter();
    replacements
        .filter(|(new, _)| new_spells.contains(new))
        .map(|&(_, old)| old)
        .collect()
}

/// A learned spell takes the place of the spells that it replaces, as in the class kit.
/// Returns those of them that the player knew.
pub(crate) fn remove_replaced_by(sim: &mut SimState, spell_id: u32) -> Vec<u32> {
    let mut replaced = replaced_by(catalog(), &HashSet::from([spell_id]));
    replaced.retain(|old| sim.known_spells.remove(old));
    replaced
}

/// Give the player the spells that a trainer teaches up to the current level.
/// Spells outside the catalog stay known.
pub(crate) fn learn_class_spells(sim: &mut SimState) {
    let catalog = catalog();
    let kit = class_kit(catalog, &player_filter(sim));
    sim.known_spells
        .retain(|id| !catalog.by_id.contains_key(id));
    sim.known_spells.extend(kit);
}

/// The player with another specialization.
pub(crate) fn player_with_specialization(sim: &SimState, specialization: i32) -> PlayerFilter {
    PlayerFilter {
        specialization,
        ..player_filter(sim)
    }
}

/// The spells that the player has at his level.
pub(crate) fn kit_of(player: &PlayerFilter) -> HashSet<u32> {
    class_kit(catalog(), player)
}

/// The General tab, then the tabs of the class, each with its Mists specialization
/// number (0 for none) and its spells.
pub(crate) fn book_tabs(
    class_id: i32,
) -> impl Iterator<
    Item = (
        &'static Tab,
        i32,
        impl Iterator<Item = &'static CatalogSpell>,
    ),
> {
    let catalog = catalog();
    let tabs = catalog.tabs.iter().enumerate();
    tabs.filter(move |(_, tab)| tab.class_id == 0 || tab.class_id == class_id)
        .map(move |(index, tab)| {
            let spells = catalog.spells.iter();
            let in_tab = spells.filter(move |spell| spell.tab == index);
            (tab, tab.specialization, in_tab)
        })
}

/// The spells of a specialization of the class, by name.
pub(crate) fn specialization_spells(class_id: i32, spec_id: i32) -> Option<Vec<u32>> {
    let (_, _, spells) = book_tabs(class_id).find(|(tab, ..)| tab.spec_id == Some(spec_id))?;
    let mut ids: Vec<u32> = spells.map(|spell| spell.id).collect();
    ids.sort_by_key(|&id| book_order(id));
    Some(ids)
}

/// The names of the specializations of the class that have the spell.
#[cfg(feature = "client-mists")]
pub(crate) fn specializations_with(class_id: i32, spell_id: u32) -> Vec<&'static str> {
    book_tabs(class_id)
        .filter(|(tab, ..)| tab.spec_id.is_some())
        .filter_map(|(tab, _, mut spells)| {
            spells.any(|spell| spell.id == spell_id).then_some(tab.name)
        })
        .collect()
}

/// The order of the spells in a book tab: name, then rank. The legacy slots and
/// `C_SpellBook` use the same order. INFERRED.
pub(crate) fn book_order(id: u32) -> (&'static str, i32, &'static str, u32) {
    let spell = crate::spells::get_spell(id);
    let (name, subtext) = spell.map_or(("", ""), |spell| (spell.name, spell.subtext));
    (name, parse_rank(subtext), subtext, id)
}

/// Whether the client keeps the spell out of the book of a player who has it.
#[cfg(feature = "client-mists")]
pub(crate) fn is_hidden(id: u32) -> bool {
    catalog().hidden.contains(&id)
}

#[cfg(classic_client_api)]
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum BookPart {
    General,
    Class,
}

/// The spells in one part of the book that the player learns at `level`, in book order.
#[cfg(classic_client_api)]
pub(crate) fn spells_new_at(player: &PlayerFilter, level: i32, part: BookPart) -> Vec<u32> {
    let Catalog { tabs, spells, .. } = catalog();
    let in_part =
        |spell: &CatalogSpell| (tabs[spell.tab].class_id == 0) == (part == BookPart::General);
    let mut new_spells: Vec<_> = spells
        .iter()
        .filter(|spell| in_part(spell) && spell.is_new_at(level, tabs, player))
        .collect();
    #[cfg(feature = "client-mists")]
    new_spells.retain(|spell| !is_hidden(spell.id));
    new_spells.sort_by_key(|spell| (spell.tab, book_order(spell.id)));
    new_spells.iter().map(|spell| spell.id).collect()
}

/// The first number of a subtext such as `Rank 2`; 0 without one.
pub(crate) fn parse_rank(subtext: &str) -> i32 {
    let mut rank = 0;
    // Committed spell metadata has ranks <= 4; native overflow is unmodeled.
    for byte in subtext.bytes() {
        if byte.is_ascii_digit() {
            rank = rank * 10 + i32::from(byte - b'0');
        } else if rank != 0 {
            break;
        }
    }
    rank
}

/// `(level, spell, name)` of the known active spells of the class tabs. A spell that the
/// client hides from the book is not one: it never goes on a bar by itself (answer 275).
pub(crate) fn bar_candidates(sim: &SimState) -> Vec<(i32, u32, &'static str)> {
    let catalog = catalog();
    let class_id = sim.player.class_index;
    let spells = catalog.spells.iter().filter(|spell| {
        !spell.passive
            && catalog.tabs[spell.tab].class_id == class_id
            && sim.known_spells.contains(&spell.id)
    });
    #[cfg(feature = "client-mists")]
    let spells = spells.filter(|spell| !catalog.hidden.contains(&spell.id));
    spells
        .filter_map(|spell| {
            let name = crate::spell_lookup::get_spell_name(spell.id)?;
            Some((spell.level, spell.id, name))
        })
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

#[cfg(all(test, feature = "client-wowforever"))]
mod tests {
    use super::*;

    const BERSERKING: u32 = 20554;
    const TROLL: usize = 7;
    const ORC: usize = 1;

    fn has_berserking(race_index: usize, class_id: i32) -> bool {
        let player = PlayerFilter {
            class_id,
            specialization: 0,
            class_bit: 1 << (class_id - 1),
            race_bit: race_bit(race_index),
            level: 1,
        };
        kit_of(&player).contains(&BERSERKING)
    }

    #[test]
    fn every_row_of_the_forever_table_is_in_the_catalog() {
        let rows = |kind: &str| ROWS.lines().filter(|row| row.starts_with(kind)).count();
        assert!(rows("S\t") > 0);
        assert_eq!(catalog().spells.len(), rows("S\t"));
        assert_eq!(catalog().tabs.len(), rows("L\t"));
    }

    #[test]
    fn berserking_is_for_trolls_of_every_class() {
        for class_id in [1, 3, 8] {
            assert!(has_berserking(TROLL, class_id), "troll class {class_id}");
            assert!(!has_berserking(ORC, class_id), "orc class {class_id}");
        }
    }
}
