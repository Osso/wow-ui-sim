//! Recipes the character knows or a trainer teaches, from the client's DB2 tables.

use std::collections::HashMap;
use std::sync::OnceLock;

#[cfg(feature = "client-anniversary")]
pub(crate) const TABLE: &str = include_str!("../../data/professions/anniversary.tsv");
#[cfg(feature = "client-era")]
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
}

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

#[derive(Default)]
pub struct Catalog {
    professions: HashMap<u32, &'static str>,
    items: HashMap<u32, Item>,
    recipes: Vec<Recipe>,
}

fn catalog() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG.get_or_init(|| parse(TABLE))
}

pub fn profession_name(skill_line: u32) -> Option<&'static str> {
    catalog().professions.get(&skill_line).copied()
}

pub fn item(item_id: u32) -> Option<&'static Item> {
    catalog().items.get(&item_id)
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
                catalog.professions.insert(skill_line, text(&mut fields));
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
    Item {
        id: number(text(fields)),
        name: text(fields),
        icon: number(text(fields)),
        quality: number(text(fields)),
        item_level: number(text(fields)),
        inventory_type: number(text(fields)),
        subclass: text(fields),
    }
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
