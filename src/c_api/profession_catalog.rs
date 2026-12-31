//! Recipes the character knows or a trainer teaches, from the client's DB2 tables.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::items::ItemInfo;

#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
pub(crate) const TABLE: &str = include_str!("../../data/professions/era.tsv");
#[cfg(feature = "client-mists")]
pub(crate) const TABLE: &str = include_str!("../../data/professions/mists.tsv");
#[cfg(feature = "client-wowforever")]
pub(crate) const TABLE: &str = include_str!("../../data/professions/wowforever.tsv");
#[cfg(feature = "client-wrath")]
pub(crate) const TABLE: &str = include_str!("../../data/professions/wrath.tsv");

pub struct Item {
    pub id: u32,
    pub name: &'static str,
    pub icon: u32,
    pub quality: u32,
    pub item_level: u32,
    pub inventory_type: u32,
    pub subclass: &'static str,
    pub info: ItemInfo,
}

#[derive(Debug)]
pub struct Recipe {
    pub spell: u32,
    pub skill_line: u32,
    /// Skill rank at which the recipe turns yellow.
    pub yellow: u32,
    /// Skill rank at which the recipe turns grey.
    pub grey: u32,
    pub name: &'static str,
    pub spell_icon: u32,
    /// Created item; zero for an enchantment.
    pub item: u32,
    pub min_made: u32,
    pub max_made: u32,
    /// Spell focus such as an anvil; empty when none is needed.
    pub focus: &'static str,
    /// Item IDs that the character must carry.
    pub tools: Vec<u32>,
    /// `(item ID, count)`.
    pub reagents: Vec<(u32, u32)>,
    pub description: &'static str,
    /// Row of `TradeSkillCategory`; zero without one.
    pub category: u32,
    pub skill_ups: u32,
    /// The skill line that a craft raises, if it is not `skill_line`.
    pub skill_up_line: Option<u32>,
    /// Known only after a trainer taught it.
    pub from_trainer: bool,
}

/// Name and description of the skill line.
pub struct Profession {
    pub name: &'static str,
    pub description: &'static str,
}

#[derive(Default)]
pub struct Catalog {
    professions: HashMap<u32, Profession>,
    items: HashMap<u32, Item>,
    recipes: Vec<Recipe>,
}

fn catalog() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG.get_or_init(|| parse(TABLE))
}

pub fn profession(skill_line: u32) -> Option<&'static Profession> {
    catalog().professions.get(&skill_line)
}

pub fn profession_name(skill_line: u32) -> Option<&'static str> {
    profession(skill_line).map(|profession| profession.name)
}

pub fn item(item_id: u32) -> Option<&'static Item> {
    catalog().items.get(&item_id)
}

pub fn item_ids() -> impl Iterator<Item = u32> {
    catalog().items.keys().copied()
}

pub fn recipes(skill_line: u32) -> impl Iterator<Item = &'static Recipe> {
    catalog()
        .recipes
        .iter()
        .filter(move |recipe| recipe.skill_line == skill_line)
}

fn parse(table: &'static str) -> Catalog {
    let mut catalog = Catalog::default();
    for line in table.lines().filter(|line| !line.starts_with('#')) {
        let mut fields = line.split('\t');
        match fields.next() {
            Some("P") => {
                let skill_line = number(text(&mut fields));
                let profession = Profession {
                    name: text(&mut fields),
                    description: text(&mut fields),
                };
                catalog.professions.insert(skill_line, profession);
            }
            Some("I") => {
                let item = parse_item(&mut fields);
                catalog.items.insert(item.id, item);
            }
            Some(kind @ ("R" | "T")) => {
                let recipe = parse_recipe(&mut fields, kind == "T");
                catalog.recipes.push(recipe);
            }
            _ => {}
        }
    }
    catalog
}

fn parse_item(fields: &mut std::str::Split<'static, char>) -> Item {
    let id = number(text(fields));
    let name = text(fields);
    let icon = number(text(fields));
    let quality = number(text(fields));
    let item_level = number(text(fields));
    let inventory_type = number(text(fields));
    let subclass = text(fields);
    let info = ItemInfo {
        name,
        quality: small(quality),
        item_level: small(item_level),
        inventory_type: small(inventory_type),
        icon_file_data_id: icon,
        required_level: small(number(text(fields))),
        sell_price: number(text(fields)),
        stackable: number(text(fields)),
        bonding: small(number(text(fields))),
        item_class: Some(small(number(text(fields)))),
        item_subclass: Some(small(number(text(fields)))),
        flags_0: None,
        flags_1: None,
        flags_3: None,
        expansion_id: 0,
        stat_percent_editor: [0; 10],
        stat_modifier_bonus_stat: [-1; 10],
        artifact_id: 0,
        socket_types: [0; 3],
        gem_properties: 0,
    };
    Item {
        id,
        name,
        icon,
        quality,
        item_level,
        inventory_type,
        subclass,
        info,
    }
}

fn small<T: TryFrom<u32>>(value: u32) -> T {
    T::try_from(value)
        .ok()
        .expect("generated table number in range")
}

fn parse_recipe(fields: &mut std::str::Split<'static, char>, from_trainer: bool) -> Recipe {
    Recipe {
        spell: number(text(fields)),
        skill_line: number(text(fields)),
        yellow: number(text(fields)),
        grey: number(text(fields)),
        name: text(fields),
        spell_icon: number(text(fields)),
        item: number(text(fields)),
        min_made: number(text(fields)),
        max_made: number(text(fields)),
        focus: text(fields),
        tools: text(fields)
            .split(',')
            .filter(|tool| !tool.is_empty())
            .map(number)
            .collect(),
        reagents: text(fields)
            .split(',')
            .filter_map(|pair| pair.split_once(':'))
            .map(|(item, count)| (number(item), number(count)))
            .collect(),
        description: text(fields),
        category: number(text(fields)),
        skill_ups: number(text(fields)),
        skill_up_line: fields.next().map(number),
        from_trainer,
    }
}

/// Next column of a generated table row.
pub(crate) fn text<'a>(fields: &mut std::str::Split<'a, char>) -> &'a str {
    fields.next().expect("generated table column")
}

pub(crate) fn number(value: &str) -> u32 {
    value.parse().expect("generated table number")
}
