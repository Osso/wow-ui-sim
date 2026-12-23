//! Talent catalog of the selected client, generated from its Talent DB2 tables.

use std::sync::OnceLock;

#[cfg(feature = "client-anniversary")]
const TABLE: &str = include_str!("../../../data/talents/anniversary.tsv");
#[cfg(feature = "client-era")]
const TABLE: &str = include_str!("../../../data/talents/era.tsv");
#[cfg(feature = "client-wrath")]
const TABLE: &str = include_str!("../../../data/talents/wrath.tsv");

pub struct Tab {
    pub class_id: u32,
    pub name: &'static str,
    pub background: &'static str,
    pub icon: u32,
    pub talents: Vec<Talent>,
}

pub struct Talent {
    pub id: u32,
    pub tier: u32,
    pub column: u32,
    pub icon: u32,
    pub name: &'static str,
    /// One spell per rank; the length is the maximum rank.
    pub spells: Vec<u32>,
    /// `(talent ID, required rank)`.
    pub prerequisites: Vec<(u32, u32)>,
    pub descriptions: Vec<&'static str>,
}

impl Talent {
    pub fn max_rank(&self) -> u32 {
        self.spells.len() as u32
    }

    pub fn description(&self, rank: u32) -> Option<String> {
        let text = self.descriptions.get(rank.checked_sub(1)? as usize)?;
        Some(text.replace("\\n", "\n"))
    }
}

fn tabs() -> &'static [Tab] {
    static TABS: OnceLock<Vec<Tab>> = OnceLock::new();
    TABS.get_or_init(|| parse(TABLE))
}

/// Talent tabs of one class in display order.
pub fn class_tabs(class_id: u32) -> impl Iterator<Item = &'static Tab> {
    tabs().iter().filter(move |tab| tab.class_id == class_id)
}

/// One-based tab of one class.
pub fn class_tab(class_id: u32, index: u32) -> Option<&'static Tab> {
    class_tabs(class_id).nth(index.checked_sub(1)? as usize)
}

pub fn find_talent(talent_id: u32) -> Option<(&'static Tab, &'static Talent)> {
    tabs().iter().find_map(|tab| {
        let talent = tab.talents.iter().find(|talent| talent.id == talent_id)?;
        Some((tab, talent))
    })
}

fn parse(table: &'static str) -> Vec<Tab> {
    let mut tabs: Vec<Tab> = Vec::new();
    for line in table.lines().filter(|line| !line.starts_with('#')) {
        let mut fields = line.split('\t');
        match fields.next() {
            Some("T") => tabs.push(parse_tab(&mut fields)),
            Some("R") => {
                if let Some(tab) = tabs.last_mut() {
                    tab.talents.push(parse_talent(&mut fields));
                }
            }
            _ => {}
        }
    }
    tabs
}

/// Next column of a generated table row.
pub(crate) fn text<'a>(fields: &mut std::str::Split<'a, char>) -> &'a str {
    fields.next().expect("generated table column")
}

pub(crate) fn number(value: &str) -> u32 {
    value.parse().expect("generated table number")
}

fn parse_tab(fields: &mut std::str::Split<'static, char>) -> Tab {
    Tab {
        class_id: number(text(fields)),
        name: text(fields),
        background: text(fields),
        icon: number(text(fields)),
        talents: Vec::new(),
    }
}

fn parse_talent(fields: &mut std::str::Split<'static, char>) -> Talent {
    let id = number(text(fields));
    let tier = number(text(fields));
    let column = number(text(fields));
    let icon = number(text(fields));
    let name = text(fields);
    let spells = text(fields).split(',').map(number).collect();
    let prerequisites = text(fields)
        .split(',')
        .filter_map(|pair| pair.split_once(':'))
        .map(|(talent, rank)| (number(talent), number(rank)))
        .collect();
    Talent {
        id,
        tier,
        column,
        icon,
        name,
        spells,
        prerequisites,
        descriptions: fields.collect(),
    }
}
